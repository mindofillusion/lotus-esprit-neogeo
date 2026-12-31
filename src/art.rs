//! Pixel art for the Tribute renderer. All paint ramps use 12-bit RGB.
use super::rgb;

fn mix(a: usize, b: usize, n: usize, d: usize) -> usize {
    let ch = |s: usize| ((((a >> s) & 15) * (d - n) + ((b >> s) & 15) * n + d / 2) / d) << s;
    ch(8) | ch(4) | ch(0)
}
pub struct Landscape {
    pub theme: usize,
    ramp: [usize; 5],
    night: bool,
}
impl Landscape {
    pub fn new(theme: usize, course: u8) -> Self {
        let night = course == 24;
        let ramp = if night {
            [0x001, 0x013, 0x125, 0x349, 0x78b]
        } else {
            match theme {
                2 => [0x435, 0x956, 0xe75, 0xfa5, 0xfda],
                4 => [0x126, 0x148, 0x27c, 0x6ce, 0xcff],
                0 => [0x722, 0xb42, 0xf73, 0xfb3, 0xfe9],
                5 => [0x137, 0x258, 0x59d, 0xade, 0xfee],
                7 | 9 => [0x526, 0x948, 0xd79, 0xfbb, 0xffe],
                8 => [0x313, 0x525, 0x859, 0xc9d, 0xecb],
                3 => [0x445, 0x756, 0xb77, 0xe99, 0xfcb],
                _ => [0x236, 0x457, 0x98a, 0xe99, 0xfcb],
            }
        };
        Self { theme, ramp, night }
    }
    // Cloud positions are relative to the panorama, never the framebuffer.
    pub fn sky(&self, u: i32, h: i32) -> u32 {
        let t = (h + 76).clamp(0, 79) as usize;
        let mut c = mix(self.ramp[t / 20], self.ramp[t / 20 + 1], t % 20, 20);
        let dx = (u + 480 - 217).rem_euclid(960) - 480;
        let dy = h + 23;
        if self.night && (u * 1531 + h * 347 + u * h * 3).rem_euclid(677) == 7 {
            c = 0xacf;
        }
        if dx * dx + dy * dy <= 15 * 15 && (self.night || dy < 3 || dy % 4 != 0) {
            c = if self.night {
                0xcef
            } else if dy < 0 {
                0xffd
            } else {
                0xfe8
            }
        }
        if !self.night {
            let v = u.rem_euclid(320);
            for &(cx, level, size) in &[
                (49, -44, 37),
                (148, -26, 23),
                (281, -34, 32),
                (95, -52, 14),
                (250, -21, 16),
            ] {
                let a = v - cx;
                if a.abs() >= size {
                    continue;
                }
                let x = a * 32 / size;
                let y = (level - h) * 32 / size;
                // Silhouette sampled in two-pixel steps, with a bright lip.
                const CLOUD: [i32; 32] = [
                    1, 2, 2, 2, 3, 5, 6, 6, 5, 7, 9, 10, 10, 10, 9, 7, 6, 6, 7, 7, 6, 4, 3, 3, 3,
                    2, 2, 2, 1, 1, 1, 1,
                ];
                let top = CLOUD[((x + 32) / 2) as usize];
                if y >= 0 && y <= top && (y > 0 || (x > -19 && x < 26)) {
                    c = if y <= 1 {
                        mix(c, self.ramp[4], 1, 3)
                    } else if y == top {
                        mix(c, self.ramp[4], 2, 3)
                    } else {
                        mix(c, self.ramp[4], 1, 2)
                    };
                }
                if h == level + 3 && a.abs() < size / 2 {
                    c = mix(c, self.ramp[4], 2, 3)
                }
            }
        }
        rgb(c)
    }
    pub fn verge(&self, band: usize, c: usize) -> usize {
        if self.night {
            return 0x122;
        }
        match self.theme {
            2 if c == 0x641 || c == 0x541 => {
                if band == 3 {
                    0xb64
                } else {
                    0xa54
                }
            }
            6 | 1 | 5 if c == 0x343 || c == 0x142 => {
                if band == 3 {
                    0x584
                } else {
                    0x473
                }
            }
            _ => mix(c, self.ramp[3], 1, 9),
        }
    }
}

