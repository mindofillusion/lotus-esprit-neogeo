use crate::race::{bank, scene_offset, segment, width_offset, word, LAP};

// Input is the signed second difference of height, not the current road grade.
#[no_mangle]
pub extern "C" fn grade_delta(sample: i16) -> i16 {
    sample.wrapping_mul(-2)
}
#[no_mangle]
pub extern "C" fn base_y_offset(z: u16) -> u16 {
    53660u16.wrapping_add(z.wrapping_mul(2))
}
#[no_mangle]
pub extern "C" fn sign_offset(z: u16) -> u16 {
    54172u16.wrapping_add(z.wrapping_mul(2))
}
#[no_mangle]
pub extern "C" fn pitch_origin(grade: i16) -> i16 {
    16i16.wrapping_sub(grade)
}

#[derive(Default, Copy, Clone, Debug)]
struct Knot {
    dir: i16,
    pit: bool,
    y: i16,
    crest: i16,
    width: i16,
    side: i32,
}
#[derive(Default, Copy, Clone, Debug, PartialEq)]
pub struct Line {
    pub pit: bool,
    pub center: i32,
    pub width: i32,
    pub depth: i32,
    pub offset: i32,
    pub fixed_width: i32,
}
pub struct Road {
    knots: [Knot; 192],
    count: usize,
    lateral: i32,
    pub horizon: i32,
    pub height: i32,
    pub pitch: i32,
    pub phase: i32,
}
impl Road {
    pub fn new(course: u8, distance: i32, x: i32, height: i32) -> Self {
        let (seg, f) = segment(course, distance);
        Self::at(
            course,
            seg,
            (f * 4096 / LAP as usize) as i32,
            x * 2048 / 192,
            height,
        )
    }
    pub fn at(course: u8, seg: usize, phase: i32, lateral: i32, height: i32) -> Self {
        Self::project(course, seg, phase, lateral, height, false)
    }
    pub fn incline(course: u8, seg: usize, phase: i32) -> i32 {
        let a = bank(course as usize);
        let grade = |i: usize| a[scene_offset(i as u16) as usize + 1] as i8 as i32;
        -32 * (0..seg).map(grade).sum::<i32>() - ((grade(seg) * 2 * phase) >> 8)
    }
    pub fn project(
        course: u8,
        seg: usize,
        phase: i32,
        lateral: i32,
        height: i32,
        extended: bool,
    ) -> Self {
        let tracks = bank(course as usize);
        let table = bank(89);
        let n = word(tracks, 0);

        let delta = |j: usize, axis: usize| {
            tracks[scene_offset((j % n) as u16) as usize + axis] as i8 as i32
        };
        let pitch = Self::incline(course, seg, phase);
        let mut r = Road {
            knots: [Knot::default(); 192],
            count: 0,
            lateral,
            height,
            horizon: height,
            pitch,
            phase,
        };
        let (mut dx, mut dy, mut side, mut rise) = (0i16, 0i16, 0i32, 0i32);
        let mut crest = 96;
        for z in 0..if extended { 192 } else { 128 } {
            let j = seg + (phase as usize / 256 + z + 1) / 16;
            dx = dx.wrapping_add(delta(j, 0) as i16);
            dy = dy.wrapping_add(grade_delta(delta(j, 1) as i16));
            side += dx as i32;
            rise += dy as i32;
            // Beyond the disk's last depth sample, continue the reciprocal perspective.
            let width = if z < 128 {
                word(table, width_offset(z as u16) as usize) as i16
            } else {
                (word(table, width_offset(127) as usize) * 132 / (z + 5)) as i16
            };
            let base = if z < 128 {
                word(table, base_y_offset(z as u16) as usize) as i32
            } else {
                36 + (396 / (z + 5)) as i32
            };
            // Keep the signed high word even when the displacement is negative.
            let y = if z == 0 {
                96
            } else {
                base + (((if z < 128 { rise as i16 as i32 } else { rise }) * width as i32) >> 16)
            };
            if z > 0 && y >= 96 {
                break;
            }
            crest = crest.min(y.max(0));
            r.knots[z] = Knot {
                dir: if z == 0 { 0 } else { dx },
                pit: tracks[scene_offset((j % n) as u16) as usize + 11] & 1 != 0,
                y: y.max(0) as i16,
                crest: crest as i16,
                width,
                side: if z == 0 {
                    0
                } else if z < 128 {
                    (side as i16 as i32) & !1
                } else {
                    side & !1
                },
            };
            r.count += 1;
            if y < 0 {
                break;
            }
        }
        r.horizon = crest * height / 96;
        r
    }
    /// Change the elevation without moving the contact line at the lower edge.
    pub fn camera(&mut self, rise: i32) {
        if rise == 0 {
            return;
        }
        let mut crest = 96;
        for knot in &mut self.knots[..self.count] {
            let y = knot.y as i32;
            let v = (y + rise * (96 - y) / 96).clamp(0, 96);
            crest = crest.min(v);
            knot.y = v as i16;
            knot.crest = crest as i16;
        }
        self.horizon = crest * self.height / 96;
    }
    fn line(&self, side: i32, width: i32, depth: i32) -> Line {
        let offset = side + self.lateral;
        Line {
            pit: false,
            center: 138 - ((offset * width) >> 15),
            width: (width >> 4).max(8),
            depth,
            offset: side,
            fixed_width: width,
        }
    }
    // Rasterize each adjacent pair independently. Hidden valleys must never be
    // interpolated between two unrelated points on opposite sides of a ridge.
    pub fn scan(&self, lines: &mut [Line]) {
        self.scan_extra(lines, 0);
    }
    /// Continue the nearest interval through the arcade margin without moving
    /// any native scanline, horizon, or sprite anchor.
    pub fn scan_arcade(&self, lines: &mut [Line]) {
        self.scan_extra(lines, 8);
    }
    fn scan_extra(&self, lines: &mut [Line], extra: i32) {
        assert!(lines.len() >= (self.height + extra) as usize);
        for z in (1..self.count).rev() {
            let near = self.knots[z - 1];
            let far = self.knots[z];
            let top = far.y as i32 * self.height / 96;
            let bottom = near.y as i32 * self.height / 96;
            if top >= bottom {
                continue;
            }
            let span = bottom - top;
            let end = if z == 1 { bottom + extra } else { bottom };
            // Quantize increments once per interval, before advancing through raster lines.
            let dw = (((near.width - far.width) as i32 & !15) << 16) / span;
            let dz = 256 / span;
            for y in top..end {
                let t = y - top;
                let width = far.width as i32 + ((dw * t) >> 16);
                let depth = (z as i32 - 1) * 256 - dz * t;
                lines[y as usize] = self.line(near.side as i32, width, depth);
                lines[y as usize].pit = near.pit;
            }
        }
    }
    // Sub-row depth interpolation matches scan_extra's two endpoints.
    pub fn car_row(&self, depth: i32) -> Option<f32> {
        if depth < 0 {
            return None;
        }
        let j = (depth >> 16) as usize;
        if j >= self.count {
            return None;
        }
        let row = |k: usize| (self.knots[k].y as i32 * self.height / 96) as f32;
        let a = row(j);
        Some(a + (row((j + 1).min(self.count - 1)) - a) * (depth & 65535) as f32 / 65536.)
    }
    pub fn direction(&self, depth: i32) -> i32 {
        self.knots[(depth / 256) as usize].dir as i32
    }
    // Return the anchor and the first line hidden by nearer terrain separately.
    pub fn object(&self, depth: i32) -> Option<(Line, i32, i32)> {
        self.object16(depth.checked_mul(256)?)
    }
    pub fn object16(&self, depth: i32) -> Option<(Line, i32, i32)> {
        if depth < 0 {
            return None;
        }
        let j = (depth / 65536) as usize;
        if j >= self.count {
            return None;
        }
        let a = self.knots[j];
        let b = self.knots[(j + 1).min(self.count - 1)];
        let f = (depth % 65536) >> 1;
        let lerp = |u: i16, v: i16| u as i32 + (((v as i32 - u as i32) * f) >> 15);
        let y = lerp(a.y, b.y);
        let bottom = ((y + 1) * self.height / 96).min(self.height);
        let clip = ((a.crest as i32 + 1) * self.height / 96).min(bottom);
        Some((
            self.line(
                a.side + ((((b.side - a.side) as i64 * f as i64) >> 15) as i32),
                lerp(a.width, b.width),
                depth >> 8,
            ),
            bottom,
            clip,
        ))
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn flat_reference() {
        let road = Road::new(0, 0, 0, 96);
        assert_eq!(road.horizon, 39);
        for z in 1..128 {
            let p = road.knots[z];
            assert_eq!(p.y as usize, word(bank(89), 53660 + 2 * z));
            assert_eq!(p.width as usize, word(bank(89), 53916 + 2 * z));
        }
    }
    #[test]
    fn loop_join() {
        for id in 0..33 {
            for offset in [-1, 0, 1] {
                let mut a = [Line::default(); 208];
                let mut b = a;
                Road::new(id, offset, 0, 208).scan(&mut a);
                Road::new(id, LAP + offset, 0, 208).scan(&mut b);
                assert_eq!(a, b);
            }
        }
    }
    #[test]
    fn profiles() {
        let (mut phases, mut hidden, mut hilly) = (0, 0, 0);
        for id in 0..33 {
            let count = word(bank(id), 0) as i32 * 16;
            let (mut low, mut high, mut max_clip, mut clip_index) = (96, 0, 0, 0);
            for k in 0..count {
                let pos = (k * LAP + count - 1) / count;
                let a = Road::new(id as u8, pos, 0, 96);
                let b = Road::new(id as u8, pos, 0, 208);
                let (seg, f) = segment(id as u8, pos);
                let extended = Road::project(
                    id as u8,
                    seg,
                    (f * 4096 / LAP as usize) as i32,
                    0,
                    208,
                    true,
                );
                assert!(extended.horizon <= b.horizon);
                assert!(extended.count >= b.count && extended.count <= 192);
                let mut rows = [Line::default(); 208];
                for r in [&a, &b, &extended] {
                    rows.fill(Line::default());
                    r.scan(&mut rows);
                    assert!((0..r.height).contains(&r.horizon));
                    assert!(rows[..r.horizon as usize].iter().all(|l| l.width == 0));
                    let mut last = i32::MAX;
                    for l in &rows[r.horizon as usize..r.height as usize] {
                        assert!((8..=255).contains(&l.width));
                        assert!(l.depth <= last);
                        last = l.depth;
                    }
                }
                assert_eq!(a.horizon * 208 / 96, b.horizon);
                low = low.min(a.horizon);
                high = high.max(a.horizon);
                for z in 0..a.count {
                    let (_, anchor, clip) = a.object(z as i32 * 256).unwrap();
                    assert!(clip <= anchor && clip >= 0 && anchor <= 96);
                    if clip < anchor {
                        hidden += 1
                    }
                    if anchor - clip > max_clip {
                        max_clip = anchor - clip;
                        clip_index = k;
                    }
                }
                phases += 1;
            }
            if low != high {
                hilly += 1;
            }
            std::println!(
                "profile {} {} {} {} {} {}",
                id + 1,
                count,
                low,
                high,
                max_clip,
                clip_index
            );
        }
        std::println!("totals {phases} {hidden} {hilly}");
        assert_eq!(hilly, 29);
        assert!(hidden > 0);
    }
    extern crate std;
}

#[cfg(test)]
mod reference {
    use super::*;
    // Half-widths recovered independently from the edges and markings of the
    // archived Amiga Verona frame, native scanlines 45 to 74 inclusive.
    #[test]
    fn verona_widths() {
        let r = Road::new(0, 0, -48, 96);
        let mut lines = [Line::default(); 96];
        r.scan(&mut lines);
        let widths = [
            39, 45, 48, 52, 57, 62, 65, 68, 72, 76, 81, 87, 93, 96, 100, 104, 108, 112, 118, 121,
            125, 129, 134, 139, 143, 148, 152, 156, 161, 165,
        ];
        let centers = [
            148, 150, 151, 152, 153, 154, 155, 156, 157, 158, 159, 160, 162, 163, 164, 165, 166,
            167, 168, 169, 170, 171, 172, 173, 174, 176, 177, 178, 179, 180,
        ];
        for (i, line) in lines[45..75].iter().enumerate() {
            assert_eq!(line.width, widths[i], "row {}", i + 45);
            assert!(
                (line.center - centers[i]).abs() <= 1,
                "row {} center {}",
                i + 45,
                line.center
            );
        }
    }
}

#[test]
fn arcade_margin_keeps_perspective() {
    for h in [96, 208] {
        for x in [-160, -48, 0, 48, 160] {
            let road = Road::new(1, 44250, x, h);
            let mut native = [Line::default(); 216];
            let mut full = native;
            road.scan(&mut native);
            road.scan_arcade(&mut full);
            assert_eq!(native[..h as usize], full[..h as usize]);
            for pair in full[h as usize - 1..h as usize + 8].windows(2) {
                assert!(pair[1].width > pair[0].width);
                assert!(pair[1].depth < pair[0].depth);
                assert!((pair[1].center - pair[0].center) * x <= 0);
            }
        }
    }
}

#[cfg(test)]
mod bench {
    use super::*;
    extern crate std;
    use std::{env, format, fs, string::String};
    #[test]
    fn replay() {
        let path = env::var("LOTUS_MEASUREMENTS")
            .unwrap_or_else(|_| String::from("mesures/circuit02.bin"));
        let raw = fs::read(path).unwrap();
        assert_eq!(raw.len(), 6300 * 1664);
        let mut errors = [0u32; 7];
        let mut rows = 0;
        let mut csv=String::from("frame,segment,phase,horizon,rows,delta_count,delta_horizon,delta_y,delta_x,delta_width_q4,delta_depth_q8,delta_band
");
        for (frame, d) in raw.chunks_exact(1664).enumerate() {
            let val = |j| word(d, j * 2) as i16 as i32;
            let seg = word(d, 0) % 116;
            let phase = (word(d, 2) >> 4) as i32;
            let map = Road::at(1, seg, phase, val(2) * 8, 96);
            let mut lines = [Line::default(); 96];
            map.scan(&mut lines);
            let mut e = [0u32; 7];
            e[0] = (map.count as i32 != val(28)) as u32;
            e[1] = (map.horizon != val(17)) as u32;
            for k in 0..map.count.min(val(28) as usize) {
                e[2] += (map.knots[k].y as i32 != val(321 + k * 4)) as u32;
            }
            for j in val(17) as usize..96 {
                let line = lines[j];
                let at = 32 + 3 * j;
                e[3] += ((line.offset | i32::from(line.pit)) != val(at)) as u32;
                e[4] += (line.fixed_width != val(at + 1)) as u32;
                e[5] += (line.depth != val(at + 2)) as u32;
                e[6] += (((line.depth + phase) ^ (val(at + 2) + phase)) & 1024 != 0) as u32;
                rows += 1;
            }
            csv += &format!(
                "{},{seg},{phase},{},{},{},{},{},{},{},{},{}\n",
                14900 + frame,
                val(17),
                96 - val(17),
                e[0],
                e[1],
                e[2],
                e[3],
                e[4],
                e[5],
                e[6]
            );
            for j in 0..7 {
                errors[j] += e[j]
            }
        }
        if let Ok(file) = env::var("LOTUS_CSV") {
            fs::write(file, csv).unwrap();
        }
        assert_eq!(rows, 377980);
        std::println!("lines {rows}, differences {errors:?}");
        assert_eq!(errors, [0; 7]);
    }
}

#[no_mangle]
pub extern "C" fn pit_offset(width: u16) -> u16 {
    47520u16.wrapping_add(width.wrapping_mul(8))
}
#[no_mangle]
pub extern "C" fn horizon_column(step: u16) -> u16 {
    step.wrapping_mul(1024)
}
