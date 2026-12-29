#[path = "colors.rs"]
mod colors;
fn long(b: &[u8], p: usize) -> usize {
    word(b, p) * 65536 + word(b, p + 2)
}
fn pair(b: &[u8], p: usize, delta: usize, x: usize) -> usize {
    let s = 7 - x % 8;
    (((b[p] >> s) & 1) + 2 * ((b[p + delta] >> s) & 1)) as usize
}
fn rgb(v: usize) -> u32 {
    (((v >> 8) * 65536 + ((v >> 4) & 15) * 256 + (v & 15)) * 16) as u32
}
use font8x8::{UnicodeFonts, BASIC_FONTS};
use lotus_arcade::{projection::*, race::*, *};
pub const ICE: u32 = 0xfff4da;
pub const SUN: u32 = 0xffbc47;
const INK: u32 = 0x111531;
const CYAN: u32 = 0x59efdf;
pub struct Canvas(pub Vec<u32>, i32, pub bool);
struct Instruments {
    mph: usize,
    revs: usize,
    fuel: usize,
    rank: u16,
    progress: usize,
}
impl Instruments {
    fn new(
        speed: usize,
        rev_speed: usize,
        gear: usize,
        fuel: usize,
        rank: u16,
        progress: usize,
    ) -> Self {
        let ratio = [368, 602, 903, 1200, 1488][gear - 1];
        let rpm = rev_speed * 65536 / (ratio * 8192 / 192);
        Self {
            mph: speed * 200 / 8192,
            revs: (rpm * 28 / 6500).min(36),
            fuel: fuel * 37 >> 16,
            rank,
            progress,
        }
    }
}
fn car_image(stage: usize, pose: usize) -> usize {
    match stage {
        0 => pose,
        1..=4 => 9 + (stage - 1) * 5 + [0, 0, 1, 1, 2, 3, 3, 4, 4][pose],
        5..=8 => 29 + (stage - 5) * 3 + pose / 3,
        9..=15 => 43 + (stage - 9) * 3 - pose / 3,
        _ => 62,
    }
}
impl Canvas {
    pub fn new() -> Self {
        Self(vec![0; 320 * 224], 224, false)
    }
    fn rect(&mut self, x: i32, y: i32, w: i32, h: i32, c: u32) {
        let l = x.clamp(0, 320) as usize;
        let r = (x + w).clamp(0, 320) as usize;
        if l >= r {
            return;
        }
        for j in y.max(0)..(y + h).min(224) {
            let k = j as usize * 320;
            self.0[k + l..k + r].fill(c)
        }
    }
    fn text(&mut self, x: i32, y: i32, s: &str, k: i32, c: u32) {
        for (i, ch) in s.chars().enumerate() {
            if let Some(g) = BASIC_FONTS.get(ch) {
                for (j, b) in g.iter().enumerate() {
                    for a in 0..8 {
                        if b & (1 << a) != 0 {
                            self.rect(x + (i as i32 * 8 + a) * k, y + j as i32 * k, k, k, c)
                        }
                    }
                }
            }
        }
    }
    pub fn center(&mut self, y: i32, s: &str, k: i32, c: u32) {
        self.text(160 - s.len() as i32 * 4 * k, y, s, k, c)
    }
    // Pre-rendered lettering keeps the title independent of installed fonts.
    fn tribute(&mut self) {
        const LETTERS: &[u8; 112 * 34 * 4] = include_bytes!("../data/tribute.rgba");
        for (i, pixel) in LETTERS.chunks_exact(4).enumerate() {
            let alpha = pixel[3] as u32;
            if alpha == 0 {
                continue;
            }
            let dst = &mut self.0[(95 + i / 112) * 320 + 138 + i % 112];
            let blend = |src: u8, shift: u32| {
                (src as u32 * alpha + ((*dst >> shift) & 255) * (255 - alpha) + 127) / 255
            };
            *dst = blend(pixel[0], 16) << 16 | blend(pixel[1], 8) << 8 | blend(pixel[2], 0);
        }
    }
    #[cfg(feature = "arcade-ui")]
    fn picture(&mut self, raw: &[u8], scale: usize) {
        for y in 0..224 {
            for x in 0..320 {
                let p = 3 * (y * 320 * scale + x) * scale;
                self.0[y * 320 + x] = u32::from_be_bytes([0, raw[p], raw[p + 1], raw[p + 2]])
            }
        }
    }
    fn sprite(&mut self, b: &[u8], idx: usize, cx: i32, bottom: i32, top: i32, pal: &[usize; 16]) {
        let start = long(b, idx * 4);
        let a = &b[start..];
        let w = word(a, 0);
        let h = word(a, 2);
        let n = word(a, 4);
        let plane = word(a, 6);
        let stride = w.div_ceil(16) * 2;
        assert_eq!(
            stride * h,
            plane,
            "idx={idx} bank={} start={start}",
            b.len()
        );
        for j in 0..h {
            let y = bottom - h as i32 + j as i32;
            if y < top || y >= self.1 {
                continue;
            }
            for x in 0..w {
                let col = cx - w as i32 / 2 + x as i32;
                if !(0..320).contains(&col) {
                    continue;
                }
                let p = 8 + j * stride + x / 8;
                let mask = 128 >> (x % 8);
                if a[p + n * plane] & mask == 0 {
                    continue;
                }
                let mut k = 0;
                for bit in 0..n {
                    if a[p + bit * plane] & mask != 0 {
                        k |= 1 << bit
                    }
                }
                self.0[y as usize * 320 + col as usize] = rgb(pal[k]);
            }
        }
    }
    fn dashboard(&mut self, y: i32, c: Car, gauges: Instruments) {
        let Instruments {
            mph,
            revs,
            fuel,
            rank,
            ..
        } = gauges;
        let b = bank(80);
        let pal = [0, 0, 0xfff, 0x0ce, 0x0a0, 0xcc0, 0xc00, 0x0aa];
        let mut pix = |x: usize, t: usize, k: usize| {
            if k != 0 && x < 42 {
                self.0[(y as usize + t) * 320 + 278 + x] = rgb(pal[k])
            }
        };
        for j in 0..92 {
            for x in 0..48 {
                let off = x / 16 * 748 + 4 + j * 4 + (x % 16) / 8;
                pix(x, j + 2, pair(b, off, 2, x))
            }
        }
        let base = 2448;
        for (x0, y0, width, height, ptr, plane) in [
            (8, 10, 3, 7, base + 740 + (c.gear as usize - 1) * 21, 105),
            (0, 72, 5, 22, base + 1090 + (rank as usize - 1) * 110, 2200),
        ] {
            for j in 0..height {
                for x in 0..width * 8 {
                    pix(x0 + x, y0 + j, pair(b, ptr + j * width + x / 8, plane, x))
                }
            }
        }

        for i in 0..3 {
            let d = mph / [100, 10, 1][i] % 10;
            for j in 0..7 {
                for x in 0..8 {
                    pix(
                        8 + 8 * i + x,
                        26 + j,
                        pair(b, base + 950 + d * 7 + j, 70, x),
                    )
                }
            }
        }
        for (yy, off, n) in [(44, 0, revs), (58, 185, fuel)] {
            for x in 0..40 {
                let k = pair(b, base + off + n * 5 + x / 8, 370, x);
                if k > 0 {
                    for j in 0..3 {
                        pix(x, yy + j, k + 3)
                    }
                }
            }
        }
    }
    fn view(&mut self, r: &Race, i: usize) {
        let c = r.cars[i];
        let (seg, f) = segment(r.course, c.distance);
        let phase = (f * 4096 / LAP as usize) as i32;

        self.draw_at(r, i, seg, phase, c.x * 2048 / 192, None);
    }
    fn draw_at(
        &mut self,
        r: &Race,
        i: usize,
        seg: usize,
        phase: i32,
        lateral: i32,

        sample: Option<&[u8]>,
    ) {
        let v = r.setup.view(i as u16).unwrap();
        let y = v.y as i32;
        let h = if sample.is_some() {
            112
        } else {
            v.height as i32
        };
        let c = r.cars[i];
        let a = bank(r.course as usize);
        let n = word(a, 0);
        let colors = |k: usize| word(a, 4 + 2 * k);
        let mut pal = [
            0,
            0xc44,
            0xa00,
            0x600,
            0x222,
            0x666,
            0xccc,
            0x040,
            0xc80,
            0xb50,
            0x640,
            0x420,
            colors(0),
            colors(1),
            colors(2),
            0,
        ];
        let map = Road::project(r.course, seg, phase, lateral, h - 16, self.2);
        let hor = 8 + map.horizon;
        let sky_pitch = sample.map_or(map.pitch, |d| {
            Road::incline(r.course, word(d, 12), word(d, 14) as i32)
        });
        let mountain_top = pitch_origin(map.pitch as i16) as i32 >> 1;
        let mut lines = [Line::default(); 216];
        map.scan_arcade(&mut lines);
        self.rect(0, y, 320, h, 0);
        let base = h - 9;

        let mountains = bank(96 + word(a, 2));
        let turn = |k: usize| a[164 + 12 * k] as i8 as i32;
        let heading = -32 * (0..seg).map(turn).sum::<i32>() - ((turn(seg) * 2 * phase) >> 8);
        let scroll = 1 + ((heading * 960) >> 12);
        let high = [0x222, 0x666, 0xccc, 0x040, colors(0), colors(1), colors(2)];
        for j in 0..hor {
            let native = (j - 8) * 96 / map.height;
            let sky = rgb(colors(
                11 + (6 + (native + 1 + sky_pitch.clamp(-240, 80).div_euclid(2)).div_euclid(4))
                    .clamp(0, 15) as usize,
            ));
            let row = ((y + j) * 320) as usize;
            self.0[row..row + 320].fill(sky);
            let my = j - 8 - ((mountain_top + 32) * map.height / 96 - 32);
            if my >= 32 {
                self.0[row..row + 320].fill(rgb(colors(3)));
                continue;
            }
            if my < 0 {
                continue;
            }
            for x in 0..320 {
                let u = (x as i32 + scroll).rem_euclid(960) as usize;
                let at = (u / 320 * 32 + my.min(31) as usize) * 40 + u % 320 / 8;
                let mut ix = 0;
                for b in 0..3 {
                    ix |= (((mountains[at + 3840 * b] >> (7 - u % 8)) & 1) as usize) << b
                }
                if ix < 7 {
                    self.0[row + x] = rgb(high[ix])
                }
            }
        }

        let road = bank(89);
        let stride = 4 * n as i32;

        for t in map.horizon..h - 8 {
            let Line {
                center: x,
                width: w,
                depth,
                pit,
                ..
            } = lines[t as usize];
            let band = if (map.phase + depth) & 1024 == 0 {
                3
            } else {
                7
            };
            // The ADF stores half-widths through 255. Extend the final pattern
            // around its center, never reading past the offset table.
            let mut source = w.min(255);
            if pit {
                // The disk only stores the widths encountered on the original flat grid.
                while source > 14
                    && long(road, pit_offset(source as u16) as usize) == u32::MAX as usize
                {
                    source -= 1;
                }
            }
            let pit_pattern = pit && source >= 14;
            let ptr = long(
                road,
                if pit_pattern {
                    pit_offset(source as u16)
                } else {
                    pattern_offset(source as u16)
                } as usize,
            ) + 42;
            let limit = if pit_pattern { (5 * w + 1) / 2 } else { 2 * w };
            let row = ((y + 8 + t) * 320) as usize;
            for px in 0..320 {
                let k = px - x + w;
                let color = if k >= 0 && k < limit {
                    let u = if w == source {
                        k
                    } else {
                        (2 * k + 1) * source / (2 * w)
                    } as usize;
                    pair(road, ptr + u / 8, 23662, u)
                } else {
                    0
                };
                self.0[row + px as usize] = rgb(colors(band + color))
            }
        }

        let position = seg as i32 * 4 + (phase >> 10);
        let limit = if self.2 { 48 } else { 32 };
        let density = video68::horizon::Horizon {
            smallest: 14,
            crowded: 20,
            retain: 4,
        };
        let flags = |idx: usize| scene_offset((idx / 4) as u16) as usize + 2 + idx % 4 * 2;
        let extended = self.2;
        let event = |step: i32| {
            let idx = ((position + step) % stride) as usize;
            let p = flags(idx);
            let k = a[p] as usize;
            // Supplement empty verges only with a nearby prop from this circuit.
            if extended && k == 0 && idx % 5 < 2 {
                for delta in [1, 2, 4, 7, 11, 16] {
                    let q = flags((idx + delta) % stride as usize);
                    let kind = a[q] as usize;
                    if matches!(kind,132..=140|143..=147|149..=155|157..=159|165..=171) {
                        let side = if (idx / 5) % 2 == 0 { 1 } else { -1 };
                        return (
                            kind,
                            side * (25 + (idx % 5) as i32 * 11 + (idx % 7) as i32),
                            true,
                        );
                    }
                }
            }
            (k, a[p + 1] as i8 as i32, false)
        };
        let load = if self.2 {
            (1..limit).filter(|&j| event(j).0 != 0).count() as u16
        } else {
            0
        };

        let cars = bank(110);
        let mut objects = Vec::with_capacity(68);
        for step in 1..limit {
            let (kind, side, extra) = event(step);
            if kind >= 128 {
                objects.push((
                    (horizon_column(step as u16) as i32 - (phase & 1023)) * 256
                        - 1
                        - sample.map_or(0, |d| word(d, 10) as i32 * 16),
                    kind,
                    side,
                    extra,
                    step,
                ));
            }
        }
        for (j, q) in r.cars.iter().enumerate() {
            if i == j || q.time != 0 {
                continue;
            }
            let (depth, side) = if let Some(data) = sample {
                let p = 20 + 6 * (j - 1);
                (long(data, p) as i32, word(data, p + 4) as i16 as i32 * 8)
            } else {
                let d = (q.distance - c.distance).rem_euclid(LAP);
                (
                    (d as i64 * stride as i64 * 262144 / LAP as i64) as i32,
                    q.x * 2048 / 192,
                )
            };
            if depth < limit * 262144 {
                objects.push((depth, j, side, false, 0));
            }
        }
        objects.sort_unstable_by_key(|item| std::cmp::Reverse(*item));
        for (precise, kind, side, extra, step) in objects {
            let depth = precise >> 8;
            let z = depth / 256;
            let smooth = if z < 64 { precise } else { z * 65536 };
            let Some((
                Line {
                    offset,
                    fixed_width,
                    ..
                },
                foot,
                clip,
            )) = map.object16(smooth)
            else {
                continue;
            };
            let anchor = |pos: i32| 140 + (((pos - lateral - offset) * fixed_width) >> 15);
            let x = anchor(0);
            let bottom = y + 8 + foot.min(map.height - 1);
            self.1 = y + 8 + clip;
            if kind < GRID {
                let st = word(road, car_stage_offset(z.min(127) as u16) as usize) as i16;
                if st < 0 && !extended {
                    continue;
                }
                let sx = anchor(side);
                let other = kind < r.players();
                let steer = if other { r.cars[kind].steering * 8 } else { 0 };
                let angle =
                    ((((284 - sx) >> 2) + ((-map.direction(depth)) >> 2) + steer) >> 3).clamp(0, 8);
                let idx = car_image(if st < 0 { 16 } else { st as usize }, angle as usize);
                self.sprite(cars, idx + if other { 0 } else { 63 }, sx, bottom, y, &pal);
                continue;
            }
            let stage = word(road, sign_offset((depth / 256).min(127) as u16) as usize) as i16;
            if extra && density.skip(stage as u16, load, step as u16, false) {
                continue;
            }
            if extra && (stage < 0 || stage > 15) {
                continue;
            }
            if stage < 0 {
                continue;
            }
            let stage = stage as usize;
            for (k, value) in colors::ROADSIDE[kind - 128].iter().enumerate() {
                if *value != 0 {
                    pal[8 + k] = *value
                }
            }
            if kind == 130 {
                let b = &bank(81)[23706..];
                let post = |side: i32| anchor(side * 264 * 8);
                for side in [-1, 1] {
                    self.sprite(b, stage, post(side), bottom, y, &pal)
                }
                if (7..17).contains(&stage) {
                    let by = bottom - [45, 37, 29, 27, 23, 19, 14, 10, 7, 5][stage - 7];
                    let pad = (word(b, long(b, stage * 4)) + word(b, long(b, (stage + 10) * 4)))
                        as i32
                        / 2;
                    for side in [-1, 1] {
                        self.sprite(b, stage + 10, post(side) - side * pad, by, y, &pal)
                    }
                    if stage < 15 {
                        self.sprite(b, stage + 20, x, by - 1, y, &pal)
                    }
                }
                continue;
            }
            let b = match kind {
                128 => &bank(81)[18590..],
                129 => &bank(81)[13474..],
                131 => bank(81),
                _ => bank(kind),
            };
            let col = anchor(side * 128);
            self.sprite(b, stage.min(long(b, 0) / 4 - 1), col, bottom, y, &pal)
        }
        self.1 = 224;
        let pose = ((36 + sample.map_or(c.steering * 8, |d| word(d, 2) as i16 as i32)) >> 3)
            .clamp(0, 8) as usize;
        let bottom = y + base;
        // The pit flag shares the low bit of the projected lateral offset.
        let player_x = 140 - i32::from(lines[map.height as usize - 1].pit);
        let left = player_x - word(cars, long(cars, pose * 4)) as i32 / 2;
        self.sprite(cars, pose, player_x, bottom, y, &pal);
        let parts = &bank(80)[7938..];
        let mut overlay = |k: usize, dx: i32, dy: i32| {
            let p = long(parts, k * 4);
            self.sprite(
                parts,
                k,
                left + dx + word(parts, p) as i32 / 2,
                bottom - 39 + dy + word(parts, p + 2) as i32,
                y,
                &pal,
            )
        };
        overlay(18 + i, [43, 39, 35, 32, 30, 30, 28, 27, 24][pose], 28);
        if c.braking {
            overlay(
                [21, 21, 22, 22, 22, 22, 22, 21, 20][pose],
                [24, 18, 12, 8, 5, 6, 5, 6, 6][pose],
                20,
            );
            overlay(
                [20, 21, 22, 22, 22, 22, 22, 21, 21][pose],
                [63, 60, 57, 56, 54, 54, 50, 48, 44][pose],
                20,
            )
        }
        let gauges = if let Some(d) = sample {
            Instruments::new(
                word(d, 0),
                word(d, 18),
                c.gear as usize,
                word(d, 4),
                word(d, 6) as u16,
                word(d, 16).saturating_sub(1),
            )
        } else {
            let fuel = 65535 - (c.fuel_used as usize * 65535 / (FINISH as usize * 11)).min(65535);
            Instruments::new(
                c.speed as usize * 621 * 8192 / 200000,
                c.speed as usize * 621 * 8192 / 200000,
                c.gear as usize,
                fuel,
                r.rank(i),
                (c.distance as usize * 64 / FINISH as usize).min(64),
            )
        };
        let top = y + 10;
        for j in 0..6 {
            for dx in -2..64i32 {
                let border = if j == 0 || j == 5 {
                    (-1..63).contains(&dx)
                } else if j == 2 || j == 3 {
                    dx.rem_euclid(16) >= 14
                } else {
                    true
                };
                if border {
                    self.rect(4 + dx, top + j, 1, 1, 0)
                } else if (2..4).contains(&j) && dx < gauges.progress as i32 {
                    self.rect(4 + dx, top + j, 1, 1, rgb(0xa00))
                }
            }
        }
        self.dashboard(y + h - 104, c, gauges);
        self.rect(0, y, 320, 8, 0);
        self.text(
            5,
            y,
            &format!(
                "P{}    COURSE {:02}    TOUR {}/2",
                i + 1,
                r.course + 1,
                (c.distance / LAP + 1).min(2)
            ),
            1,
            ICE,
        );
        self.text(246, y, &format!("{:3} KM/H", c.speed), 1, CYAN);
        if r.tick < 150 {
            self.center(
                y + (hor - 18).max(12),
                &format!("{}", 3 - r.tick / 50),
                2,
                ICE,
            )
        } else if c.time > 0 {
            self.center(y + (hor - 18).max(12), "ARRIVEE", 2, ICE)
        }
    }
    pub fn survey_label(&mut self, course: u8, phase: i32) {
        self.rect(0, 0, 320, 10, 0);
        self.center(
            1,
            &format!("F2   CIRCUIT {:02}    POSITION {:04}", course + 1, phase),
            1,
            CYAN,
        );
    }
    pub fn race(&mut self, r: &Race) {
        for i in 0..r.players() {
            self.view(r, i)
        }
        if r.done {
            self.rect(22, 33, 276, 158, INK);
            self.center(
                44,
                &format!("MANCHE {:02}   POINTS CUMULES", r.course + 1),
                1,
                SUN,
            );
            for i in 0..GRID {
                let name = if i < r.players() {
                    std::str::from_utf8(&r.setup.names[i]).unwrap().to_string()
                } else {
                    format!("CPU {:02}", i + 1)
                };
                self.text(
                    30 + ((r.rank(i) as i32 - 1) / 10) * 136,
                    60 + (r.rank(i) as i32 - 1) % 10 * 11,
                    &format!("{:02} {} {:03}", r.rank(i), name, r.scores[i]),
                    1,
                    if i < r.players() { CYAN } else { ICE },
                )
            }
            self.center(
                173,
                if r.course + 1 < r.setup.courses().end {
                    "ENTREE   MANCHE SUIVANTE"
                } else {
                    "FIN   ENTREE POUR REVENIR"
                },
                1,
                SUN,
            )
        }
    }
    pub fn menu(&mut self, p: &Panel) {
        self.0.fill(INK);
        let s = p.setup();
        let page = p.page();

        match page {
            Page::Home => {
                #[cfg(feature = "arcade-ui")]
                self.picture(include_bytes!("../data/ui0.rgb"), 3);
                #[cfg(not(feature = "arcade-ui"))]
                {
                    self.center(15, "LOTUS ESPRIT", 2, ICE);
                    self.center(36, "TURBO CHALLENGE", 2, ICE);
                    self.rect(41, 63, 238, 2, SUN);
                    self.center(82, "ARCADE", 2, CYAN);
                    for (j, text) in MENU.iter().enumerate() {
                        self.text(72, 128 + 24 * j as i32, text, 1, ICE);
                    }
                }
                self.tribute();
                self.rect(56, 176, 8, 8, 0x040404);
                let arrow = 128 + 24 * p.selection() as i32;
                for j in 0..7 {
                    self.rect(57, arrow + j, 4 - (3 - j).abs(), 1, 0xffbb00)
                }
                return;
            }
            Page::About => {
                #[cfg(feature = "arcade-ui")]
                self.picture(include_bytes!("../data/ui1.rgb"), 1);
                #[cfg(not(feature = "arcade-ui"))]
                {
                    self.center(28, "ABOUT", 2, SUN);
                    for (j, line) in CREDITS.iter().enumerate() {
                        self.center(78 + 18 * j as i32, line, 1, ICE);
                    }
                    self.center(184, "ESC   MENU", 1, CYAN);
                }
                return;
            }
            Page::Track => {
                #[cfg(feature = "arcade-ui")]
                self.picture(include_bytes!("../data/ui2.rgb"), 3);
                #[cfg(not(feature = "arcade-ui"))]
                {
                    self.center(34, "LOTUS ESPRIT", 2, SUN);
                    self.center(77, "TRACK SELECT", 1, CYAN);
                    self.text(116, 128, "LEFT / RIGHT", 1, ICE);
                }
                self.rect(52, 119, 35, 22, 0x002300);
                self.text(54, 124, TRACKS[s.track], 2, 0x66aa55);
                self.rect(0, 177, 320, 47, 0);
                self.center(184, "AUDIO OFF", 1, 0x66aa55);
                self.center(201, "ENTREE COURSE    ECHAP MENU", 1, ICE);
                return;
            }
            Page::Info => self.center(22, "GAME INFORMATION", 2, SUN),
            Page::Settings => {}
        }
        let gear = |m| if m { "MANUAL" } else { "AUTO" };
        let opts = [
            LEVELS[s.level],
            if s.two { "TWO" } else { "ONE" },
            std::str::from_utf8(&s.names[0]).unwrap(),
            gear(s.manual[0]),
            CONTROLS[s.controls[0]],
            std::str::from_utf8(&s.names[1]).unwrap(),
            gear(s.manual[1]),
            CONTROLS[s.controls[1]],
        ];
        match page {
            Page::Settings => {
                #[cfg(feature = "arcade-ui")]
                self.picture(include_bytes!("../data/ui3.rgb"), 3);
                #[cfg(not(feature = "arcade-ui"))]
                {
                    self.center(9, "SETTINGS", 2, SUN);
                    for (label, y) in [
                        ("LEVEL", 40),
                        ("PLAYERS", 64),
                        ("P1 NAME", 88),
                        ("GEAR", 96),
                        ("CONTROL", 112),
                        ("P2 NAME", 136),
                        ("GEAR", 144),
                        ("CONTROL", 152),
                    ] {
                        self.text(4, y, label, 1, CYAN);
                    }
                }
                for (i, (x, y)) in [
                    (80, 40),
                    (120, 64),
                    (120, 88),
                    (96, 96),
                    (96, 112),
                    (120, 136),
                    (96, 144),
                    (96, 152),
                ]
                .into_iter()
                .enumerate()
                {
                    self.rect(x - 16, y, 154, 8, 0);
                    self.text(x, y, opts[i], 1, ICE);
                    if p.selection() == i {
                        self.text(x - 16, y, ">", 1, SUN);
                        if let Some(j) = p.editing() {
                            self.rect(x + 8 * j as i32, y + 7, 7, 1, SUN)
                        }
                    }
                }
                self.rect(0, 176, 320, 48, 0);
            }
            Page::About | Page::Home | Page::Track => unreachable!(),
            Page::Info => {
                for (i, l) in [
                    "P1  FLECHES    P2  ZQSD",
                    "NEOGEO   X / W     F / G",
                    "NORMAL   HAUT / BAS",
                    "ALT      X OU F / BAS",
                    "RAPPORTS   C V   /   R T",
                    "P   PAUSE     ECHAP   MENU",
                    "DEUX TOURS PAR MANCHE",
                ]
                .iter()
                .enumerate()
                {
                    self.center(65 + i as i32 * 18, l, 1, ICE)
                }
            }
        }
        self.center(210, "FLECHES    ENTREE    ECHAP", 1, CYAN);
    }
}

