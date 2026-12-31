//! Offline Neo Geo tile and course compiler. No runtime or windowing library.
mod art;
#[allow(dead_code)]
mod body;
mod boost;
#[path = "../neo/ir68/ground_light.rs"]
mod ground_light;
#[allow(dead_code)]
#[path = "../neo/motor.rs"]
mod motor;
mod panel;
mod rear;
mod ridges;
#[cfg(test)]
#[path = "../neo/ir68/tile_pages.rs"]
mod tile_pages;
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
    fn picture(&mut self, raw: &[u8]) {
        assert!(raw.len() <= self.pixels.len() * 3 && raw.len() % (320 * 3) == 0);
        for (dst, pixel) in self.pixels.iter_mut().zip(raw.chunks_exact(3)) {
            *dst = u32::from_be_bytes([0, pixel[0], pixel[1], pixel[2]]);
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
            let theme = course_data(course).theme;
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
