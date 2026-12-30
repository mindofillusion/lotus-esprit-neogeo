//! Indexed sprites shared by drivers and traffic. See tools/rear.cjs.
use super::{rgb, Canvas};

const DATA: &[u8] = include_bytes!("../data/rear.idx");
const STAGES: usize = 17;
const PAINT: [[usize; 6]; 20] = [
    [0x400, 0x801, 0xc01, 0xe11, 0xf43, 0xfb8], // player one
    [0x114, 0x127, 0x14b, 0x27e, 0x5bf, 0xcef], // player two
    [0x235, 0x456, 0x789, 0xabc, 0xdef, 0xfff],
    [0x520, 0x931, 0xd72, 0xfb1, 0xfe6, 0xffd],
    [0x132, 0x064, 0x098, 0x1ca, 0x6fd, 0xcff],
    [0x215, 0x427, 0x74a, 0x95c, 0xc9f, 0xfdf],
    [0x510, 0x831, 0xc41, 0xf70, 0xfb4, 0xffb],
    [0x131, 0x263, 0x491, 0x8c1, 0xcf5, 0xffc],
    [0x402, 0x714, 0xa26, 0xd49, 0xf8c, 0xfdf],
    [0x112, 0x223, 0x335, 0x457, 0x789, 0xace],
    [0x043, 0x066, 0x09a, 0x0cf, 0x6ef, 0xeff],
    [0x530, 0x851, 0xb84, 0xeb7, 0xfd9, 0xffd],
    [0x212, 0x435, 0x658, 0x98b, 0xcbf, 0xfef],
    [0x121, 0x142, 0x163, 0x293, 0x5d5, 0xcfa],
    [0x421, 0x843, 0xb54, 0xe76, 0xfa9, 0xffe],
    [0x213, 0x316, 0x52a, 0x64f, 0xa9f, 0xedf],
    [0x134, 0x257, 0x489, 0x6bc, 0x9ef, 0xeff],
    [0x323, 0x646, 0x967, 0xd9a, 0xfcd, 0xffe],
    [0x230, 0x451, 0x681, 0x9a2, 0xce7, 0xefb],
    [0x113, 0x236, 0x449, 0x76c, 0xaaf, 0xeef],
];
pub(super) struct Pose {
    pub w: i32,
    pub h: i32,
    #[cfg(test)]
    pub(super) contact: [(i32, i32); 2],
    pub(super) pixels: &'static [u8],
}
impl Pose {
    pub fn new(angle: i32, high: bool, stage: usize) -> Self {
        let angle = angle.clamp(-90, 90);
        let pose = (45 + angle.signum() * ((angle.abs() + 1) / 2)) as usize;
        let slot = ((high as usize * 91 + pose) * STAGES + stage.min(STAGES - 1)) * 4;
        Self::at(slot)
    }
    pub fn traffic(angle: i32, stage: usize, height: i32) -> Self {
        if (-40..=40).contains(&angle) && (6..=54).contains(&height) {
            // Exact-height section appended by tools/rear.cjs.
            let index = (20 + angle.signum() * ((angle.abs() + 1) / 2)) as usize;
            Self::at(4 * (2 * 91 * STAGES + index * 49 + height as usize - 6))
        } else {
            Self::new(angle, true, stage)
        }
    }
    pub fn arcade(steering_index: usize, split: bool) -> Self {
        assert!(steering_index < 9);
        Self::read_pose(
            include_bytes!("../data/arcade.idx"),
            (steering_index + 9 * usize::from(split)) * 4,
        )
    }
    fn at(slot: usize) -> Self {
        Self::read_pose(DATA, slot)
    }
    fn read_pose(data: &'static [u8], slot: usize) -> Self {
        let offset = u32::from_le_bytes(data[slot..slot + 4].try_into().unwrap()) as usize;
        let b = &data[offset..];
        let (w, h) = (b[0] as i32, b[1] as i32);
        Self {
            w,
            h,
            #[cfg(test)]
            contact: [(b[2] as i32, b[3] as i32), (b[4] as i32, b[5] as i32)],
            pixels: &b[6..6 + (w * h) as usize],
        }
    }
}
pub(super) fn palette(driver: usize, braking: bool) -> [u32; 16] {
    let mut p = [
        0, 0x101, 0x223, 0x346, 0x568, 0x9bd, 0xeee, 0xfa1, 0xe12, 0x801, 0, 0, 0, 0, 0, 0,
    ];
    if braking {
        p[8] = 0xff8;
        p[9] = 0xf31;
    }
    p[10..].copy_from_slice(&PAINT[driver]);
    p.map(rgb)
}
impl Canvas {
    pub(super) fn rear(
        &mut self,
        frame: &Pose,
        driver: usize,
        braking: bool,
        cx: i32,
        bottom: i32,
        top: i32,
    ) {
        self.traffic(frame, driver, braking, cx, bottom, top, frame.h)
    }
    pub(super) fn traffic(
        &mut self,
        frame: &Pose,
        driver: usize,
        braking: bool,
        cx: i32,
        bottom: i32,
        top: i32,
        height: i32,
    ) {
        let h = height;
        let w = ((frame.w * h + frame.h / 2) / frame.h).max(1);
        let left = cx - w / 2;
        let up = bottom - h;
        if left >= 320 || left + w <= 0 || up >= self.clip || bottom <= top {
            return;
        }
        if w >= 12 {
            // Follow the rising sill between the wheels, including the front tyre.
            for x in left.max(0)..(left + w).min(320) {
                let col = ((2 * (x - left) + 1) * frame.w / (2 * w)) as usize;
                let base = (0..frame.h as usize)
                    .rev()
                    .find(|j| frame.pixels[j * frame.w as usize + col] != 0);
                if let Some(base) = base.filter(|b| 2 * b >= frame.h as usize) {
                    let from = up + ((base as i32 + 1) * h / frame.h);
                    for y in from.max(top)..(from + 1 + h / 14).min(self.clip).min(bottom + 1) {
                        let dst = &mut self.pixels[(320 * y + x) as usize];
                        *dst = (*dst & 0xe0e0e0) >> 1;
                    }
                }
            }
        }
        let colors = palette(driver, braking);
        for y in up.max(top).max(0)..bottom.min(self.clip) {
            let start = (((2 * (y - up) + 1) * frame.h / (2 * h)) * frame.w) as usize;
            for x in left.max(0)..(left + w).min(320) {
                let ink = frame.pixels[start + ((2 * (x - left) + 1) * frame.w / (2 * w)) as usize]
                    as usize;
                if ink != 0 {
                    self.pixels[(320 * y + x) as usize] = colors[ink];
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::video::{bank, car_image, long, word};
    #[test]
    fn intermediate_frames() {
        for yaw in -40..=40 {
            for height in 6..=54 {
                let p = Pose::traffic(yaw, 0, height);
                assert_eq!(p.h, height);
                assert!(p.pixels.iter().all(|&x| x < 16));
                assert!(p.pixels.iter().any(|&x| x >= 10));
            }
        }
    }
    #[test]
    fn native_scale_and_masks() {
        let cars = bank(110);
        for high in [false, true] {
            for stage in 0..STAGES {
                let base = long(cars, 4 * car_image(stage, 4));
                for angle in (-90..=90).step_by(2) {
                    let f = Pose::new(angle, high, stage);
                    assert_eq!(f.h, word(cars, base + 2) as i32);
                    if angle == 0 {
                        assert_eq!(f.w, word(cars, base) as i32);
                    }
                    if stage == 0 && angle.abs() <= 8 {
                        let p = long(cars, 4 * ((angle + 8) / 2) as usize);
                        assert_eq!(f.w, word(cars, p) as i32);
                    }
                    assert!(f.pixels.iter().all(|&x| x < 16));
                    assert!(f.pixels.iter().any(|&x| x >= 10));
                    for (x, y) in f.contact {
                        assert!((0..=f.w).contains(&x) && (0..=f.h).contains(&y));
                    }
                }
            }
        }
    }
    #[test]
    fn liveries_change_only_body_paint() {
        let mut v = Canvas::new();
        let f = Pose::new(0, false, 0);
        let render = |v: &mut Canvas, driver, brake| {
            v.pixels.fill(0x224466);
            v.rear(&f, driver, brake, 140, 215, 8);
            v.pixels.clone()
        };
        let red = render(&mut v, 0, false);
        for driver in 0..lotus_arcade::race::GRID {
            let other = render(&mut v, driver, false);
            let braking = render(&mut v, driver, true);
            assert_ne!(other, braking);
            if driver != 0 {
                assert_ne!(red, other)
            }
            for i in 0..driver {
                assert_ne!(palette(driver, false)[13], palette(i, false)[13]);
            }
            for (p, &k) in f.pixels.iter().enumerate() {
                let idx = (176 + p / 64) * 320 + 108 + p % 64;
                if k < 10 {
                    assert_eq!(red[idx], other[idx]);
                }
                if k != 8 && k != 9 {
                    assert_eq!(other[idx], braking[idx]);
                }
            }
        }
    }
    #[test]
    fn crest_and_split_clip() {
        let mut v = Canvas::new();
        v.clip = 150;
        let f = Pose::new(60, false, 0);
        for cx in [-30, 140, 330] {
            v.pixels.fill(0xdeadbeef);
            v.rear(&f, 2, false, cx, 153, 120);
            assert!(v.pixels[..120 * 320]
                .iter()
                .chain(&v.pixels[150 * 320..])
                .all(|&p| p == 0xdeadbeef));
            assert!(v.pixels.iter().any(|&p| p != 0xdeadbeef));
        }
    }
}