#[test]
fn separate_views() {
    let mut setup = Panel::default().setup();
    setup.two = true;
    let r = Race::new(setup);
    for i in 0..2 {
        let mut v = Canvas::new();
        v.0.fill(0xdeadbeef);
        v.view(&r, i);
        for (y, row) in v.0.chunks_exact(320).enumerate() {
            assert!(row
                .iter()
                .all(|&pixel| (pixel == 0xdeadbeef) == (y / 112 != i)));
        }
    }
}

#[test]
fn atlas() {
    let mut canvas = Canvas::new();
    let mut s = Panel::default().setup();
    for level in 0..4 {
        s.level = level;
        for id in s.courses() {
            for duo in [false, true] {
                s.two = duo;
                let mut r = Race::new(s);
                r.course = id;
                r.tick = 255;
                for j in 0..word(bank(id as usize), 0) {
                    r.cars[0].distance = j as i32 * LAP / word(bank(id as usize), 0) as i32;
                    r.cars[0].steering = (j % 9) as i32 - 4;
                    r.cars[0].braking = true;
                    for extended in [false, true] {
                        canvas.2 = extended;
                        canvas.view(&r, 0)
                    }
                }
            }
        }
    }
}
#[test]
fn preview() {
    if let Ok(dir) = std::env::var("FRAMES") {
        let mut v = Canvas::new();
        let mut p = Panel::default();
        let save = |v: &Canvas, name: &str| {
            let mut buf = b"P6\n320 224\n255\n".to_vec();
            for pixel in &v.0 {
                buf.extend_from_slice(&pixel.to_be_bytes()[1..])
            }
            std::fs::write(format!("{dir}/{name}.ppm"), buf).unwrap()
        };
        for name in ["home", "options", "info", "credits"] {
            v.menu(&p);
            save(&v, name);
            p.press(Key::A);
            v.menu(&p);
            save(&v, if name == "home" { "track" } else { name });
            p.press(Key::B);
            p.press(Key::Down);
        }
        for (course, phase) in [
            (1, 687),
            (2, 1065),
            (12, 498),
            (18, 1883),
            (22, 1600),
            (29, 657),
        ]
        .into_iter()
        .chain((0..1856).step_by(32).map(|p| (1, p)))
        {
            let mut r = Race::new(p.setup());
            r.tick = 400;
            r.course = course;
            r.cars[0].x = 0;
            r.cars[0].speed = 130;
            r.cars[0].gear = 4;
            let count = 16 * word(bank(course as usize), 0) as i32;
            r.cars[0].distance = (phase * LAP + count - 1) / count;
            for j in 1..GRID {
                r.cars[j].distance = r.cars[0].distance + (j as i32 * 14 + 1) * LAP / count;
                r.cars[j].x = lane_center((j % 3) as u16) as i32;
            }
            v.race(&r);
            save(&v, &format!("c{course}-{phase}"));
            v.2 = true;
            v.race(&r);
            save(&v, &format!("ext{course}-{phase}"));
            v.2 = false;
            if course == 1 && phase == 800 {
                r.setup.two = true;
                r.cars[1].distance = (480 * LAP + 1855) / 1856;
                r.cars[1].x = 0;
                v.race(&r);
                save(&v, "duo_hills");
            }
        }
        for duo in [false, true] {
            let mut s = p.setup();
            s.two = duo;
            let mut r = Race::new(s);
            for j in 0..=550 {
                r.advance(
                    [Input {
                        gas: true,
                        ..Input::default()
                    }; 2],
                );
                if [0, 180, 270, 400, 550].contains(&j) {
                    v.race(&r);
                    save(&v, &format!("race{duo}{j}"))
                }
            }
        }
    }
}
#[test]
fn ridge_masks_graphics() {
    let map = Road::new(1, (687 * LAP + 1855) / 1856, 0, 96);
    let mut canvas = Canvas::new();
    let mut checks = [false; 2];
    let bank = bank(110);
    for z in 0..128 {
        let Some((_, foot, clip)) = map.object(z * 256) else {
            break;
        };
        let cut = foot - clip;
        if !(8..=24).contains(&cut) && cut < 39 {
            continue;
        }
        canvas.0.fill(0xdeadbeef);
        canvas.1 = clip + 8;
        canvas.sprite(bank, 4, 140, foot + 8, 8, &[0xfff; 16]);
        let boundary = (clip as usize + 8) * 320;
        assert!(canvas.0[boundary..].iter().all(|&x| x == 0xdeadbeef));
        let visible = canvas.0[..boundary].iter().any(|&x| x != 0xdeadbeef);
        assert_eq!(visible, cut < 39);
        checks[visible as usize] = true;
    }
    assert_eq!(checks, [true, true]);
}

