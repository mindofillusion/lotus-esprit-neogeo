//! Offline Neo Geo tile and course compiler. No runtime or windowing library.
mod art;
mod boost;
#[cfg(test)]
mod body;
#[cfg(test)]
#[path = "../neo/motor.rs"]
mod motor;
mod rear;
mod ridges;
mod tracks;
use tracks::*;
#[path = "../neo/assets.rs"]
mod assets;

fn main() {
    let output = std::env::args_os()
        .nth(1)
        .unwrap_or_else(|| "target/neo".into());
    let out = std::path::Path::new(&output);
    assets::export_neo(out);
    boost::export(out);
}

fn rgb(v: usize) -> u32 {
    (((v >> 8) * 65536 + ((v >> 4) & 15) * 256 + (v & 15)) * 16) as u32
}
pub const ICE: u32 = 0xfff4da;
pub const SUN: u32 = 0xffbc47;

struct Canvas {
    pixels: Vec<u32>,
}
impl Canvas {
    fn new() -> Self {
        Self {
            pixels: vec![0; 320 * 224],
        }
    }
    fn rect(&mut self, x: i32, y: i32, w: i32, h: i32, c: u32) {
        let l = x.clamp(0, 320) as usize;
        let r = (x + w).clamp(0, 320) as usize;
        if l >= r {
            return;
        }
        for j in y.max(0)..(y + h).min(224) {
            let k = j as usize * 320;
            self.pixels[k + l..k + r].fill(c)
        }
    }
    // Pre-rendered lettering keeps the title independent of installed fonts.
    fn tribute(&mut self) {
        const LETTERS: &[u8; 112 * 34 * 4] = include_bytes!("../data/tribute.rgba");
        for (i, pixel) in LETTERS.chunks_exact(4).enumerate() {
            let alpha = pixel[3] as u32;
            if alpha == 0 {
                continue;
            }
            let dst = &mut self.pixels[(95 + i / 112) * 320 + 138 + i % 112];
            let blend = |src: u8, shift: u32| {
                (src as u32 * alpha + ((*dst >> shift) & 255) * (255 - alpha) + 127) / 255
            };
            *dst = blend(pixel[0], 16) << 16 | blend(pixel[1], 8) << 8 | blend(pixel[2], 0);
        }
    }
    fn picture(&mut self, raw: &[u8], scale: usize) {
        for y in 0..224 {
            for x in 0..320 {
                let p = 3 * (y * 320 * scale + x) * scale;
                self.pixels[y * 320 + x] = u32::from_be_bytes([0, raw[p], raw[p + 1], raw[p + 2]])
            }
        }
    }
    fn shadow(&mut self, cx: i32, bottom: i32, w: i32, top: i32) {
        let half = (w / 2).max(1);
        let height = (w / 16).clamp(1, 5);
        for j in 0..height {
            let y = bottom - 1 - j;
            if y >= 224 || y < top {
                continue;
            }
            let radius = half - j * 2;
            for x in (cx - radius).max(0)..(cx + radius).min(320) {
                let dst = &mut self.pixels[(y * 320 + x) as usize];
                *dst = (*dst & 0xe0e0e0) >> 1;
            }
        }
    }
    fn prop(&mut self, theme: usize, seed: i32, cx: i32, bottom: i32, w: i32, top: i32) {
        let (shape, pal) = art::prop(theme, seed);
        let h = w * shape.len() as i32 / 24;
        if w < 4 || cx + w / 2 < 0 || cx - w / 2 >= 320 || bottom - h >= 224 {
            return;
        }
        self.shadow(cx + w / 5, bottom, w, top);
        for y in (bottom - h).max(top)..bottom.min(224) {
            let row = shape[((y - bottom + h) * shape.len() as i32 / h) as usize].as_bytes();
            for x in 0..w {
                let col = cx + x - w / 2;
                if !(0..320).contains(&col) {
                    continue;
                }
                let at = (x * 24 / w) as usize;
                let k = match row[if seed % 2 == 0 { at } else { 23 - at }] {
                    b'L' => 0,
                    b'g' => 1,
                    b'G' => 2,
                    b'd' => 3,
                    b'r' => 4,
                    b'R' => 5,
                    b'D' => 6,
                    _ => continue,
                };
                self.pixels[(y * 320 + col) as usize] = pal[k];
            }
        }
    }

