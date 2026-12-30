//! Pixel art for the Tribute renderer. All paint ramps use 12-bit RGB.
use super::rgb;

pub fn car(k: usize, x: usize, y: usize, w: usize, h: usize, idx: usize, paint: usize) -> usize {
    let [edge, dark, base, light, shine] = [
        [0x510, 0x901, 0xd11, 0xf43, 0xfa7], // vermilion
        [0x235, 0x567, 0xabc, 0xdef, 0xfff],
        [0x116, 0x138, 0x16c, 0x4af, 0x9ef],
        [0x631, 0xa52, 0xe91, 0xfd3, 0xffb],
        [0x214, 0x427, 0x85b, 0xb8e, 0xfce],
    ][paint];
    let row = y * 39 / h;
    let u = x * 64 / w;
    let rear = idx % 63;
    let silver = idx >= 63;
    let ink = 0x101;
    if h < 9 {
        return match k {
            0 | 4 | 15 => ink,
            2 | 3 if silver => 0xf32,
            3 | 5 => dark,
            _ => light,
        };
    }
    if h == 39 && rear < 9 {
        // Rear panel centres for the nine foreshortened views.
        let mid = [45, 41, 37, 34, 32, 33, 30, 29, 26][rear];
        let dx = x as i32 - mid;
        if (19..=22).contains(&y) && (-10..9).contains(&dx) {
            let logo = [
                b"#...###.###.#.#.###",
                b"#...#.#..#..#.#.#..",
                b"#...#.#..#..#.#...#",
                b"###.###..#..###.###",
            ];
            return if logo[y - 19][(dx + 10) as usize] == b'#' {
                0xddd
            } else {
                0x223
            };
        }
        if (34..=36).contains(&y) && (9..=12).contains(&dx.abs()) {
            return if y == 34 {
                0xabb
            } else if dx.abs() == 9 || dx.abs() == 12 || y == 36 {
                0x556
            } else {
                0x001
            };
        }
    }
    if (20..24).contains(&row) && (k == 2 || k == 3 || k == 5) && (u < 17 || u >= 47 || k != 5) {
        return match k {
            2 => {
                if row == 20 {
                    0xff9
                } else {
                    0xf80
                }
            }
            5 => {
                if row < 22 {
                    0xfee
                } else {
                    0x99a
                }
            }
            _ => {
                if row == 20 {
                    0xf86
                } else if row < 23 {
                    0xf12
                } else {
                    0x901
                }
            }
        };
    }
    if row < 10 && (k == 4 || k == 0) {
        if k == 4 && row <= 7 {
            return match (u + row * 2) % 27 {
                0..=1 => 0xacf,
                2..=4 => 0x68a,
                _ => 0x457,
            };
        }
        return if row == 4 {
            0x335
        } else if row < 7 {
            0x224
        } else {
            0x112
        };
    }
    if k == 0 || k == 15 {
        return if row == 24 { 0x212 } else { ink };
    }
    if k == 4 {
        return if row >= 20 {
            if row % 5 == 1 {
                0x889
            } else {
                0x335
            }
        } else {
            0x458
        };
    }
    if (19..=23).contains(&row) && k == 5 {
        return 0x334;
    }
    if row >= 34 {
        return if row == 36 { 0x323 } else { 0x212 };
    }
    let shade = if silver { k == 5 } else { k == 3 };
    if shade {
        return if row == 0 || row == 10 { dark } else { edge };
    }
    if k == 1 {
        return shine;
    }
    match row {
        1 | 11 | 16 | 27 => {
            if (u + row) % 39 < 13 {
                shine
            } else {
                light
            }
        }
        2 | 12 | 14 | 17 | 26 | 28..=29 => base,
        30..=31 => {
            if u < 6 || u > 57 {
                dark
            } else {
                base
            }
        }
        32..=33 => dark,
        _ => {
            if u < 12 {
                light
            } else {
                base
            }
        }
    }
}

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
    pub fn fleck(&self, ground: usize, side: i32, distance: i32, width: i32) -> usize {
        // Sparse clusters locked to world space. Do not scatter across road markings.
        let z = distance.div_euclid(28);
        let x = (side * 120 / width.max(1)).abs();
        let seed = z.wrapping_mul(151) ^ (x / 36).wrapping_mul(731);
        let local = x % 36;
        if seed % 11 == 0 && local < 8 {
            return mix(ground, self.ramp[4], 1, 6);
        }
        if seed % 9 == 1 && local < 13 {
            return mix(ground, 0x102, 1, 5);
        }
        ground
    }
    pub fn roadside(&self, mut pal: [usize; 16]) -> [usize; 16] {
        pal[0] = 0x101;
        pal[4] = 0x224;
        pal[5] = 0x678;
        pal[6] = 0xeee;
        pal[7] = if self.night { 0x133 } else { 0x253 };
        for value in &mut pal[8..12] {
            *value = match *value {
                0x150 => 0x583,
                0x030 => 0x132,
                0x360 => 0x8a3,
                0x320 => 0x532,
                0xc80 => 0xfa2,
                0xb50 => 0xe63,
                0x640 => 0xb64,
                0x420 => 0x632,
                c => c,
            };
            if self.night {
                *value = mix(*value, 0x114, 1, 3)
            }
        }
        pal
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