#[test]
fn verge_markings_continue_to_view_edge() {
    for duo in [false, true] {
        let mut setup = Panel::default().setup();
        setup.two = duo;
        let mut r = Race::new(setup);
        r.course = 1;
        r.tick = 400;
        for car in &mut r.cars {
            // F2 starts at depth sample 640, expressed here in race distance.
            car.distance = (640 * LAP + 1855) / 1856;
            car.x = 0
        }
        let mut canvas = Canvas::new();
        canvas.race(&r);
        for player in 0..r.players() {
            let end = if duo { 112 * (player + 1) } else { 224 };
            let row = |i: usize| &canvas.0[320 * i..320 * i + 110];
            assert_ne!(row(end - 9), row(end - 1));
        }
    }
}

#[test]
fn same_passages() {
    let dir = std::env::var("FRAMES");
    let path = "mesures/circuit02.bin";
    let raw = std::fs::read(path).unwrap();
    let mut setup = Panel::default().setup();
    setup.two = false;
    // Nine telemetry words, a separately latched tachometer speed, and
    // nineteen (relative Q16 depth, signed lateral position) pairs.
    let samples = include_bytes!("../mesures/trafic.bin");
    let mut r = Race::new(setup);
    r.course = 1;
    r.tick = 1000;
    let mut canvas = Canvas::new();
    let mut buf = Vec::new();
    let mut mask = Vec::new();
    let mut background = Canvas::new();
    for frame in 1..315 {
        let d = &raw[(frame * 20 - 4) * 1664..];
        let seg = word(d, 0) % 116;
        let phase = (word(d, 2) >> 4) as i32;
        let lateral = word(d, 4) as i16 as i32 * 8;
        r.cars[0].distance =
            ((seg * 4096 + phase as usize) as i64 * LAP as i64 / (116 * 4096)) as i32;

        let sample = &samples[(frame - 1) * 134..frame * 134];
        r.cars[0].gear = word(sample, 8) as i32 + 1;
        r.cars[0].distance += ((word(d, 0) / 116).saturating_sub(1)) as i32 * LAP;
        canvas.draw_at(&r, 0, seg, phase, lateral, Some(sample));
        // Auxiliary pass solely to locate pixels changed by visible opponents.
        for car in &mut r.cars[1..] {
            car.time = 1;
        }
        background.draw_at(&r, 0, seg, phase, lateral, Some(sample));
        for car in &mut r.cars[1..] {
            car.time = 0;
        }
        for at in 320 * 8..320 * 104 {
            let px = &canvas.0[at];
            mask.push(u8::from(*px != background.0[at]));
            buf.extend_from_slice(&px.to_be_bytes()[1..]);
        }
    }
    assert!(mask.iter().any(|&v| v == 1));
    assert_eq!(buf.len(), 314 * 320 * 96 * 3);
    if let Ok(dir) = dir {
        std::fs::write(format!("{dir}/traffic.mask"), mask).unwrap();
        std::fs::write(format!("{dir}/native.rgb"), buf).unwrap();
    }
}

