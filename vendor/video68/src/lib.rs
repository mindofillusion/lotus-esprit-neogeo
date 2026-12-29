#![no_std]
//! Word streams for the Neo Geo video ports. Callers own the VRAM schedule.
#[inline(always)]
/// Scale a width from 1 to 16 pixels into the two zoom fields.
pub fn zoom(width: u16) -> u16 {
    ((width - 1) << 8) | ((width << 4) - 1)
}
#[inline(always)]
pub fn palette(step: &mut u16, sky: &[u32; 64], banks: &mut [[u32; 64]; 2]) {
    if *step >= 64 {
        return;
    }
    let bank = usize::from(*step & 1);
    *step += 1;
    for (out, &colour) in banks[bank].iter_mut().zip(sky) {
        unsafe { core::ptr::write_volatile(out, colour) }
    }
}
#[inline(always)]
/// # Safety
/// Both ports must accept aligned writes for all 22 rows within the reserved window.
pub unsafe fn route(
    rows: &[[u16; 8]; 22],
    mut address: u16,
    stride: u16,
    index: *mut u16,
    port: *mut u16,
) {
    for row in rows {
        index.write_volatile(address);
        address = address.wrapping_add(stride);
        upload(row, port);
    }
}
#[inline(always)]
/// # Safety
/// Provide disjoint writable buffers for 8 words per column and 512 plus column count
/// attribute words. Last row at most 3 and last column at most 15.
pub unsafe fn colonnes(
    mut tiles: *mut u16,
    mut zooms: *mut u16,
    mask: &mut u16,
    zoom: u16,
    mut x: u16,
    y: u16,
    mut tile: u16,
    flags: u16,
    last_col: u16,
    last_row: u16,
    step: u16,
) {
    for _ in 0..=last_col {
        zooms.write(zoom);
        let visible = *mask & 1 != 0;
        *mask >>= 1;
        if visible && x.wrapping_add(1920) < 42880 {
            zooms.add(256).write(y)
        }
        zooms.add(512).write(x);
        zooms = zooms.add(1);
        for row in 0..=last_row {
            let target = tiles.add(2 * usize::from(row));
            target.write(tile);
            target.add(1).write(flags);
            tile = tile.wrapping_add(1);
        }
        if flags & 1 != 0 {
            tile = tile.wrapping_sub(2 * (last_row + 1))
        }
        tiles = tiles.add(8);
        x = x.wrapping_add(step);
    }
}

/// # Safety
/// The port must accept N successive volatile word writes. No concurrent writers.
#[inline(always)]
pub unsafe fn upload<const N: usize>(words: &[u16; N], port: *mut u16) {
    for &w in words {
        port.write_volatile(w)
    }
}
#[repr(C)]
pub struct Cars {
    pub body: [[u16; 8]; 30],
    pub smoke: [[u16; 8]; 2],
}

/// Send the active prefix of each sprite, skipping its unused tile slots.
/// # Safety
/// Both port pointers must be writable and the destination bank must be reserved.
#[inline(always)]
pub unsafe fn strips<const N: usize, const USED: usize, const STRIDE: usize>(
    words: &[[u16; STRIDE]; N],
    mut address: u16,
    step: u16,
    index: *mut u16,
    port: *mut u16,
) {
    const {
        assert!(N > 0 && USED > 0 && USED <= STRIDE);
    }
    for strip in words {
        index.write_volatile(address);
        address = address.wrapping_add(step);
        for &value in &strip[..USED] {
            port.write_volatile(value)
        }
    }
}

/// # Safety
/// Both ports must accept aligned word writes. The game has already scheduled these writes in its video transfer window.
#[inline(always)]
pub unsafe fn car_bank(cars: &Cars, index: *mut u16, port: *mut u16) {
    strips::<30, 6, 8>(&cars.body, 79 * 64, 64, index, port);
    strips::<2, 2, 8>(&cars.smoke, 109 * 64, 64, index, port);
}
/// # Safety
/// The two ports must accept the requested address and the following N words.
#[inline(always)]
pub unsafe fn panels<const N: usize>(
    lines: &[[u16; N]; 3],
    dest: [u16; 3],
    index: *mut u16,
    port: *mut u16,
) {
    index.write_volatile(dest[0]);
    upload(&lines[0], port);
    index.write_volatile(dest[1]);
    upload(&lines[1], port);
    index.write_volatile(dest[2]);
    upload(&lines[2], port);
}