// Miniatures use a shared 24-column grid. Dots stay transparent.
const CACTUS: &[&str] = &[
    "............gg..........",
    "...........gLGd.........",
    "...........gLGd.........",
    "...........gLGd...g.....",
    "...........gLGd..gGd....",
    "...........gLGd..gGd....",
    "......gg...gLGd..gGd....",
    ".....gLGd..gLGd..gGd....",
    ".....gLGd..gLGd..gGd....",
    ".....gLGd..gLGd.gGGd....",
    ".....gLGd..gLGggGGd.....",
    ".....gLGd..gLGGGdd......",
    ".....gLGd..gLGdd........",
    ".....gLGGgggLGd.........",
    "......gLGGGGLGd.........",
    ".......gdddgLGd.........",
    "...........gLGd.........",
    "...........gLGd.........",
    "...........gGGd.........",
    "...........gGGd.........",
    "...........gGGd..g......",
    ".....rrr...gGGd.ggd.....",
    "....rRRRr..gGGdggd.rr...",
    "...rRRRRDrrddddddrRRD...",
];
const PINE: &[&str] = &[
    "...........L............",
    "...........gG...........",
    "..........LgG...........",
    ".........LggGd..........",
    ".........ggGGdd.........",
    "........LggGGGdd........",
    "..........Gddd..........",
    ".........LggGGd.........",
    "........LLggGGdd........",
    ".......LgggGGGGdd.......",
    "......gggGGGGddddd......",
    ".........GgGddd.........",
    "........LggGGGGd........",
    ".......LggLgGGGdd.......",
    "......LggggGGGGddd......",
    ".....gggGGGGGdddddd.....",
    "....LgGGddGGdddddGdd....",
    ".......gggGGGGdd........",
    "......LggLgGGGGdd.......",
    ".....LggggGGGGGddd......",
    "....LggggGGGGGGdddd.....",
    "...gggGGGGGGdddddddd....",
    "..ggdddGGGdddddddGddd...",
    ".....dd...RDd..ddd......",
    "..........RDd...........",
    "..........RDd...........",
    "......ggg.RDd.gG........",
    ".....ggGGgDDdGGdd.......",
];
const PALM: &[&str] = &[
    "......LLg...............",
    ".....ggLLgg....LLggg....",
    ".......gGLgg..LgggGGgg..",
    "........gGGgggGGdd..dgg.",
    "....LLggggGgGGd.......d.",
    "..LLggGGgggggLLgggg.....",
    ".LggGdd.gggRRGgLLgGGg...",
    "ggGd..LgGgGRD..dGggGGg..",
    "gd...LgGd.gRD...dGGd.Gg.",
    "d...ggGd..RRD....dGd..g.",
    "....gGd...rRD.....dd....",
    "...ggd....RRD......d....",
    "...gd.....DDR...........",
    "...d......rRD...........",
    "..........RRD...........",
    "..........RDD...........",
    "..........rRD...........",
    "..........RRD...........",
    "..........DDR...........",
    "..........rRRD..........",
    "...........RRD..........",
    "...........RDD..........",
    "...........rRD..........",
    "...........RRD..........",
    "...........DRD..........",
    "...........rRRD.........",
    ".......g.g.RRRD.g.g.....",
    "........gGGRRDDgGg......",
    "......ggGGGDDDDGGdg.....",
];
const STONES: &[&str] = &[
    ".......rrr..............",
    ".....rrRrrr.............",
    "....rRRRRRRD....rr......",
    "...rrRRRDRRDD..rRRr.....",
    "..rrRRRDDDDDDDrRRRRDr...",
    "..rRRRRDDDDDrRRRDDDDD...",
    "rrRRDDDDDDDRRRRDDDDDDDr.",
    "RDDDDDDDDDDDDDDDDDDDDDDD",
];
pub fn prop(theme: usize, seed: i32) -> (&'static [&'static str], [u32; 7]) {
    let desert = theme == 2;
    let shape = if seed % 3 == 0 || theme == 4 || theme == 8 {
        STONES
    } else if theme == 0 || theme == 3 || theme == 9 {
        PALM
    } else if desert {
        CACTUS
    } else {
        PINE
    };
    let palette = match theme {
        2 => [0xbc5, 0x791, 0x452, 0x232, 0xfc8, 0xb64, 0x632],
        4 | 7 => [0xcef, 0x7bc, 0x367, 0x124, 0xefe, 0x89b, 0x456],
        _ => [0xad4, 0x682, 0x263, 0x132, 0xca7, 0x864, 0x432],
    };
    (shape, palette.map(rgb))
}