#[test]
fn instrument_limits() {
    for gear in 1..=5 {
        let g = Instruments::new(8192, 8192, gear, 65535, 20, 64);
        assert_eq!((g.mph, g.fuel, g.rank), (200, 36, 20));
        assert!(g.revs <= 36);
    }
    assert_eq!(Instruments::new(0, 0, 1, 0, 1, 0).revs, 0);
}
#[test]
fn live_traffic_and_scenery() {
    let mut race = Race::new(Panel::default().setup());
    race.course = 1;
    let mut v = Canvas::new();
    for _ in 0..180 {
        race.advance(
            [Input {
                gas: true,
                ..Input::default()
            }; 2],
        );
    }
    v.race(&race);
    let traffic = v.0.clone();
    for c in &mut race.cars[1..] {
        c.time = 1;
    }
    v.race(&race);
    let different = |a: &[u32], b: &[u32]| {
        a.chunks_exact(320)
            .zip(b.chunks_exact(320))
            .skip(10)
            .any(|(x, y)| x[..270] != y[..270])
    };
    assert!(different(&traffic, &v.0));
    race.cars[0].distance = 480 * LAP / 1856;
    v.race(&race);
    let classic = v.0.clone();
    v.2 = true;
    v.race(&race);
    assert!(different(&classic, &v.0));
}
