//! Original indexed artwork for the two forward cameras. The host builds
//! strips for each needle independently, so no gauge costs a sprite layer.
pub const LEATHER: [u32; 16] = [
    0, 0x060811, 0x101421, 0x1b2533, 0x2d3b4c, 0x485d70, 0x72889a, 0xb0cddd, 0x18251f, 0x526447,
    0xbacc83, 0xfff4bd, 0xffd020, 0xff5124, 0x8e2018, 0x105537,
];
pub const PAINT: [u32; 16] = [
    0, 0x070b15, 0x111623, 0x202c3b, 0x485967, 0x829bad, 0xc0dae3, 0xfff1c8, 0x4d0616, 0x82091a,
    0xac0d17, 0xd81819, 0xf72b19, 0xff5828, 0xffcb16, 0x196040,
];

struct Art {
    pixels: Vec<u8>,
}
impl Art {
    fn new(h: i32) -> Self {
        Self {
            pixels: vec![0; 320 * h as usize],
        }
    }
    fn dot(&mut self, x: i32, y: i32, c: u8) {
        if (0..320).contains(&x) && y >= 0 {
            if let Some(p) = self.pixels.get_mut((320 * y + x) as usize) {
                *p = c
            }
        }
    }
    fn bar(&mut self, x: i32, y: i32, w: i32, h: i32, c: u8) {
        for j in y..y + h {
            for i in x..x + w {
                self.dot(i, j, c)
            }
        }
    }
    fn line(&mut self, x: i32, y: i32, u: i32, v: i32, c: u8) {
        let n = (u - x).abs().max((v - y).abs()).max(1);
        for i in 0..=n {
            self.dot(x + (u - x) * i / n, y + (v - y) * i / n, c)
        }
    }
    fn disc(&mut self, x: i32, y: i32, r: i32, c: u8) {
        for j in -r..=r {
            let w = ((r * r - j * j) as f32).sqrt() as i32;
            self.bar(x - w, y + j, 2 * w + 1, 1, c)
        }
    }
    fn label(&mut self, x: i32, y: i32, s: &str, c: u8) {
        let mut x = x - (s.len() as i32 * 4 - 1) / 2;
        for ch in s.bytes() {
            let rows = match ch {
                b'0' => [7, 5, 5, 5, 7],
                b'1' => [2, 6, 2, 2, 7],
                b'2' => [7, 1, 7, 4, 7],
                b'3' => [7, 1, 7, 1, 7],
                b'4' => [5, 5, 7, 1, 1],
                b'5' => [7, 4, 7, 1, 7],
                b'6' => [7, 4, 7, 5, 7],
                b'7' => [7, 1, 2, 2, 2],
                b'8' => [7, 5, 7, 5, 7],
                b'9' => [7, 5, 7, 1, 7],
                b'K' => [5, 5, 6, 5, 5],
                b'M' => [5, 7, 7, 5, 5],
                b'H' => [5, 5, 7, 5, 5],
                b'X' => [5, 5, 2, 5, 5],
                b'L' => [4, 4, 4, 4, 7],
                b'O' => [7, 5, 5, 5, 7],
                b'T' => [7, 2, 2, 2, 2],
                b'U' => [5, 5, 5, 5, 7],
                b'S' => [7, 4, 7, 1, 7],
                _ => [0; 5],
            };
            for (j, row) in rows.iter().enumerate() {
                for k in 0..3 {
                    if row & (4 >> k) != 0 {
                        self.dot(x + k, y + j as i32, c)
                    }
                }
            }
            x += 4;
        }
    }
    fn dial(&mut self, x: i32, y: i32, r: i32, value: f32, tach: bool) {
        let big = r > 20;
        let scale = if tach { 8 } else { 10 };
        let pos = |n: f32, d: i32| {
            let a = (135. + 270. * n).to_radians();
            (
                x + (a.cos() * d as f32).round() as i32,
                y + (a.sin() * d as f32).round() as i32,
            )
        };
        self.disc(x, y + 1, r, 1);
        self.disc(x, y - 1, r, 5);
        self.disc(x, y, r, 1);
        self.disc(x, y, r - 2, 8);
        self.disc(x, y + 1, r - 4, 2);
        if big {
            for j in -23..0 {
                let w = ((26 * 26 - j * j) as f32).sqrt() as i32;
                self.bar(x - w, y + j, 2 * w, 1, if j < -16 { 4 } else { 3 });
            }
        }
        for i in 0..=scale * 5 {
            let f = i as f32 / (scale * 5) as f32;
            let major = i % 5 == 0;
            let (u, v) = pos(f, r - 3);
            let (a, b) = pos(
                f,
                r - if major && big {
                    7
                } else if major {
                    5
                } else {
                    3
                },
            );
            let ink = if tach && f >= 0.875 {
                13
            } else if major {
                11
            } else {
                10
            };
            self.line(u, v, a, b, ink);
            if major && big && (tach || i % 10 == 0) {
                let (a, b) = pos(f, r - 10);
                self.label(
                    a,
                    b - 2,
                    &(if tach { i / 5 } else { i * 6 }).to_string(),
                    ink,
                );
            }
        }
        if big {
            self.label(x, y - 9, if tach { "X1000" } else { "KMH" }, 10)
        }
        let (u, v) = pos(value, r - 5);
        let (a, b) = pos(value, -4);
        self.line(a, b + 1, u, v + 1, 14);
        self.line(a, b, u, v, 13);
        self.line(x, y, (x + u) / 2, (y + v) / 2, 12);
        self.disc(x, y, if big { 3 } else { 1 }, 1);
        self.dot(x, y - 1, 7);
    }
}
pub fn cockpit(duo: bool, speed: i32, rev: i32) -> Vec<u8> {
    let mut a = Art::new(if duo { 32 } else { 144 });
    let rpm = (1080. + rev as f32 * 5920. / 54.) / 8000.;
    if duo {
        for x in 0..320 {
            let y = 3 + ((x - 160i32).abs() / 40);
            a.bar(x, y, 1, 32, 3);
            a.bar(x, y, 1, 1, 6);
            a.bar(x, y + 2, 1, 22, 1);
        }
        for x in [9, 249] {
            for y in [12, 16, 20, 24] {
                a.bar(x, y, 62, 1, 4)
            }
        }
        for x in [109, 210] {
            a.dial(x, 20, 9, 0.42, false)
        }
        a.dial(176, 18, 13, speed as f32 / 300., false);
        a.dial(144, 18, 13, rpm, true);
        for x in -51..=51 {
            let y = 51. - ((51 * 51 - x * x) as f32).sqrt();
            a.bar(x + 160, y as i32, 1, 4, 2);
            a.dot(x + 160, y as i32, 6)
        }
        return a.pixels;
    }
    // Recessed fascia, stepped highlights and a rolled top edge.
    for x in 0..320 {
        let d = (x - 160i32).abs();
        let top = 6 + d * d / 1700 + ((d - 119).max(0) / 3);
        a.bar(x, 20, 1, 124, 3);
        a.bar(x, 20, 1, 2, 6);
        a.bar(x, 23, 1, 2, 4);
        a.bar(x, 96 - d / 9, 1, 3, 5);
        if d < 136 {
            let h = 96 - d / 10 - top;
            a.bar(x, top, 1, h, 2);
            a.bar(x, top, 1, 1, 7);
            a.bar(x, top + 1, 1, 2, 5);
            a.bar(x, top + 3, 1, 3, 4);
            a.bar(x, top + 6, 1, 3, 3);
            if d < 126 {
                a.bar(x, top + 10, 1, h - 14, 1);
                a.dot(x, top + h - 3, 4)
            }
        }
    }
    for x in [0, 298] {
        for j in 0..10 {
            a.bar(x, 44 + j * 4, 22, 3, 1);
            a.bar(x, 47 + j * 4, 22, 1, 5)
        }
    }
    for x in [38, 267] {
        a.bar(x - 2, 31, 19, 44, 4);
        for k in 0..3 {
            let y = 32 + 14 * k;
            a.bar(x - 1, y, 17, 14, 1);
            a.bar(x, y + 1, 15, 10, 3);
            a.bar(x, y + 1, 15, 1, 5);
            a.bar(x + 5, y + 5, 5, 2, if x == 267 && k == 1 { 13 } else { 6 });
        }
    }
    for (x, value) in [(84, 0.44), (235, 0.56)] {
        a.dial(x, 68, 10, value, false);
    }
    a.dial(193, 53, 32, speed as f32 / 300., false);
    a.dial(126, 53, 32, rpm, true);
    // Two side spokes join a wide, tapered pad. The third spoke continues
    // below the hub. Draw the leather rim over the joins.
    for j in 0..21 {
        for i in -99i32..=99 {
            let y = 87 + j - (i.abs() - 50).max(0) / 4;
            a.dot(
                160 + i,
                y,
                match j {
                    0 => 6,
                    1..=4 => 4,
                    5..=15 => 3,
                    16 => 4,
                    _ => 1,
                },
            );
        }
    }
    a.bar(147, 111, 27, 33, 1);
    a.bar(150, 111, 21, 33, 3);
    for j in 0..56 {
        let w: i32 = match j {
            0..=17 => 55,
            18..=44 => 55 - (j - 17) * 3 / 2,
            _ => 14,
        };
        for i in -w..=w {
            let y = 80 + j + i * i / 420;
            let c = if i.abs() >= w - 1 {
                1
            } else if i.abs() == w - 2 {
                4
            } else {
                match j {
                    0 => 7,
                    1 => 5,
                    2..=6 => 4,
                    7..=30 => 3,
                    31..=53 => 2,
                    _ => 1,
                }
            };
            a.dot(160 + i, y, c);
        }
    }
    for y in 0..144 {
        for x in 0..320 {
            let dx = x - 160i32;
            let dy = y - 115;
            let r = ((dx * dx + dy * dy) as f32).sqrt() as i32;
            if (101..=114).contains(&r) {
                let lit = dy < -45;
                let c = match r {
                    114 => 1,
                    113 if lit => 7,
                    112..=113 => 5,
                    110..=111 if lit => 6,
                    108..=111 => 4,
                    104..=107 => 3,
                    102..=103 => 2,
                    _ => 1,
                };
                a.dot(x, y, c)
            }
        }
    }
    for (r, c) in [(15, 1), (14, 5), (13, 11), (12, 12)] {
        a.disc(160, 104, r, c)
    }
    for j in 0..16 {
        let w = if j < 10 {
            j + 1
        } else {
            11 - (j - 10) * (j - 10) / 4
        };
        a.bar(160 - w, 95 + j, 2 * w + 1, 1, 15);
    }
    a.line(157, 101, 160, 97, 11);
    a.line(160, 97, 163, 101, 11);
    a.bar(158, 100, 5, 1, 11);
    a.label(160, 104, "LOTUS", 11);
    a.pixels
}

