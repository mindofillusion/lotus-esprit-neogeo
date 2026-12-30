//! Periodic pixel-art panoramas. Each 16-pixel strip has its own Neo Geo
//! palette, with entry zero reserved for the independently scrolling sky.
use std::sync::OnceLock;
pub struct Ridge {
    pub colors: [[u32; 16]; 2],
    pub ink: Vec<u8>,
}
fn blend(a: u32, b: u32, t: i32, n: i32) -> u32 {
    let c = |s: u32| {
        ((((a >> s) & 255) * (n - t) as u32 + ((b >> s) & 255) * t as u32 + n as u32 / 2)
            / n as u32)
            << s
    };
    c(16) | c(8) | c(0)
}
fn palettes(theme: usize, night: bool) -> [[u32; 16]; 2] {
    // Haze, far crest, shaded rock, sunlit rock, snow or sandstone,
    // tree line and illuminated foothill.
    let [air, far, shade, rock, light, pine, wood] = if night {
        [
            0x536eab, 0x35477e, 0x141c43, 0x344c89, 0xa9d9ff, 0x080c24, 0x213160,
        ]
    } else {
        match theme {
            0 => [
                0xffc071, 0xca6544, 0x592c3c, 0xcc6231, 0xffd681, 0x2f2530, 0x98603c,
            ],
            1 => [
                0xefbea3, 0x956f89, 0x413958, 0x97777d, 0xffdbac, 0x182b32, 0x527049,
            ],
            2 => [
                0xffbf94, 0xce6460, 0x663244, 0xc45c44, 0xffdf8d, 0x462734, 0x975139,
            ],
            3 => [
                0xf4b999, 0xa06778, 0x512d4b, 0xb56158, 0xffddaa, 0x282337, 0x75524b,
            ],
            4 => [
                0xc0eaff, 0x648ec5, 0x283961, 0x6184ae, 0xffffff, 0x102e39, 0x43836d,
            ],
            5 => [
                0xe9efff, 0x849bcc, 0x3e456c, 0x7d90b5, 0xfffcf4, 0x162f44, 0x4b7c8e,
            ],
            7 | 9 => [
                0xffdbcf, 0xae7da3, 0x49365f, 0x986690, 0xffdfbf, 0x211c38, 0x654661,
            ],
            8 => [
                0xe1b4ab, 0x996c8d, 0x352446, 0x925781, 0xffc982, 0x23162a, 0x70435a,
            ],
            _ => [
                0xebbeaf, 0x9a7f9a, 0x383659, 0x81738a, 0xffe6ce, 0x182932, 0x466359,
            ],
        }
    };
    let mut upper = [0; 16];
    for i in 1..=4 {
        upper[i] = blend(air, far, i as i32 - 1, 3);
    }
    for i in 5..=10 {
        upper[i] = blend(shade, rock, i as i32 - 5, 5);
    }
    for i in 11..=15 {
        upper[i] = blend(rock, light, i as i32 - 10, 5);
    }
    // At the foot of the ridge the same facets pick up a cooler ground
    // reflection. Use a distinct ramp for the second physical tile row.
    let mut lower = upper;
    for i in 1..=10 {
        lower[i] = blend(upper[i], if i <= 4 { pine } else { wood }, 1, 7);
    }
    for i in 11..=15 {
        lower[i] = blend(pine, wood, i as i32 - 11, 4);
    }
    if night {
        lower[15] = 0xffca70;
    }
    // Keep distinct tones after conversion to five bits per channel.
    // Quantise to the closest free colour, preferring small changes in blue.
    let mut used = Vec::with_capacity(30);
    for row in [&mut upper, &mut lower] {
        for color in &mut row[1..] {
            let channel = |shift: u32| ((*color >> shift) & 255) as i32;
            let (r, g, b) = (channel(16), channel(8), channel(0));
            let steps = |v: i32| (v / 8 - 1).max(0)..=(v / 8 + 1).min(31);
            let mut best = (i32::MAX, 0);
            let expand = |v: i32| (v << 3) | (v >> 2);
            for red in steps(r) {
                for green in steps(g) {
                    for blue in steps(b) {
                        let (x, y, z) = (expand(red), expand(green), expand(blue));
                        let rgb = ((x << 16) | (y << 8) | z) as u32;
                        let error = 2 * (x - r).pow(2) + 3 * (y - g).pow(2) + (z - b).pow(2);
                        if error < best.0 && !used.contains(&rgb) {
                            best = (error, rgb);
                        }
                    }
                }
            }
            assert_ne!(best.0, i32::MAX);
            *color = best.1;
            used.push(*color);
        }
    }
    [upper, lower]
}
fn hash(x: i32, seed: u32) -> i32 {
    let mut v = (x as u32).wrapping_mul(0x9e3779b9) ^ seed.wrapping_mul(0x85ebca6b);
    v = (v ^ (v >> 16)).wrapping_mul(0x7feb352d);
    ((v ^ (v >> 15)) & 255) as i32
}
// All wavelengths divide 960. Linear ridges give hard, stepped edges.
fn wave(x: i32, period: i32, seed: u32) -> i32 {
    let x = x.rem_euclid(960);
    let i = x / period;
    let a = hash(i, seed);
    let b = hash((i + 1) % (960 / period), seed);
    a + (b - a) * (x % period) / period - 128
}
impl Ridge {
    fn build(theme: usize, course: u8) -> Self {
        let seed = 41 + course as u32 * 37;
        let night = course == 24;
        let mesa = matches!(theme, 0 | 2 | 8);
        let snow = matches!(theme, 4 | 5 | 6) || night;
        let colors = palettes(theme, night);
        let mut ink = vec![0; 960 * 32];
        for x in 0..960i32 {
            let w = |p, k| wave(x, p, seed + k);
            let back = 14 + w(48, 0) / 19 + w(12, 1) / 36 + w(4, 2) / 69;
            let front = 24 + w(60, 3) / 37 + w(15, 4) / 66;
            let forest = 28 + w(32, 5) / 62 + w(8, 6) / 81;
            let mut summit = 40;
            let mut side = 0;
            let mut height = 0;
            // Uneven spurs meet in V-shaped valleys. The high points of the
            // desert profile are flattened before adding the smaller ledges.
            for j in -1..=1 {
                let i = x / 80 + j;
                let id = i.rem_euclid(12);
                let dx = x - (i * 80 + 15 + hash(id, seed + 7) % 48);
                let top = 2 + hash(id, seed + 8) % (if snow { 9 } else { 12 });
                let slope = if dx < 0 {
                    5 + hash(id, seed + 9) % 5
                } else {
                    4 + hash(id, seed + 10) % 5
                };
                let rise = if mesa {
                    (dx.abs() - 4 - hash(id, seed + 23) % 12).max(0)
                        * (11 + hash(id, seed + 24) % 10)
                } else {
                    dx.abs() * slope
                };
                let y = top + rise / 14;
                if y < summit {
                    summit = y;
                    side = dx;
                    height = top;
                }
            }
            let spur = if mesa {
                0
            } else {
                w(20, 25) / 44 + w(6, 26) / 73
            };
            summit = (summit + spur + w(8, 11) / 54 + w(3, 12) / 84).clamp(1, 28);
            let pine = hash(x, seed + 13) % 6;
            for y in 0..32i32 {
                let mut c = 0;
                if y >= back {
                    let facet = wave(x + y + w(5, 27) / 48, 10, seed + 14);
                    c = (2 + (y - back) / 5 + facet / 60).clamp(1, 4);
                }
                if y >= summit {
                    let d = y - summit;
                    let shift = side + (y - height) / 3 + wave(y, 4, seed + 28) / 72;
                    let chisel = hash(x + y * 960, seed + 29);
                    let cut = x
                        - (y - height) * (3 + hash(height, seed + 30) % 5) * side.signum() / 6
                        + (chisel % 5 - 2) / 2
                        + wave(y, 5, seed + 31) / 56;
                    let groove = wave(cut, 8, seed + 15) / 44 + wave(cut, 3, seed + 16) / 85;
                    let ridge = wave(x - y, 12, seed + 17) / 38;
                    let lit = shift > ridge;
                    let mut tone = if lit { 10 } else { 6 };
                    tone += groove + (chisel % 11 - 5) / 5;
                    if d == 0 {
                        tone += if lit { 2 } else { 1 };
                    }
                    if mesa {
                        if (y + height / 2 + w(60, 32) / 85) % 6 == 0 {
                            tone -= 2;
                        }
                        if d < 2 {
                            tone += 2;
                        }
                    } else if snow
                        && y < 16
                        && y < 12 + groove + (if lit { 2 } else { 0 }) - side.abs() / 7
                    {
                        tone = if lit { 15 } else { 12 };
                        tone += (ridge + groove) / 3;
                        if d > 2 && chisel < 40 {
                            tone -= 3;
                        }
                    }
                    if !snow && d == 0 && lit && groove >= 0 && y < 16 {
                        tone = if groove >= 1 { 15 } else { 14 };
                    }
                    c = tone.clamp(5, if y < 16 { 15 } else { 10 });
                }
                if y >= front {
                    c = 13
                        + (w(6, 19) + w(24, 20)) / 88
                        + (hash(x + y * 960, seed + 33) % 5 - 2) / 2;
                    c = c.clamp(12, if night { 14 } else { 15 });
                }
                if !mesa && y >= forest - pine / 3 && (y >= forest || pine >= 4) {
                    c = 11 + ((hash(x / 3, seed + 21) % 6 + y - forest) / 4).clamp(0, 2);
                }
                if mesa && y >= forest {
                    c = 11 + ((y + side / 7).rem_euclid(5) / 2);
                }
                if night && y >= 27 && hash(x / 2 + y * 480, seed + 22) < 5 {
                    c = 15;
                }
                ink[(y * 960 + x) as usize] = c as u8;
            }
        }
        Self { colors, ink }
    }
    pub fn get(course: u8, theme: usize) -> &'static Self {
        static CACHE: [OnceLock<Ridge>; 33] = [const { OnceLock::new() }; 33];
        CACHE[course as usize].get_or_init(|| Self::build(theme, course))
    }
}
