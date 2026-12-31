//! Original indexed artwork for the two forward cameras. The host builds
//! strips for each needle independently, so no gauge costs a sprite layer.
pub const LEATHER: [u32; 16] = [
    0, 0x080c14, 0x10161f, 0x202936, 0x34445b, 0x51698a, 0x809bc0, 0xb7d2ef, 0x59462f, 0xae925f,
    0xdac08b, 0xffefd0, 0xffc42c, 0xf5472b, 0x81201e, 0x124037,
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
    // A black bezel, recessed glass and a narrow reflection along the top.
    fn dial(&mut self, x: i32, y: i32, r: i32, value: f32, tach: bool) {
        let big = r > 16;
        let scale = if tach { 8 } else { 9 };
        let pos = |n: f32, d: i32| {
            let a = (135. + 270. * n).to_radians();
            (
                x + (a.cos() * d as f32).round() as i32,
                y + (a.sin() * d as f32).round() as i32,
            )
        };
        self.disc(x, y + 1, r, 4);
        self.disc(x, y - 1, r, 1);
        self.disc(x, y, r - 1, 2);
        self.disc(x, y, r - 2, 1);
        self.disc(x, y, r - 3, 2);
        for j in -r + 4..-1 {
            let w = (((r - 3) * (r - 3) - j * j) as f32).sqrt() as i32;
            self.bar(x - w, y + j, w + 1, 1, if j < -r / 2 { 4 } else { 3 });
            self.bar(x + 1, y + j, w, 1, 3);
        }
        for i in 0..=scale * 4 {
            let major = i % 4 == 0;
            if !major && !big && (r < 10 || i % 2 != 0) {
                continue;
            }
            let f = i as f32 / (scale * 4) as f32;
            let (u, v) = pos(f, r - 3);
            let (a, b) = pos(
                f,
                r - if major {
                    if big {
                        6
                    } else {
                        5
                    }
                } else {
                    3
                },
            );
            let ink = if tach && f >= 0.875 {
                13
            } else if major {
                11
            } else {
                6
            };
            self.line(u, v, a, b, ink);
            if big && i % (if tach { 8 } else { 12 }) == 0 {
                let (a, b) = pos(f, r - if tach { 10 } else { 12 });
                self.label(
                    a,
                    b - 2,
                    &(if tach { i / 4 } else { i / 12 * 100 }).to_string(),
                    ink,
                );
            }
        }
        if big {
            self.label(x, y + 12, if tach { "X1000" } else { "KMH" }, 7);
        }
        let (u, v) = pos(value, r - 5);
        let (a, b) = pos(value, -3);
        self.line(a, b + 1, u, v + 1, 1);
        self.line(a, b, u, v, 11);
        self.line(x, y, (x + u) / 2, (y + v) / 2, 12);
        self.disc(x, y, if big { 2 } else { 1 }, 1);
        self.dot(x, y - 1, 7);
    }

    fn switches(&mut self, x: i32, top: i32, right: bool) {
        self.bar(x - 2, top - 2, 20, 45, 5);
        self.bar(x - 1, top - 2, 19, 44, 1);
        for i in 0..3 {
            let y = top + 14 * i;
            self.bar(x, y, 16, 12, 2);
            self.bar(x + 1, y, 14, 10, 4);
            self.bar(x + 1, y, 14, 1, 6);
            self.bar(x + 1, y + 7, 14, 3, 3);
            let ink = if i == 2 { 6 } else { 7 };
            if right && i == 0 {
                self.line(x + 5, y + 7, x + 8, y + 2, ink);
                self.line(x + 8, y + 2, x + 11, y + 7, ink);
                self.bar(x + 5, y + 7, 7, 1, ink);
            } else if i == 2 {
                self.bar(x + 4, y + 3, 8, 5, ink);
                self.bar(x + 5, y + 4, 6, 3, 4);
                for k in [6, 8, 10] {
                    self.bar(x + k, y + 4, 1, 3, ink);
                }
            } else {
                self.disc(x + 9, y + 5, 2, ink);
                self.bar(x + 8, y + 4, 3, 3, 4);
                for j in [3, 5, 7] {
                    self.line(x + 3, y + j + i, x + 6, y + j, ink)
                }
            }
        }
    }

    fn trim(&mut self) {
        // Padded rail over the tan knee panel and the recessed centre stack.
        for x in 0..320 {
            let top = 24 - (x - 160i32).abs() / 25;
            self.bar(x, top, 1, 144, if x < 252 { 9 } else { 10 });
            self.bar(x, top, 1, 40, 4);
            self.bar(x, top, 1, 2, 6);
            self.bar(x, top + 3, 1, 3, 5);
            self.bar(x, top + 34, 1, 3, 3);
            self.bar(x, top + 39, 1, 4, 11);
            self.bar(x, top + 43, 1, 22, 10);
            if x < 254 {
                self.bar(x, 89, 1, 31, 8);
                self.bar(x, 92, 1, 22, 9);
                self.bar(x, 116, 1, 28, 2);
                self.bar(x, 120, 1, 24, 1);
            }
        }
        for j in 0..66 {
            let w = 28 + j / 4;
            self.bar(0, 78 + j, w, 1, 8);
            self.bar(0, 78 + j, w - 3, 1, 10);
            self.dot(w - 4, 78 + j, 11);
        }
        for y in 0..24 {
            let w = 89 - y / 2;
            self.bar(158 - w, 120 + y, 2 * w, 1, 2);
            self.bar(163 - w, 120 + y, 2 * w - 10, 1, 1);
        }
        // Slanted vent beside the driver.
        for y in 0..16 {
            let x = 9 + y / 3;
            self.bar(x, 91 + y, 23, 1, if y == 15 { 11 } else { 1 });
            if y % 3 == 1 {
                self.bar(x + 2, 91 + y, 19, 1, 4);
            }
        }
        self.disc(221, 101, 9, 10);
        self.disc(221, 101, 8, 8);
        self.disc(221, 101, 7, 1);
        self.disc(220, 99, 4, 3);
        self.bar(218, 98, 5, 1, 6);
        for j in 0..67 {
            let x = 257 - j / 13;
            self.bar(x, 77 + j, 63, 1, 8);
            self.bar(x + 2, 77 + j, 61, 1, 11);
            self.bar(x + 4, 77 + j, 59, 1, 10);
        }
        self.bar(264, 85, 56, 59, 8);
        self.bar(265, 86, 55, 58, 2);
        self.bar(266, 87, 54, 23, 4);
        self.bar(267, 88, 53, 1, 6);
        self.bar(268, 91, 36, 6, 2);
        self.bar(270, 93, 30, 1, 1);
        self.bar(272, 94, 23, 1, 5);
        self.bar(306, 91, 12, 6, 3);
        self.dot(308, 93, 13);
        for x in (268..316).step_by(7) {
            self.bar(x, 100, 6, 5, 2);
            self.bar(x, 100, 6, 1, 6);
            self.bar(x + 2, 102, 2, 1, 7);
            self.bar(x, 106, 5, 2, 3);
        }
        self.bar(266, 112, 54, 32, 3);
        for x in [277, 307] {
            self.disc(x, 128, 10, 1);
            self.disc(x, 128, 9, if x == 277 { 13 } else { 6 });
            self.disc(x, 129, 8, 2);
            self.disc(x, 128, 6, 4);
            self.line(x, 128, x - 3, 123, 11);
        }
    }
    fn binnacle(&mut self) {
        for x in 13..307i32 {
            let d = (x - 160).abs();
            let corner = (d - 117).max(0);
            let top = 10 + d * d / 2000 + corner * corner / 49;
            let bottom = 77 + d * d / 4200 - ((d - 139).max(0)).pow(2) / 8;
            self.bar(x, top, 1, bottom - top + 4, 8);
            self.bar(x, top, 1, bottom - top + 2, 1);
            self.bar(x, top, 1, bottom - top, 3);
            self.bar(x, top, 1, 1, 7);
            self.bar(x, top + 1, 1, 2, 6);
            self.bar(x, top + 3, 1, 2, 5);
            self.bar(x, top + 5, 1, 3, 4);
            if d < 136 {
                self.bar(x, top + 9, 1, bottom - top - 12, 1);
                self.bar(x, top + 13, 1, bottom - top - 18, 2);
                self.dot(x, bottom - 2, 4);
            } else if d < 144 {
                self.bar(x, top + 5, 1, bottom - top - 7, 4);
            }
        }
        self.switches(29, 35, false);
        self.switches(275, 34, true);
        for x in [57, 258] {
            self.disc(x, 58, 7, 1);
            self.disc(x, 57, 6, 4);
            self.disc(x, 57, 5, 3);
            self.line(x - 1, 54, x + 2, 60, 7);
        }
        for x in [94, 222] {
            self.disc(x, 34, 4, 1);
            self.disc(x, 34, 3, 5);
            self.disc(x, 34, 2, 2);
            self.dot(x, 33, 7);
        }
        for (x, c) in [(55, 13), (65, 12), (244, 14), (254, 13), (264, 14)] {
            self.bar(x - 1, 36, 8, 7, 1);
            self.bar(x, 37, 6, 5, c);
            self.bar(x + 1, 38, 4, 1, if c == 13 { 12 } else { 8 });
        }
    }

    fn spokes(&mut self) {
        // Local coordinates on the wheel face. The two shoulders widen again
        // where the leather wraps into the rim. Keep the horn pad separate.
        let cx = 158;
        for i in -90i32..=90 {
            let x = i.abs();
            let root = (x - 68).max(0);
            let flare = root * root / 16;
            let top = 83 + (x - 54).max(0) / 5 - flare;
            let bottom = 106 - (x - 54).max(0) / 5 + flare;
            for y in top..=bottom {
                let edge = (y - top).min(bottom - y);
                let ink = match edge {
                    0 => 1,
                    1 if y < 94 => 5,
                    2..=3 if y < 94 && x > 59 => 4,
                    1..=4 if y > 94 => 2,
                    _ if x > 77 => 2,
                    _ => 3,
                };
                self.dot(cx + i, y, ink);
            }
        }
        // Stem and the two fillets at six o'clock.
        for y in 120..=180 {
            let f = (y - 151).max(0);
            let radius: i32 = 11 + f * f / 22;
            for i in -radius..=radius {
                let ink = match radius - i.abs() {
                    0 => 1,
                    1 if i < 0 => 5,
                    2..=3 if i < 0 => 4,
                    1..=3 => 2,
                    _ => 3,
                };
                self.dot(cx + i, y, ink);
            }
        }
        // A continuous curve from the lower end of each side seam down
        // to the narrow neck. The outer edge of the pad leans inwards.
        for i in -55i32..=55 {
            let x = i.abs();
            let top = 70 + (x * x + 136) / 272 + (x - 52).max(0);
            let bottom = if x <= 10 {
                132
            } else if x <= 51 {
                let dx = 52 - x;
                105 + (dx * dx * 26 + 882) / 1764
            } else {
                105 - (x - 51) * 6
            };
            for y in top..=bottom {
                let seam = 55 - x - (y - 80).max(0) / 6;
                let ink = match (seam, y - top, bottom - y) {
                    (..=0, _, _) | (_, _, 0..=1) | (_, 0, _) => 1,
                    (1, _, _) if i < 0 => 4,
                    (1..=2, _, _) => 2,
                    (_, 1, _) if i < 30 => 7,
                    (_, 1..=2, _) => 5,
                    (_, 3, _) => 4,
                    (_, _, 2..=3) => 2,
                    _ if y < 80 - i / 6 => 4,
                    _ if y > 106 - i / 4 => 2,
                    _ => 3,
                };
                self.dot(cx + i, y, ink);
            }
        }
        for (r, c) in [(12, 1), (11, 5), (10, 8), (9, 12)] {
            self.disc(cx, 94, r, c);
        }
        for j in 0..12 {
            let w = if j < 8 {
                j + 1
            } else {
                8 - (j - 8) * (j - 8) / 2
            };
            self.bar(cx - w, 87 + j, 2 * w + 1, 1, 15);
        }
        self.line(cx - 2, 92, cx, 89, 11);
        self.line(cx, 89, cx + 2, 92, 11);
        self.label(cx, 94, "LOTUS", 11);
    }
    // Sample all three spokes, the pad and the badge around the same pivot.
    // The light reflected on the leather stays fixed relative to the glass.
    fn wheel(&mut self, steer: i32) {
        let mut layer = Self::new(192);
        layer.spokes();
        let (sin, cos) = wheel_angle(steer).sin_cos();
        for y in 0..144i32 {
            for x in 56..261i32 {
                let dx = (x - 158) as f32 * 0.93;
                let dy = (y - 96) as f32;
                let rr = dx * dx + dy * dy;
                if rr >= 94. * 94. {
                    continue;
                }
                let u = dx * cos + dy * sin;
                let v = dy * cos - dx * sin;
                if rr < 80. * 80. {
                    let ix = 158 + (u / 0.93).round() as i32;
                    let iy = 96 + v.round() as i32;
                    let c = layer.pixels[(iy * 320 + ix) as usize];
                    if c != 0 {
                        self.dot(x, y, c)
                    }
                } else {
                    let lit = dy < -35. || (dx < 0. && dy < 16.);
                    let r = rr.sqrt() as i32;
                    let c = match r {
                        93 | 80 => 1,
                        _ if v < 0. && u.abs() < 3.0 => {
                            if u.abs() < 1.6 {
                                12
                            } else {
                                8
                            }
                        }
                        92 if lit => 7,
                        91..=92 => 5,
                        89..=90 if lit => 6,
                        87..=90 => 4,
                        84..=86 => 3,
                        82..=83 => 2,
                        81 if dy > 10. => 5,
                        _ => 1,
                    };
                    self.dot(x, y, c);
                }
            }
        }
    }
}
fn wheel_angle(steer: i32) -> f32 {
    assert!((-4..=4).contains(&steer));
    (steer as f32 * 6.).to_radians()
}
// Split screen uses the solo instrument housing at 40% on both axes.
impl Art {
    fn mini_dial(&mut self, x: i32, y: i32, r: i32, v: f32) {
        self.disc(x, y + 1, r, 4);
        self.disc(x, y, r, 1);
        self.disc(x, y, r - 1, 3);
        self.disc(x, y, r - 2, 2);
        let point = |s: f32, d: i32| {
            let a = (135. + 270. * s).to_radians();
            (
                x + (d as f32 * a.cos()).round() as i32,
                y + (d as f32 * a.sin()).round() as i32,
            )
        };
        for i in 0..=4 {
            let (u, w) = point(i as f32 * 0.25, r - 1);
            self.dot(u, w, if i == 4 { 13 } else { 7 });
        }
        let (u, w) = point(v, r - 2);
        self.line(x, y, u, w, 11);
        self.dot(x, y, 12);
    }
    fn small_switches(&mut self, x: i32, y: i32, right: bool) {
        let w = 6;
        let h = 6;
        self.bar(x - 1, y - 1, w + 2, 3 * h + 1, 1);
        for k in 0..3 {
            let t = y + k * h;
            self.bar(x, t, w, h - 1, 4);
            self.bar(x, t, w, 1, 6);
            self.bar(x, t + h - 2, w, 1, 3);
            let u = x + w / 2;
            if k == 2 {
                self.bar(u - 2, t + 2, 4, 3, 6);
                self.bar(u - 1, t + 3, 2, 1, 3);
            } else if k == 0 && right {
                self.dot(u - 1, t + 1, 7);
                self.dot(u - 2, t + 2, 7);
                self.dot(u, t + 2, 7);
                self.bar(u - 2, t + 3, 3, 1, 7);
            } else {
                self.bar(u, t + 2, 2, 2, 7);
                self.bar(u - 2, t + 1 + k, 2, 1, 6);
                self.bar(u - 2, t + 3 + k, 2, 1, 6);
            }
        }
    }
}
fn duo_cockpit(speed: i32, rev: i32) -> Vec<u8> {
    let mut a = Art::new(32);
    let mut master = Art::new(144);
    master.binnacle();
    let scale = 0.4f32;

    let fx = |x: i32| (159.5 + (x as f32 - 159.5) * scale).round() as i32;
    // Anchor the continuous base, not its two outer shadow tips, to line 31.
    // The hardware strip remains at y=80..111 in both 112-line viewports.
    const TOP: i32 = 3;
    let fy = |y: i32| TOP + ((y - 10) as f32 * scale).round() as i32;
    // A single profile across both flanks, sampled from the outer solo trim.
    // 24 lines at split-screen scale, with a dark seam and an ivory highlight.
    const FLANK: [u8; 24] = [
        6, 5, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 3, 4, 11, 10, 10, 10, 10, 10, 10, 10, 10, 8,
    ];
    for (row, color) in a.pixels.chunks_exact_mut(320).skip(8).zip(FLANK) {
        row.fill(color);
    }
    // Draw the housing over the trim so its curved ends meet the same profile.
    for x in 96..224i32 {
        // Use the same factor on both axes. Preserve the upper glint.
        let sx = (159.5 + (x as f32 - 159.5) / scale).round() as i32;
        if !(0..320).contains(&sx) {
            continue;
        }
        let mut first = true;
        for y in TOP..32 {
            let sy = 10 + ((y - TOP) as f32 / scale).round() as i32;
            let col = master.pixels[(sy * 320 + sx) as usize];
            if col != 0 {
                a.dot(x, y, if first { 7 } else { col });
                first = false;
            }
        }
    }
    for (x, c) in [(55, 13), (65, 12), (244, 14), (254, 13), (264, 14)] {
        a.bar(fx(x), fy(37), 2, 2, c);
        a.bar(
            fx(x),
            fy(37),
            1,
            1,
            if c == 13 {
                12
            } else if c == 12 {
                11
            } else {
                8
            },
        );
    }
    for x in [57, 258] {
        let u = fx(x);
        let t = fy(57);
        a.disc(u, t, 2, 3);
        a.line(u - 1, t - 1, u, t + 1, 6);
    }
    a.small_switches(fx(29), fy(35), false);
    a.small_switches(fx(275), fy(34), true);
    for (x, y, v) in [(90, 60, 0.42), (158, 34, 0.29), (226, 60, 0.61)] {
        a.mini_dial(fx(x), fy(y), 4, v);
    }
    let r = 10;
    a.dial(
        fx(124),
        fy(48),
        r,
        (1080. + rev as f32 * 5920. / 54.) / 8000.,
        true,
    );
    a.dial(fx(192), fy(48), r, speed as f32 / 300., false);
    a.pixels
}

