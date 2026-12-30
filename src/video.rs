#[path = "camera.rs"]
mod camera;
#[path = "passing.rs"]
mod passing;
#[path = "rear.rs"]
mod rear;
pub use camera::ViewMode;
#[path = "art.rs"]
mod art;
#[path = "colors.rs"]
mod colors;
#[path = "ridges.rs"]
mod ridges;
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
pub struct Canvas {
    pub pixels: Vec<u32>,
    #[cfg(test)]
    observations: Vec<passing::Observation>,
    clip: i32,
    pub extended: bool,
    pub tribute: bool,
    pub views: [ViewMode; 2],
}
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
        Self {
            pixels: vec![0; 320 * 224],
            clip: 224,
            extended: false,
            tribute: false,
            views: [ViewMode::Classic; 2],
            #[cfg(test)]
            observations: Vec::new(),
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
            let dst = &mut self.pixels[(95 + i / 112) * 320 + 138 + i % 112];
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
                self.pixels[y * 320 + x] = u32::from_be_bytes([0, raw[p], raw[p + 1], raw[p + 2]])
            }
        }
    }
    fn sprite(&mut self, b: &[u8], idx: usize, cx: i32, bottom: i32, top: i32, pal: &[usize; 16]) {
        self.paint_sprite(b, idx, cx, bottom, top, pal, None)
    }
    fn shadow(&mut self, cx: i32, bottom: i32, w: i32, top: i32) {
        let half = (w / 2).max(1);
        let height = (w / 16).clamp(1, 5);
        for j in 0..height {
            let y = bottom - 1 - j;
            if y >= self.clip || y < top {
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
        if w < 4 || cx + w / 2 < 0 || cx - w / 2 >= 320 || bottom - h >= self.clip {
            return;
        }
        self.shadow(cx + w / 5, bottom, w, top);
        for y in (bottom - h).max(top)..bottom.min(self.clip) {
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
    fn paint_sprite(
        &mut self,
        b: &[u8],
        idx: usize,
        cx: i32,
        bottom: i32,
        top: i32,
        pal: &[usize; 16],
        paint: Option<usize>,
    ) {
        let start = long(b, idx * 4);
        let a = &b[start..];
        let w = word(a, 0);
        let h = word(a, 2);
        if self.tribute && paint.is_some() && w >= 12 {
            self.shadow(cx + 1, bottom + 1, w as i32 + 8, top);
        }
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
            if y < top || y >= self.clip {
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
                self.pixels[y as usize * 320 + col as usize] =
                    rgb(if let Some(paint) = paint.filter(|_| self.tribute) {
                        art::car(k, x, j, w, h, idx, paint)
                    } else {
                        pal[k]
                    });
            }
        }
    }
    fn cast_light(&mut self, x: i32, y: i32, light: i32) {
        if !(0..320).contains(&x) || !(0..224).contains(&y) {
            return;
        }
        let pixel = &mut self.pixels[(320 * y + x) as usize];
        let channel = |shift: u32, value: u32| {
            (((*pixel >> shift) & 255) + value * light as u32 / 16).min(255) << shift
        };
        *pixel = channel(16, 123) | channel(8, 117) | channel(0, 89);
    }
    fn rival_light(&mut self, x: i32, foot: i32, size: i32, horizon: i32, yaw: i32) {
        if size < 10 || foot > self.clip {
            return;
        }
        let reach = (foot - horizon).max(0);
        let y = foot - reach * 2 / 5;
        let x = x + yaw.clamp(-24, 24) * size / 24;
        let h = (reach / 15).max(1);
        for j in -h..=h {
            for i in -size..=size {
                let u = (i.abs() - size / 3) * 10 / size;
                let v = j * 3 / h;
                let value = 9 - u * u - v * v;
                if value > 0 {
                    self.cast_light(x + i, y + j, value);
                }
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
                self.pixels[(y as usize + t) * 320 + 278 + x] = rgb(pal[k])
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
        #[cfg(test)]
        self.observations.clear();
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
        let mode = self.views[i];
        let pan = mode.pan(c);
        let mut map = Road::project(r.course, seg, phase, lateral, h - 16, self.extended);
        map.camera(mode.rise());
        let hor = 8 + map.horizon;
        let sky_pitch = sample.map_or(map.pitch, |d| {
            Road::incline(r.course, word(d, 12), word(d, 14) as i32)
        });
        let mountain_top = (pitch_origin(map.pitch as i16) as i32 >> 1) + mode.rise() * 3 / 5;
        let mut lines = [Line::default(); 216];
        map.scan_arcade(&mut lines);
        self.rect(0, y, 320, h, 0);
        let base = h - 9;

        let landscape = art::Landscape::new(word(a, 2), r.course);
        let ridges = self
            .tribute
            .then(|| ridges::Ridge::get(r.course, landscape.theme));
        let turn = |k: usize| a[164 + 12 * k] as i8 as i32;
        let heading = -32 * (0..seg).map(turn).sum::<i32>() - ((turn(seg) * 2 * phase) >> 8);
        let scroll = 1 - pan + ((heading * 960) >> 12);
        let high = [0x222, 0x666, 0xccc, 0x040, colors(0), colors(1), colors(2)];
        for j in 0..hor {
            let native = (j - 8) * 96 / map.height;
            let sky = rgb(colors(
                11 + (6 + (native + 1 + sky_pitch.clamp(-240, 80).div_euclid(2)).div_euclid(4))
                    .clamp(0, 15) as usize,
            ));
            let row = ((y + j) * 320) as usize;
            self.pixels[row..row + 320].fill(sky);
            let my = j - 8 - ((mountain_top + 32) * map.height / 96 - 32);
            if my >= 32 {
                self.pixels[row..row + 320].fill(rgb(if self.tribute {
                    landscape.verge(3, colors(3))
                } else {
                    colors(3)
                }));
                continue;
            }
            if let Some(ridge) = ridges {
                let v = (my - 31).max(j - hor - 12);
                for x in 0..320 {
                    let u = (x as i32 + scroll).rem_euclid(960) as usize;
                    let k = if my < 0 {
                        0
                    } else {
                        ridge.ink[my as usize * 960 + u]
                    };
                    self.pixels[row + x] = if k == 0 {
                        landscape.sky((x as i32 + scroll.div_euclid(3)).rem_euclid(320), v)
                    } else {
                        ridge.colors[my as usize / 16][k as usize]
                    };
                }
                continue;
            }
            // Only the explicit Amiga reference display reads these planes.
            let mountains = bank(96 + landscape.theme);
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
                    self.pixels[row + x] = rgb(high[ix]);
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
            let ground = if self.tribute {
                landscape.verge(band, colors(band))
            } else {
                colors(band)
            };
            for px in 0..320 {
                let k = px - x - pan + w;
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
                self.pixels[row + px as usize] = rgb(
                    if self.tribute && color == 0 && (k < 0 || k >= limit) && w >= 32 {
                        landscape.fleck(ground, px - x, seg as i32 * 4096 + phase + depth, w)
                    } else if color == 0 {
                        ground
                    } else {
                        colors(band + color)
                    },
                )
            }
        }

        let position = seg as i32 * 4 + (phase >> 10);
        let limit = if self.extended { 48 } else { 32 };
        let density = video68::horizon::Horizon {
            smallest: 14,
            crowded: 20,
            retain: 4,
        };
        let flags = |idx: usize| scene_offset((idx / 4) as u16) as usize + 2 + idx % 4 * 2;
        let extended = self.extended;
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
        let load = if self.extended {
            (1..limit).filter(|&j| event(j).0 != 0).count() as u16
        } else {
            0
        };

        let cars = bank(110);
        // Project the local car at zero depth and zero lateral separation
        // using the same wheelbase and camera as the other drivers.
        let local = if matches!(mode, ViewMode::Chase | ViewMode::High) {
            passing::Traffic::project(&map, &lines, 0, 0, 0, mode)
        } else {
            None
        };
        if self.tribute && r.course == 24 {
            let classic = mode == ViewMode::Classic;
            let center = if classic {
                140 - i32::from(lines[map.height as usize - 1].pit)
            } else {
                local.as_ref().map_or(160, |proj| proj.x)
            };
            let yaw = local.as_ref().map_or(2 * c.steering, |p| p.yaw(c, true));
            for j in hor..base {
                let d = (j - hor) * 128 / (base - hor).max(1);
                let shift = if classic {
                    art::light_axis(c.steering.clamp(-4, 4), true, d)
                } else {
                    yaw * (150 - d) / 41
                };
                for delta in -61..=61 {
                    let light = art::beam(delta, d);
                    if light > 0 {
                        self.cast_light(center + shift + delta, y + j, light);
                    }
                }
            }
        }
        let mut objects = Vec::with_capacity(68);
        for step in 1..limit {
            let (kind, side, extra) = event(step);
            let seed = (position + step).rem_euclid(stride);
            if self.tribute && kind == 0 && seed % 4 != 3 && step <= 16 {
                let side = if seed % 2 == 0 { -1 } else { 1 };
                objects.push((
                    (horizon_column(step as u16) as i32 - (phase & 1023)) * 256 - 1,
                    200,
                    side * (21 + seed * 7 % 10),
                    true,
                    step,
                ));
            }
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
                let d = if mode == ViewMode::Classic {
                    (q.distance - c.distance).rem_euclid(LAP)
                } else {
                    passing::gap(q.distance, c.distance)
                };
                if d < 0 {
                    if d >= -1600 {
                        objects.push((
                            (d as i64 * stride as i64 * 262144 / LAP as i64) as i32,
                            j,
                            q.x * 2048 / 192,
                            false,
                            0,
                        ));
                    }
                    continue;
                }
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
            if precise < 0 && (kind >= GRID || sample.is_some()) {
                continue;
            }
            let behind = (-precise).max(0);
            let precise = precise.max(0);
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
            let anchor = |pos: i32| 140 + pan + (((pos - lateral - offset) * fixed_width) >> 15);
            let x = anchor(0);
            let bottom = y + 8 + foot.min(map.height - 1);
            self.clip = y + 8 + clip;
            if kind == 200 {
                let seed = (position + step).rem_euclid(stride);
                self.prop(
                    landscape.theme,
                    seed,
                    anchor(side * 128),
                    bottom,
                    (fixed_width * (7 + seed % 5) / 320).min(110),
                    y,
                );
                continue;
            }
            if kind < GRID {
                let st = word(road, car_stage_offset(z.min(127) as u16) as usize) as i16;
                if st < 0 && !extended {
                    continue;
                }
                let sx = anchor(side);
                if mode != ViewMode::Classic {
                    let q = r.cars[kind];
                    let high = mode == ViewMode::High;
                    let level = if st < 0 { 16 } else { st as usize };
                    let Some(proj) = passing::Traffic::project(
                        &map,
                        &lines,
                        side - lateral,
                        smooth,
                        behind,
                        mode,
                    ) else {
                        continue;
                    };
                    let yaw = proj.yaw(q, kind < r.players());
                    let pose = rear::Pose::traffic(yaw, level + high as usize, proj.height);
                    if behind > 0 || clip >= foot {
                        self.clip = y + h;
                    }
                    // A car in the player’s wake remains obscured below our bumper.
                    // Preserve any visible flank instead of popping out at zero gap.
                    if behind > 0
                        && (side - lateral).abs() < 340
                        && matches!(mode, ViewMode::Chase | ViewMode::High)
                    {
                        self.clip = y + 8 + local.as_ref().map_or(h - 17, |p| p.bottom);
                    }
                    #[cfg(test)]
                    self.observations.push(proj.observe(
                        kind,
                        yaw,
                        q.steering.abs() >= 2,
                        self.clip - y,
                    ));
                    if self.tribute && r.course == 24 {
                        self.rival_light(
                            pan + proj.x,
                            y + 8 + proj.bottom,
                            proj.height,
                            y + hor,
                            yaw,
                        );
                    }
                    self.traffic(
                        &pose,
                        kind,
                        q.braking,
                        pan + proj.x,
                        y + 8 + proj.bottom,
                        y + 8,
                        proj.height,
                    );
                    continue;
                }
                let other = kind < r.players();
                let steer = if other { r.cars[kind].steering * 8 } else { 0 };
                let angle =
                    ((((284 - sx) >> 2) + ((-map.direction(depth)) >> 2) + steer) >> 3).clamp(0, 8);
                let idx = car_image(if st < 0 { 16 } else { st as usize }, angle as usize);
                if self.tribute {
                    let pose = rear::Pose::arcade(angle as usize, r.players() == 2);
                    let height = word(cars, long(cars, idx * 4) + 2) as i32;
                    if r.course == 24 {
                        self.rival_light(
                            sx,
                            bottom,
                            height,
                            y + hor,
                            art::light_axis(angle - 4, true, 109),
                        );
                    }
                    self.traffic(&pose, kind, r.cars[kind].braking, sx, bottom, y + 8, height);
                    continue;
                }
                self.paint_sprite(
                    cars,
                    idx + if other { 0 } else { 63 },
                    sx,
                    bottom,
                    y,
                    &pal,
                    Some(if other { 0 } else { 1 + (kind - 1) % 4 }),
                );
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
            let frame = stage.min(long(b, 0) / 4 - 1);
            let mut material = pal;
            if self.tribute {
                material = landscape.roadside(pal);
                let width = word(b, long(b, frame * 4)) as i32;
                if width > 8 {
                    self.shadow(col + width / 6, bottom, width, y)
                }
            }
            self.sprite(b, frame, col, bottom, y, &material)
        }
        self.clip = 224;
        match mode {
            ViewMode::Chase | ViewMode::High => {
                self.clip = y + h;
                self.chase(
                    c,
                    i,
                    y,
                    h,
                    mode == ViewMode::High,
                    local.as_ref().expect("camera origin is always visible"),
                );
                self.clip = 224;
            }
            ViewMode::Hood | ViewMode::Cabin => self.onboard(c, y, h, mode == ViewMode::Cabin),
            ViewMode::Classic => {
                let pose = ((36 + sample.map_or(c.steering * 8, |d| word(d, 2) as i16 as i32)) >> 3)
                    .clamp(0, 8) as usize;
                let bottom = y + base;
                // The pit flag shares the low bit of the projected lateral offset.
                let player_x = 140 - i32::from(lines[map.height as usize - 1].pit);
                if self.tribute {
                    self.clip = y + h;
                    self.rear(
                        &rear::Pose::arcade(pose, r.players() == 2),
                        i,
                        c.braking,
                        player_x,
                        bottom,
                        y,
                    );
                    self.clip = 224;
                } else {
                    // Preserve the Amiga comparison mode and its overlays.
                    let left = player_x - word(cars, long(cars, pose * 4)) as i32 / 2;
                    self.paint_sprite(cars, pose, player_x, bottom, y, &pal, Some(0));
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
                }
            }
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
        self.pixels.fill(INK);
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
                    "F3 HORIZON   F4 GRAPHISMES",
                    "F5 / F6   VUES J1 / J2",
                ]
                .iter()
                .enumerate()
                {
                    self.center(54 + i as i32 * 18, l, 1, ICE)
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
        v.pixels.fill(0xdeadbeef);
        v.view(&r, i);
        for (y, row) in v.pixels.chunks_exact(320).enumerate() {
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
                        canvas.extended = extended;
                        canvas.tribute = false;
                        canvas.view(&r, 0);
                        canvas.tribute = true;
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
            for pixel in &v.pixels {
                buf.extend_from_slice(&pixel.to_be_bytes()[1..])
            }
            std::fs::write(format!("{dir}/{name}.ppm"), buf).unwrap()
        };
        let pair = |a: &[u32], b: &[u32], name: &str| {
            let mut buf = b"P6\n648 224\n255\n".to_vec();
            for (l, r) in a.chunks_exact(320).zip(b.chunks_exact(320)) {
                for pixel in l.iter().chain(&[0x10121b; 8]).chain(r) {
                    buf.extend_from_slice(&pixel.to_be_bytes()[1..])
                }
            }
            std::fs::write(format!("{dir}/pair-{name}.ppm"), buf).unwrap();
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
            (3, 360),
            (24, 480),
            (15, 420),
            (7, 900),
            (8, 448),
            (0, 640),
            (4, 740),
            (5, 496),
            (2, 480),
            (1, 430),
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
            if matches!(course, 3 | 24 | 15 | 7 | 8 | 0 | 4 | 5) || phase == 430 {
                r.cars[0].steering = if course % 2 == 0 { 3 } else { -3 };
                r.cars[2].distance = r.cars[0].distance + 2 * LAP / count;
                r.cars[2].x = if course % 2 == 0 { -84 } else { 84 };
            }
            v.race(&r);
            save(&v, &format!("c{course}-{phase}"));
            let before = v.pixels.clone();
            v.tribute = true;
            v.race(&r);
            save(&v, &format!("new{course}-{phase}"));
            pair(&before, &v.pixels, &format!("{course}-{phase}"));
            v.tribute = false;
            v.extended = true;
            v.race(&r);
            save(&v, &format!("ext{course}-{phase}"));
            v.tribute = true;
            v.race(&r);
            save(&v, &format!("plus{course}-{phase}"));
            v.tribute = false;
            v.extended = false;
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
                    save(&v, &format!("race{duo}{j}"));
                    let before = v.pixels.clone();
                    v.tribute = true;
                    v.race(&r);
                    save(&v, &format!("art{duo}{j}"));
                    pair(&before, &v.pixels, &format!("race{duo}{j}"));
                    v.tribute = false;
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
        canvas.pixels.fill(0xdeadbeef);
        canvas.clip = clip + 8;
        canvas.sprite(bank, 4, 140, foot + 8, 8, &[0xfff; 16]);
        let boundary = (clip as usize + 8) * 320;
        assert!(canvas.pixels[boundary..].iter().all(|&x| x == 0xdeadbeef));
        let visible = canvas.pixels[..boundary].iter().any(|&x| x != 0xdeadbeef);
        assert_eq!(visible, cut < 39);
        canvas.tribute = true;
        canvas.pixels.fill(0xdeadbeef);
        canvas.paint_sprite(bank, 4, 140, foot + 8, 8, &[0xfff; 16], Some(0));
        canvas.prop(2, 1, 80, foot + 8, 40, 8);
        assert!(canvas.pixels[boundary..].iter().all(|&x| x == 0xdeadbeef));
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
            let row = |i: usize| &canvas.pixels[320 * i..320 * i + 110];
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
            let px = &canvas.pixels[at];
            mask.push(u8::from(*px != background.pixels[at]));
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
    let traffic = v.pixels.clone();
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
    assert!(different(&traffic, &v.pixels));
    race.cars[0].distance = 480 * LAP / 1856;
    v.race(&race);
    let classic = v.pixels.clone();
    v.extended = true;
    v.race(&race);
    assert!(different(&classic, &v.pixels));
}

#[test]
fn driving_views() {
    let mut v = Canvas::new();
    v.tribute = true;
    let save = |v: &Canvas, name: &str| {
        if let Ok(dir) = std::env::var("FRAMES") {
            let mut buf = b"P6\n320 224\n255\n".to_vec();
            for px in &v.pixels {
                buf.extend_from_slice(&px.to_be_bytes()[1..])
            }
            std::fs::write(format!("{dir}/{name}.ppm"), buf).unwrap();
        }
    };
    let mut r = Race::new(Panel::default().setup());
    r.tick = 360;
    r.course = 3;
    let count = word(bank(3), 0) as i32 * 16;
    for (j, c) in r.cars.iter_mut().enumerate() {
        c.distance = 360 * LAP / count + j as i32 * 13 * LAP / count;
        c.x = if j == 0 {
            0
        } else {
            lane_center((j % 3) as u16) as i32
        };
        c.speed = 154;
        c.gear = 4;
    }
    for mode in ViewMode::ALL {
        v.views[0] = mode;
        v.race(&r);
        save(&v, &format!("view{}", mode as usize));
    }
    v.views[0] = ViewMode::Chase;
    // Identical depth and lateral offsets across builds and cameras.
    let original = r.cars;
    let origin = r.cars[0].distance;
    for (j, c) in r.cars.iter_mut().enumerate().skip(1) {
        let (step, side) = match j {
            1 => (9, -72),
            2 => (13, 69),
            3 => (22, 0),
            4 => (33, -66),
            5 => (42, 63),
            _ => (55 + j as i32 * 7, (j as i32 % 3 - 1) * 62),
        };
        c.distance = origin + (step * LAP) / (count * 4);
        c.x = side;
    }
    for m in ViewMode::ALL {
        v.views[0] = m;
        v.race(&r);
        save(&v, &format!("pack{}", m as usize));
    }
    r.setup.two = true;
    v.views = [ViewMode::Chase; 2];
    v.race(&r);
    save(&v, "twins");
    r.setup.two = false;
    r.cars = original;

    v.views[0] = ViewMode::Chase;
    // Show the actual 20 livery slots, in order, at the same native size.
    v.pixels.fill(0x303040);
    v.clip = 224;
    let f = rear::Pose::traffic(0, 0, 39);
    for driver in 0..GRID {
        let x = 40 + 80 * (driver as i32 % 4);
        let y = 42 + 44 * (driver as i32 / 4);
        v.rear(&f, driver, false, x, y, 0);
    }
    save(&v, "colors");
    for pose in -4..=4 {
        r.cars[0].steering = pose;
        v.race(&r);
        save(&v, &format!("pose{}", pose + 4));
    }
    r.setup.two = true;
    for m in ViewMode::ALL {
        v.views = [m, m.next()];
        v.race(&r);
        save(&v, &format!("split{}", m as usize));
        v.pixels.fill(0xdeadbeef);
        v.view(&r, 1);
        assert!(v.pixels[..112 * 320].iter().all(|&x| x == 0xdeadbeef));
    }
}
#[test]
fn camera_matrix() {
    let mut v = Canvas::new();
    let mut setup = Panel::default().setup();
    for level in 0..4 {
        setup.level = level;
        for id in setup.courses() {
            for duo in [false, true] {
                setup.two = duo;
                let mut r = Race::new(setup);
                r.course = id;
                r.tick = 350;
                for (j, m) in ViewMode::ALL.into_iter().enumerate() {
                    v.tribute = j % 2 == 0;
                    v.extended = j % 2 == 1;
                    v.views = [m, m.next()];
                    for (i, c) in r.cars[..2].iter_mut().enumerate() {
                        c.speed = 138;
                        c.steering = if i == 0 { 4 } else { -4 };
                        c.distance = (id as i32 * 1603 + j as i32 * 3581) % LAP;
                    }
                    v.pixels.fill(0xdeadbeef);
                    v.race(&r);
                    assert!(!v.pixels.contains(&0xdeadbeef));
                }
            }
        }
    }
}

#[cfg(test)]
#[path = "demo.rs"]
mod demo;

#[test]
fn same_camera_and_shadow_for_every_driver() {
    for h in [112, 224] {
        let y = 224 - h;
        for mode in [ViewMode::Chase, ViewMode::High] {
            let high = mode == ViewMode::High;
            let mut road = Road::new(0, 0, 0, h - 16);
            road.camera(mode.rise());
            let mut rows = [Line::default(); 216];
            road.scan_arcade(&mut rows);
            let p = passing::Traffic::project(&road, &rows, 0, 0, 0, mode).unwrap();
            let rival = passing::Traffic::project(&road, &rows, -768, 0, 0, mode).unwrap();
            assert_eq!(p.height, if high { 31 } else { 39 });
            assert_eq!(p.height, rival.height);
            assert!((p.bottom - rival.bottom).abs() <= 2);
            let mut player = Canvas::new();
            let mut expected = Canvas::new();
            for driver in 0..=1 {
                for steer in -4..=4 {
                    let mut c = Car::default();
                    c.steering = steer;
                    c.braking = steer % 2 == 0;
                    player.pixels.fill(0x567890);
                    expected.pixels.fill(0x567890);
                    player.chase(c, driver, y, h, high, &p);
                    // Independent reference from the 12 degree bank.
                    let pose = rear::Pose::new(steer * 2, true, high as usize);
                    expected.traffic(
                        &pose,
                        driver,
                        c.braking,
                        p.x,
                        y + 8 + p.bottom,
                        y + 8,
                        p.height,
                    );
                    assert!(
                        player.pixels == expected.pixels,
                        "{mode:?} driver={driver} steering={steer} h={h}"
                    );
                }
            }
        }
    }
}
#[cfg(test)]
#[path = "../neo/assets.rs"]
mod cart_assets;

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