pub const NIGHT: [u32; 16] = [
    0, 0x03050d, 0x0b1020, 0x151d31, 0x293049, 0x526188, 0x92acd4, 0xffefb5, 0x17091a, 0x320e20,
    0x530e24, 0x77142b, 0x9d1c31, 0xbe3941, 0xd78f32, 0x113532,
];

pub fn bonnet(duo: bool, night: bool) -> Vec<u8> {
    let source = include_bytes!("../data/bonnet.idx");
    let mut a = Art {
        pixels: source[..320 * if duo { 48 } else { 160 }].to_vec(),
    };
    for sign in [-1, 1] {
        let x = |d: i32| if sign < 0 { 159 - d } else { 160 + d };
        if night {
            // The broad top tilts back from the elevated front edge
            // towards the transverse hinge. Only the housings are visible.
            for j in 0..36 {
                let inside = 51 + j / 3;
                let outside = 136 + j / 2;
                for d in inside..=outside {
                    let u = d - inside;
                    let v = outside - d;
                    let row = 9 + j + ((d - 65) * (d - 65) / 2500);
                    let c = if j == 35 || v == 0 || u == 0 {
                        1
                    } else if u < j / 3 + 1 {
                        if u == 1 {
                            4
                        } else {
                            2
                        }
                    } else if j == 0 {
                        6
                    } else if j == 1 {
                        5
                    } else if u == j / 3 + 1 || v == 1 {
                        13
                    } else if j < 5 {
                        12
                    } else if j < 18 + v / 11 {
                        11
                    } else if j < 31 {
                        10
                    } else {
                        8
                    };
                    a.dot(x(d), row, c);
                }
            }
        }
    }
    a.pixels
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn screen_split() {
        for night in [false, true] {
            let pixels = bonnet(false, night);
            assert_eq!(bonnet(true, night), pixels[..320 * 48]);
            assert!(pixels[320 * 48..].iter().all(|&p| p > 0 && p < 16));
            assert_eq!(pixels[320 * 18 + 52] != 0, night);
            assert_eq!(pixels[320 * 18 + 267] != 0, night);
            assert_eq!(pixels[320 * 18 + 160], 0);
        }
    }
    #[test]
    fn independent_dials() {
        for duo in [false, true] {
            let still = cockpit(duo, 0, 0);
            let tach = cockpit(duo, 0, 54);
            let speed = cockpit(duo, 228, 0);
            let width = if duo { 32 } else { 80 };
            assert_ne!(tach, still);
            assert_ne!(speed, still);
            for (i, p) in still.iter().enumerate() {
                if !(160 - width..160).contains(&(i % 320)) {
                    assert_eq!(*p, tach[i])
                }
                if !(160..160 + width).contains(&(i % 320)) {
                    assert_eq!(*p, speed[i])
                }
            }
        }
    }
}