    // Dashboard gear digits 1–5 from the public-domain font8x8 basic set.
    fn digit(&mut self, x: i32, y: i32, gear: i32) {
        const DIGITS: [[u8; 7]; 5] = [
            [12, 14, 12, 12, 12, 12, 63],
            [30, 51, 48, 28, 6, 51, 63],
            [30, 51, 48, 28, 48, 51, 30],
            [56, 60, 54, 51, 127, 48, 120],
            [63, 3, 31, 48, 48, 51, 30],
        ];
        for (row, bits) in DIGITS[gear as usize - 1].iter().enumerate() {
            for col in 0..8 {
                if bits & (1 << col) != 0 {
                    self.rect(x + col, y + row as i32, 1, 1, SUN);
                }
            }
        }
    }
    fn dial(&mut self, x: i32, y: i32, r: i32, frac: i32, top: i32) {
        for j in -r..=r {
            for i in -r..=r {
                let d = j * j + i * i;
                if d <= r * r && y + j >= top {
                    self.rect(
                        x + i,
                        y + j,
                        1,
                        1,
                        if d >= (r - 1) * (r - 1) {
                            0x87919b
                        } else {
                            0x10121a
                        },
                    );
                }
            }
        }
        for mark in 0..=10 {
            let a = mark as f32 * 0.47 - 2.35;
            self.rect(
                x + ((r - 3) as f32 * a.sin()).round() as i32,
                y - ((r - 3) as f32 * a.cos()).round() as i32,
                1,
                2,
                if mark > 8 { 0xff5030 } else { ICE },
            );
        }
        let a = frac.clamp(0, 100) as f32 * 0.047 - 2.35;
        for n in 0..r - 3 {
            self.rect(
                x + (n as f32 * a.sin()).round() as i32,
                y - (n as f32 * a.cos()).round() as i32,
                2,
                2,
                0xff6820,
            )
        }
        self.rect(x - 1, y - 1, 3, 3, 0xdddfdf);
    }
    pub fn onboard(&mut self, speed: i32, gear: i32, y: i32, h: i32, cabin: bool) {
        let bottom = y + h;
        let small = h == 112;
        let size = if small { 18 } else { 31 };
        let hood = bottom - size;
        for n in 0..size {
            let edge = 102 + n * 2;
            self.rect(
                140 - edge,
                hood + n,
                2 * edge,
                1,
                rgb(if n < 2 {
                    0xf74
                } else if n < size / 3 {
                    0xe21
                } else {
                    0xc11
                }),
            );
            for s in [-1, 1] {
                let x = 140 + s * (edge - 17);
                self.rect(x - 3, hood + n, 4, 1, 0xff6530);
                self.rect(x + 2, hood + n, 2, 1, 0x8a1111);
            }
        }
        self.rect(137, hood + 3, 7, 4, 0xffd030);
        self.rect(139, hood + 4, 3, 2, 0x25602b);
        if !cabin {
            return;
        }
        let height = if small { 29 } else { 50 };
        let dash = bottom - height;
        for row in 8..h - height {
            let edge = (17 - 19 * (row - 8) / (h - height - 8)).max(0);
            self.rect(0, y + row, edge, 1, 0x171526);
            self.rect(280 - edge, y + row, edge, 1, 0x171526);
        }
        self.rect(0, dash, 320, height, 0x14151d);
        self.rect(0, dash, 279, 3, 0x514b49);
        self.rect(0, dash + 4, 279, 2, 0x292739);
        let r = if small { 10 } else { 17 };
        let cy = dash + height / 2 + 2;
        for x in [15, 221] {
            for k in 0..4 {
                self.rect(x, cy - 7 + k * 4, 42, 2, 0x41404a);
            }
        }
        self.dial(117, cy, r, speed * 100 / 230, y);
        self.dial(163, cy, r, speed * 100 / (40 + 38 * gear), y);
        self.digit(137, cy - 4, gear);
        let wheel = if small { 41 } else { 56 };
        let wx = 140;
        for dx in -wheel..=wheel {
            let py = bottom + wheel - height - 3 - ((wheel * wheel - dx * dx) as f32).sqrt() as i32;
            if py < bottom {
                self.rect(
                    140 + dx,
                    py,
                    1,
                    5.min(bottom - py),
                    if (140 + dx - wx).abs() < 2 {
                        0xffb720
                    } else {
                        0x05060b
                    },
                );
            }
        }
    }
}
#[cfg(test)]
mod tribute_checks {
    use super::*;
    #[test]
    fn arcade_pose_geometry() {
        let expected = [72, 70, 67, 67, 64, 67, 67, 70, 72];
        for (i, w) in expected.into_iter().enumerate() {
            let upper = rear::Pose::arcade(i, false);
            let lower = rear::Pose::arcade(i, true);
            // With a lower viewpoint the rear light panel is higher in the sprite.
            let lens = |pose: &rear::Pose| {
                pose.pixels.iter().position(|k| *k == 8).unwrap() as i32 / pose.w
            };
            assert!(lens(&upper) > lens(&lower));
            for frame in [upper, lower] {
                assert_eq!((frame.w, frame.h), (w, 39));
                assert!(frame.pixels.iter().all(|&x| x < 16));
                assert!(frame.pixels[(38 * w) as usize..].iter().any(|&v| v != 0));
                assert!(frame.pixels.contains(&8));
                for (x, y) in frame.contact {
                    assert!((0..w).contains(&x) && y <= 39);
                }
            }
        }
    }
    #[test]
    fn headlights_follow_steering() {
        for classic in [false, true] {
            for depth in [22, 64, 91] {
                let offsets: Vec<_> = (-4..=4)
                    .map(|s| art::light_axis(s, classic, depth))
                    .collect();
                assert_eq!(offsets[4], 0);
                assert!(offsets.windows(2).all(|p| p[0] < p[1]));
                for i in 0..4 {
                    assert_eq!(offsets[i], -offsets[8 - i]);
                }
            }
        }
        assert_eq!(art::beam(0, 0), 0);
        assert!(art::beam(20, 64) > art::beam(0, 64));
    }
    #[test]
    fn all_mountain_palettes_used() {
        for course in 0..33 {
            let theme = word(bank(course as usize), 2);
            let panorama = ridges::Ridge::get(course, theme);
            let mut used = std::collections::BTreeSet::new();
            for (row, strip) in panorama.ink.chunks_exact(960).enumerate() {
                for &k in strip {
                    if k != 0 {
                        used.insert(panorama.colors[row / 16][k as usize] & 0xf8f8f8);
                    }
                }
            }
            assert_eq!(used.len(), 30, "course {}", course + 1);
        }
    }
}