#[test]
fn sprite_grids() {
    for shape in [STONES, PALM, PINE, CACTUS] {
        for row in shape {
            assert_eq!(row.len(), 24, "{row}");
        }
    }
}

/// Coverage of the twin headlight lobes, from 0 to 16. The road depth
/// increases from zero at the horizon to 128 under the rear axle.
pub fn beam(x: i32, depth: i32) -> i32 {
    if !(12..=114).contains(&depth) {
        return 0;
    }
    let offset = 18 + (105 - depth) / 16;
    let side = (x.abs() - offset).abs();
    let width = 36 - (depth - 53).abs() / 4;
    let fade = (depth - 12).min(114 - depth);
    // Elliptical hot centres. Do not expose a horizontal cut at the tip.
    let v = (depth - 63).abs();
    let falloff = side * side * 15 / (width * width) + v * v / 156;
    (16 - falloff).clamp(0, fade.min(16))
}

/// Signed image-space offset of the projected centre of the pair of lights.
/// Angles in tenths of a degree match the Sketchfab capture plan.
pub fn light_axis(steer: i32, classic: bool, d: i32) -> i32 {
    let yaw = if classic {
        [0, 15, 50, 85, 130][steer.unsigned_abs() as usize] * steer.signum()
    } else {
        20 * steer
    };
    yaw * (150 - d) / 410
}

// Invert the low road projection (focal length 72, camera height 40).
// Each fan grows in world space, ending in a rounded cap. Both share the
// steering tangent. The inner edges meet before the beams fade in the distance.
pub fn forward_beam(x: i32, y: i32, near: i32, steer: i32) -> i32 {
    if y <= 3 {
        return 0;
    }
    use crate::ground_light::bake::{Camera, Source};
    let road = Camera {
        focal: 72.,
        height: 40.,
    };
    let lamps = [-72., 72.].map(|x| Source {
        origin: [x, 0.],
        tangent: steer as f32 * 0.035,
        radius: 30.,
        spread: 0.78,
        range: 575.,
        cap: 260.,
        fade_from: 124.2,
        fade_length: 690.,
    });
    let edge = ((near + 9 - y) as f32 / 8.).clamp(0., 1.);
    (15. * road.sample(x as f32, y as f32, &lamps) * edge + 0.5) as i32
}
#[test]
fn forward_sources() {
    for near in [14, 18, 22] {
        assert_eq!(forward_beam(0, 4, near, 0), 0);
        assert!(forward_beam(0, 10, near, 0) > 6);
        assert!(forward_beam(33, 18, near, 0) > forward_beam(0, 18, near, 0));
        for y in 0..32 {
            for x in -160..160 {
                assert_eq!(forward_beam(x, y, near, 3), forward_beam(-x, y, near, -3));
            }
        }
        assert!(forward_beam(30, 10, near, 4) > forward_beam(-30, 10, near, 4));
    }
}