/// Description in native video words. Columns have a fixed pitch of eight words.
#[derive(Clone, Copy)]
pub struct Sprite {
    pub zoom: u16,
    pub x: u16,
    pub y: u16,
    pub tile: u16,
    pub flags: u16,
    pub cols: u8,
    pub rows: u8,
    pub step: u16,
}
#[derive(Debug, PartialEq, Eq)]
pub enum DrawError {
    Dimensions,
    Capacity,
}
impl Sprite {
    /// Prepare a sprite in RAM. Invalid requests leave buffers and visibility bits intact.
    pub fn draw(
        self,
        tiles: &mut [[u16; 8]],
        attrs: &mut [u16],
        mask: &mut u16,
    ) -> Result<(), DrawError> {
        if !(1..=16).contains(&self.cols) || !(1..=4).contains(&self.rows) {
            return Err(DrawError::Dimensions);
        }
        let n = usize::from(self.cols);
        if tiles.len() < n || attrs.len() < 512 + n {
            return Err(DrawError::Capacity);
        }
        unsafe {
            colonnes(
                tiles.as_mut_ptr().cast(),
                attrs.as_mut_ptr(),
                mask,
                self.zoom,
                self.x,
                self.y,
                self.tile,
                self.flags,
                u16::from(self.cols) - 1,
                u16::from(self.rows) - 1,
                self.step,
            );
        }
        Ok(())
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    const CAR: Sprite = Sprite {
        zoom: 0xfff,
        x: 65535,
        y: 55,
        tile: 0,
        flags: 1,
        cols: 2,
        rows: 2,
        step: 128,
    };
    #[test]
    fn reversed() {
        let (mut t, mut a, mut m) = ([[0; 8]; 2], [0; 514], 5);
        CAR.draw(&mut t, &mut a, &mut m).unwrap();
        assert_eq!(t[0], [0, 1, 1, 1, 0, 0, 0, 0]);
        assert_eq!(t[1], [65534, 1, 65535, 1, 0, 0, 0, 0]);
        assert_eq!((a[256], a[257], a[512], a[513], m), (55, 0, 65535, 127, 1));
    }
    #[test]
    fn reject() {
        let (mut t, mut a, mut m) = ([[9; 8]; 2], [9; 514], 7);
        assert_eq!(
            CAR.draw(&mut t, &mut a[..513], &mut m),
            Err(DrawError::Capacity)
        );
        assert_eq!(
            CAR.draw(&mut t[..1], &mut a, &mut m),
            Err(DrawError::Capacity)
        );
        assert_eq!(
            Sprite { rows: 5, ..CAR }.draw(&mut t, &mut a, &mut m),
            Err(DrawError::Dimensions)
        );
        assert_eq!((t, a, m), ([[9; 8]; 2], [9; 514], 7));
    }
    #[test]
    fn alternating() {
        let (mut banks, mut step) = ([[0; 64]; 2], 62);
        for col in 6..9 {
            palette(&mut step, &[col; 64], &mut banks);
        }
        assert_eq!((banks, step), ([[6; 64], [7; 64]], 64));
    }
    #[test]
    fn transfers() {
        let (mut i, mut p) = (0, 0);
        let rows = [[1, 2, 3, 4, 5, 6, 7, 8]; 22];
        unsafe {
            route(&rows, 0, 65535, &mut i, &mut p);
            assert_eq!((i, p), (65515, 8));
            strips::<22, 3, 8>(&rows, 0, 64, &mut i, &mut p);
            assert_eq!((i, p), (1344, 3));
            panels(&[[9; 5]; 3], [1, 2, 3], &mut i, &mut p);
            assert_eq!((i, p), (3, 9));
            car_bank(
                &Cars {
                    body: [[9; 8]; 30],
                    smoke: [[5; 8]; 2],
                },
                &mut i,
                &mut p,
            );
            assert_eq!((i, p), (110 * 64, 5));
        }
    }
}
pub mod grid;
pub mod horizon;
pub mod order;
pub mod priority;
pub mod reserve;
pub mod scan;
pub mod scene;
pub mod fade;
pub mod raster;