pub fn cockpit(duo: bool, speed: i32, rev: i32, steer: i32) -> Vec<u8> {
    if duo {
        return duo_cockpit(speed, rev);
    }
    let mut a = Art::new(144);
    let rpm = (1080. + rev as f32 * 5920. / 54.) / 8000.;
    let velocity = speed as f32 / 300.;
    a.trim();
    a.binnacle();
    for (x, y, v) in [(90, 60, 0.42), (158, 34, 0.29), (226, 60, 0.61)] {
        a.dial(x, y, 11, v, false)
    }
    a.dial(124, 48, 24, rpm, true);
    a.dial(192, 48, 24, velocity, false);
    a.wheel(steer);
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
    fn rim_follows_steering() {
        let mut last = -1;
        for steer in -4..=4 {
            let frame = cockpit(false, 0, 0, steer);
            let mut sum = 0;
            let mut count = 0;
            for (i, &ink) in frame[..320 * 24].iter().enumerate() {
                if ink == 12 {
                    sum += i % 320;
                    count += 1;
                }
            }
            assert!(count > 0);
            let marker = (sum / count) as i32;
            assert!(marker > last);
            if steer == 0 {
                assert_eq!(marker, 158);
            }
            last = marker;
        }
    }
    #[test]
    fn duo_without_wheel() {
        let panel = cockpit(true, 132, 41, 0);
        assert_eq!(panel.len(), 320 * 32);
        for pose in -4..=4 {
            assert_eq!(cockpit(true, 132, 41, pose), panel);
        }
        let solo = cockpit(false, 132, 41, 0);
        for (y, row) in panel.chunks_exact(320).enumerate() {
            assert!(row[..96].iter().chain(&row[224..]).all(|&p| p == row[0]));
            assert_eq!(row[0] == 0, y < 8);
        }
        for (y, source) in [(8, 18), (9, 21), (10, 27), (20, 52), (22, 57), (24, 65)] {
            assert_eq!(panel[y * 320], solo[source * 320]);
        }
        assert!(panel[..3 * 320].iter().all(|&p| p == 0));
        assert_eq!(panel[3 * 320 + 160], 7);
        let bottom = &panel[31 * 320..];
        assert!(bottom[102..218].iter().all(|&p| p != 0));
        assert_eq!((bottom[110], bottom[160], bottom[210]), (1, 8, 1));
        assert_eq!(panel[30 * 320 + 160], 1);
    }
    #[test]
    fn independent_dials() {
        for duo in [false, true] {
            for steer in -4..=4 {
                let still = cockpit(duo, 0, 0, steer);
                let tach = cockpit(duo, 0, 54, steer);
                let speed = cockpit(duo, 228, 0, steer);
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
}
