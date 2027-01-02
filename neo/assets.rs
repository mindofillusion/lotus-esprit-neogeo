//! Offline tile compiler. The console only reads tiles and numeric tables.
use super::*;
use std::io::Write;
struct Cart {
    c: Vec<u8>,
    pal: Vec<u8>,
    defs: String,
}
impl Cart {
    fn mark(&mut self, label: &str) {
        self.defs += &format!("const {label}:u32={};\n", self.c.len() / 128);
    }
    fn palette(&mut self, slot: usize, p: &[u32]) {
        for (i, &v) in p.iter().enumerate() {
            let (a, b, c) = (v >> 19, (v >> 11) & 31, (v >> 3) & 31);
            let col = ((a >> 1) * 256
                + (b >> 1) * 16
                + (c >> 1)
                + (a & 1) * 16384
                + (b & 1) * 8192
                + (c & 1) * 4096) as u16;
            self.pal[slot * 32 + i * 2..][..2].copy_from_slice(&col.to_be_bytes());
        }
    }
    fn tiles(&mut self, w: usize, h: usize, p: &[u8]) {
        assert_eq!(p.len(), w * h);
        for x in (0..w).step_by(16) {
            for y in (0..h).step_by(16) {
                for half in [8, 0] {
                    for j in 0..16 {
                        let mut b = [0u8; 4];
                        for k in 0..8 {
                            let v = p[(y + j) * w + x + half + k];
                            for (m, bit) in [0, 2, 1, 3].iter().enumerate() {
                                b[m] |= ((v >> bit) & 1) << k;
                            }
                        }
                        self.c.extend_from_slice(&b)
                    }
                }
            }
        }
    }
    fn image(&mut self, w: usize, h: usize, colors: &[u32], pix: &[u32]) {
        let mut seen = std::collections::HashMap::new();
        let data: Vec<_> = pix
            .iter()
            .map(|&v| {
                *seen.entry(v).or_insert_with(|| {
                    if v == 0x1000000 {
                        return 0;
                    }
                    (1..colors.len())
                        .min_by_key(|&j| {
                            [0, 8, 16]
                                .iter()
                                .map(|b| {
                                    (((v >> b) & 255) as i32 - ((colors[j] >> b) & 255) as i32)
                                        .pow(2)
                                })
                                .sum::<i32>()
                        })
                        .unwrap() as u8
                })
            })
            .collect();
        self.tiles(w, h, &data);
    }
}
fn rect(v: &Canvas, x: usize, y: usize, w: usize, h: usize) -> Vec<u32> {
    (y..y + h)
        .flat_map(|j| v.pixels[j * 320 + x..j * 320 + x + w].iter().copied())
        .collect()
}
// A flattened footprint in the transparent area of the same sprite.
// Keep tyre contacts at their original coordinates. Ink 1 is the darkest
// paint in all 40 palettes, including the brake-light variants.
fn contact_shadow(pixels: &mut [u8], x: i32, width: i32, h: i32) {
    let cx = x + width / 2;
    let rx = (width / 2).max(1);
    let ry = (h / 6).max(1);
    let cy = 43 + (h / 12).max(1) - ry;
    for y in cy - ry..=cy + ry {
        for u in x..x + width {
            let dx = u - cx;
            let dy = y - cy;
            let r = dx * dx * ry * ry + dy * dy * rx * rx;
            let limit = rx * rx * ry * ry;
            if r <= limit && (r * 5 <= limit * 4 || (u + y) & 1 == 0) {
                let ink = &mut pixels[(y * 112 + u) as usize];
                if *ink == 0 {
                    *ink = 1;
                }
            }
        }
    }
}

pub fn export_neo(out: &std::path::Path) {
    std::fs::create_dir_all(out).unwrap();
    let mut a = Cart {
        c: vec![0; 128],
        pal: vec![0; 8192],
        defs: String::new(),
    };
    let mut v = Canvas::new();
    for (i, c) in [0xfff5dc, 0xffc040, 0x52faff, 0xff5353].iter().enumerate() {
        a.palette(i, &[0, *c, 0x060915]);
    }
    let logo = [
        0, 0x030303, 0x303030, 0x686868, 0xaaa79a, 0xdedbc8, 0xfffff4, 0x13301d, 0x1f5227,
        0x397633, 0x7d8a44, 0x875207, 0xc45c09, 0xed8a06, 0xffae09, 0xffda28,
    ];
    a.palette(4, &logo);
    a.mark("TITLE");
    v.picture(include_bytes!("../data/title.rgb"));
    v.tribute();
    a.image(320, 128, &logo, &v.pixels[..320 * 128]);
    a.mark("CREDITS");
    v.picture(include_bytes!("../data/ui1.rgb"));
    a.image(320, 224, &logo, &v.pixels);
    a.palette(5, &panel::PAINT);
    a.palette(6, &panel::LEATHER);
    a.palette(7, &panel::NIGHT);
    for duo in [false, true] {
        let h = if duo { 32 } else { 144 };
        let w = if duo { 32 } else { 80 };
        let side = 160 - w;
        let suffix = if duo { "_DUO" } else { "" };
        a.mark(&format!("NOSE{suffix}"));
        a.tiles(320, h + 16, &panel::bonnet(duo, false));
        a.mark(&format!("OPEN{suffix}"));
        a.tiles(320, h + 16, &panel::bonnet(duo, true));
        // Only solo has a wheel. In split screen each dial needs one set of steps. Share
        // identical 16x16 tiles in solo instead of duplicating whole panels.
        let mut unique = std::collections::HashMap::<[u8; 128], u16>::new();
        let mut mapping = Vec::new();
        let mut strip = |label: &str, x: usize, width: usize, count: i32| {
            if duo {
                a.mark(&format!("{label}_DUO"));
            }
            let last = if duo { 1 } else { 9 };
            for pose in 0..last {
                for step in 0..count {
                    let frame = panel::cockpit(duo, (step * 4).min(300), step.min(54), pose - 4);
                    let pixels: Vec<_> = frame
                        .chunks_exact(320)
                        .flat_map(|row| row[x..x + width].iter().copied())
                        .collect();
                    let start = a.c.len();
                    a.tiles(width, h, &pixels);
                    if !duo {
                        let tiles = a.c.split_off(start);
                        for bytes in tiles.chunks_exact(128) {
                            let id = unique.entry(bytes.try_into().unwrap()).or_insert_with(|| {
                                let id = u16::try_from(a.c.len() / 128).unwrap();
                                a.c.extend_from_slice(bytes);
                                id
                            });
                            mapping.extend_from_slice(&id.to_be_bytes());
                        }
                    }
                }
            }
        };
        let margin = if duo { 96 } else { 0 };
        if duo {
            // Both players and both sides share this single 16 x 32 column.
            strip("FLANK", 0, 16, 1);
        }
        strip("LEFT_TRIM", margin, side - margin, 1);
        strip("TACH", side, w, 55);
        strip("SPEEDO", 160, w, 76);
        strip("RIGHT_TRIM", 160 + w, side - margin, 1);
        if !duo {
            assert_eq!(mapping.len(), 9 * 133 * 45 * 2);
            std::fs::write(out.join("cockpit.bin"), mapping).unwrap();
        }
    }
    for j in 0..40 {
        a.palette(j + 8, &rear::palette(j % 20, j >= 20));
    }
    a.mark("CARS");
    let mut anchors = Vec::new();

    for low in [false, true] {
        for h in 6..=39 {
            for k in -10..=10 {
                // Use the original 3-degree model renders for the lower camera.
                let p = if low {
                    let mut stage = 0;
                    while stage < 11 && rear::Pose::new(k * 2, false, stage + 1).h >= h {
                        stage += 1;
                    }
                    rear::Pose::new(k * 2, false, stage)
                } else {
                    rear::Pose::traffic(k * 2, 0, h)
                };
                let width = (p.w * h + p.h / 2) / p.h;
                let mut tile = vec![0u8; 112 * 48];
                assert!(width <= 112);
                // Align the left edge of the opaque bounding box with a strip.
                // Keep the original sub-tile anchor in the sprite descriptor.
                let origin = (112 - width) / 2;
                let x = origin & !15;
                anchors.push((56 - (origin - x)) as u8);

                for i in 0..width {
                    for j in 0..h {
                        let c = p.pixels[(((2 * i + 1) * p.w) / (2 * width)
                            + ((2 * j + 1) * p.h) / (2 * h) * p.w)
                            as usize];
                        if c != 0 {
                            tile[((43 - h + j) * 112 + x + i) as usize] = c;
                        }
                    }
                }
                contact_shadow(&mut tile, x, width, h);
                a.tiles(112, 48, &tile);
            }
        }
    }

    std::fs::write(out.join("anchors.bin"), anchors).unwrap();
    a.mark("TREES");
    for (kind, (theme, seed)) in [(1, 1), (0, 1), (2, 1), (4, 1)].into_iter().enumerate() {
        let mut p = vec![0, 0x1c2010];
        p.extend(art::prop(theme, seed).1);
        a.palette(48 + kind, &p);
        for w in [8, 13, 20, 27, 35, 46, 57, 64] {
            v.pixels.fill(0x1000000);
            v.prop(theme, seed, 80, 112, w, 0);
            a.image(80, 96, &p, &rect(&v, 40, 16, 80, 96));
        }
    }
    // Left / right chevrons and pit boards. The masks use the same
    // column pitch and ground anchors as the four landscape sets.
    a.palette(87, &[0, 0x12141a, 0xd7e2e8, 0xffc32a, 0x6a7280, 0xffffff]);
    const SPANNER: [&[u8; 12]; 12] = [
        b"       ##   ", b"      ##   #", b"      ##  ##", b"      ######",
        b"     ###### ", b"    ###     ", b"   ###      ", b"  ###       ",
        b" ####       ", b"## ##       ", b"####        ", b" ##         ",
    ];
    for sign in 0..3 {
        for w in [8i32, 13, 20, 27, 35, 46, 57, 64] {
            let mut cells = [0; 80 * 96];
            let h = w * 2 / 3;
            let stem = if w >= 20 { w / 3 } else { (w / 4).max(2) };
            for y in 96-stem..96 {
                for x in 40-w/20..=40+w/20 {
                    cells[(y*80+x) as usize] = if x < 40 { 4 } else { 1 };
                }
            }
            for y in 0..h {
                for x in 0..w {
                    let ix = x*24/w;
                    let iy = y*12/h;
                    let ink = if sign == 2 {
                        if x==0 || y==0 || y==h-1 || x==w-1 ||
                            (6..18).contains(&ix) && SPANNER[iy as usize][(ix-6) as usize]==b'#' {
                            1
                        } else { 3 }
                    } else {
                        let shift = 5-(iy-5).abs();
                        let u = if sign == 0 { 23-ix } else { ix };
                        if (3..8).contains(&(u-shift)) || (13..18).contains(&(u-shift)) {
                            if y<h/3 {5} else {2}
                        } else {1}
                    };
                    cells[((96-h-stem+y)*80 + 40-w/2+x) as usize] = ink;
                }
            }
            a.tiles(80,96,&cells);
        }
    }
    // One column per distant prop. Keep the centre and the contact row
    // fixed as the silhouette approaches the normal 20-pixel pose.
    a.mark("DISTANT");
    for (theme, seed) in [(1, 1), (0, 1), (2, 1), (4, 1)] {
        let mut p = vec![0, 0x1c2010];
        p.extend(art::prop(theme, seed).1);
        for w in [4, 6, 9, 13] {
            v.pixels.fill(0x1000000);
            v.prop(theme, seed, 80, 112, w, 0);
            a.image(16, 16, &p, &rect(&v, 72, 96, 16, 16));
        }
    }
    for sign in 0..3 {
        for w in [5usize, 7, 9, 13] {
            let mut cells = [0; 256];
            let h = w * 2 / 3;
            let stem = (w + 1) / 2;
            for y in 16-stem..16 { cells[16*y+8] = 1; }
            for y in 0..h {
                for x in 0..w {
                    let ix = (2*x+1)*12/w;
                    let iy = (2*y+1)*6/h;
                    let ink = if sign == 2 {
                        if (6..18).contains(&ix) && SPANNER[iy][ix-6]==b'#' { 1 } else { 3 }
                    } else {
                        let shift = 5usize.saturating_sub(iy.abs_diff(5));
                        let u = if sign == 0 { 23-ix } else { ix };
                        if (3+shift..8+shift).contains(&u) || (13+shift..18+shift).contains(&u) {
                            5
                        } else { 1 }
                    };
                    cells[(16-h-stem+y)*16 + 8-w/2+x] = ink;
                }
            }
            a.tiles(16,16,&cells);
        }
    }
    // Two road hazards share the same silhouettes at four depths.
    a.mark("PATCHES");
    a.palette(85, &[0, 0x10101a, 0x2d273c, 0x54516c, 0x85819a]);
    a.palette(86, &[0, 0x243450, 0x456582, 0x6896ae, 0xc3e7ec]);
    for w in [5i32, 10, 16, 23] {
        let mut pixels = [0u8; 48 * 16];
        let h = (w + 3) / 5;
        for y in -h..=h {
            for x in -w..=w {
                let r = x*x*h*h + y*y*w*w;
                let noise = (x*37 + y*19 + x*y*7) & 31;
                if 32*r <= w*w*h*h*(27 + (noise & 7)) {
                    pixels[((y+9)*48+x+24) as usize] =
                        if y < 0 && noise < 6 { 4 } else if 2*r > w*w*h*h { 1 } else if noise < 10 { 3 } else { 2 };
                }
            }
        }
        a.tiles(48,16,&pixels);
    }
    let mut tracks = Vec::new();
    let mut profiles = Vec::new();
    let mut physics = Vec::new();
    a.mark("SKIES");
    for course in 0..33 {
        let data = course_data(course);
        // Pace ratings from the race setup. The special event has no
        // regular traffic rating. Reuse the opening event for free play.
        let pace = [
            90u8, 100, 110, 110, 115, 105, 100, 95, 105, 100, 105, 110, 85, 115, 125, 105, 120,
            100, 105, 110, 115, 85, 115, 110, 125, 115, 135, 100, 100, 95, 115, 130, 90,
        ];
        let segments = data.raw_segments();
        assert!((1..=255).contains(&(segments.len() / 2)));
        physics.extend([(segments.len() / 2) as u8, pace[course as usize]]);
        let mut grade = 0i16;
        for pair in segments.chunks_exact(2) {
            physics.extend([pair[0], (-grade) as u8]);
            grade += pair[1] as i8 as i16;
        }
        physics.resize((course as usize + 1) * 514, 0);

        let theme = data.theme;
        let scene = art::Landscape::new(theme, course);
        let mountains = ridges::Ridge::get(course, theme);
        let col = |k: usize| data.colors[k - 3];
        let sky = |x: i32, y: i32| scene.sky(x, y);
        let mut p = vec![0];
        for altitude in [-80, -70, -63, -56, -49, -43, -36, -29, -22, -16, -10, -4, 2] {
            p.push(sky(5, altitude));
        }
        p.extend([0xffe6a3, 0xfffede]);
        a.palette(52 + course as usize, &p);
        a.palette(164 + course as usize, &mountains.colors[0]);
        a.palette(197 + course as usize, &mountains.colors[1]);

        // One 320-pixel cloud cycle per 960-pixel ridge cycle.
        let mut skybox = Vec::new();
        for y in 0..112 {
            for x in 0..640 {
                skybox.push(sky(x % 320, y - 102));
            }
        }
        a.image(640, 112, &p, &skybox);
        let mut ridge = Vec::with_capacity(1280 * 32);
        for row in mountains.ink.chunks_exact(960) {
            ridge.extend_from_slice(row);
            ridge.extend_from_slice(&row[..320]);
        }
        // Both rows of a mountain column fit into the low tile bank.
        assert!(a.c.len() / 128 + 160 < 65536 - 280);
        a.tiles(1280, 32, &ridge);
        let mut surface = vec![0];
        for k in 3..11 {
            surface.push(rgb(if k == 3 || k == 7 {
                scene.verge(k, col(k))
            } else {
                col(k)
            }));
        }
        surface[7] = surface[3] + 0x080808;
        surface.extend([
            0xeeeede,
            0x93928a,
            0x4c4947,
            surface[1].saturating_add(0x101010),
        ]);
        // The second palette advances the ground by 64 units. This is
        // a full kerb cycle, so keep inks 2 and 6 in the same order.
        // Grass and asphalt invert, and inks 13/14 switch the lane paint.
        let mut next = surface.clone();
        for k in [1, 3] {
            next.swap(k, k + 4);
        }
        surface.extend([surface[9], surface[7]]);
        next.extend([next[3], next[9]]);
        a.palette(88 + course as usize, &surface);
        a.palette(128 + course as usize, &next);
        for sample in 0..256 {
            let z = sample * LAP / 256;
            let elev = data.slope(z);
            let grade = if elev == 0 {
                1
            } else if elev < 0 {
                2
            } else {
                0
            };
            let curve = (data.bend(z) + 35) / 10;
            let tree = match theme {
                0 | 3 | 9 => 1,
                2 => 2,
                4 | 8 => 3,
                _ => 0,
            };
            tracks.push((curve + grade * 8 + tree * 32) as u8);
        }
        // Preserve the physics samples. Smooth the visible road independently
        // across the lap boundary. One record for eight units of distance.
        let mut headings = vec![0i32; 1025];
        for i in 0..1024 {
            headings[i + 1] = headings[i] + data.bend(i as i32 * LAP / 1024);
        }
        let closure = (headings[1024] + 3840).div_euclid(7680) * 7680 - headings[1024];
        for i in 0..1024 {
            let mut curve = 0;
            let mut slope = 0;
            for k in -7i32..=7 {
                let w = 8 - k.abs();
                let z = (i as i32 + 5 + k) * LAP / 1024;
                curve += data.bend(z) * w;
                let e = data.slope(z);
                slope -= e as i32 * w;
            }
            let turn = (curve * 80 / 30 / 64).clamp(-80, 80);
            let grade = (slope / 12).clamp(-8, 8);
            let heading = ((headings[i] + closure * i as i32 / 1024) / 8).rem_euclid(960);
            profiles.extend([turn as u8, grade as u8, (heading >> 8) as u8, heading as u8]);
        }
    }
    // A window of 21 columns is selected at run time, with an eight-pixel
    // horizontal margin on each side. The MC68000 reflects left bends.
    for small in [false, true] {
        a.mark(if small { "SPLIT" } else { "ASPHALT" });
        let h = if small { 48 } else { 144 };
        let depth = if small { 40 } else { 124 };
        let mut surface = vec![0u8; 336 * h];
        for bend in 0..=11 {
            for lane in -8..=8 {
                for phase in 0..4 {
                    for y in 0..h as i32 {
                        let row = &mut surface[y as usize * 336..][..336];
                        let d = (y * 128 + depth / 2) / depth;
                        let s = 128 - d;
                        let half = body::road_half_width(d);
                        let cx = 168 - lane * d / 8 + (bend * s * s + 1024) / 2048;
                        // Equal lengths in world space compress into the horizon.
                        let z = 9216 / (d + 2) + 16 * phase;
                        let dark = (z >> 6) & 1 == 0;
                        // Two 16-unit phases per colour, independent of the ground.
                        let kerb = if z & 32 == 0 { 2 } else { 6 };
                        let edge = (half / 13).max(1);
                        let paint = (half / 46).max(1);
                        for (x, pixel) in row.iter_mut().enumerate() {
                            let x = x as i32;
                            let offset = (x - cx).abs();

                            *pixel = if offset >= half {
                                if dark {
                                    1
                                } else {
                                    5
                                }
                            } else if half < 5 {
                                // Sub-pixel kerbs and paint merge into the tarmac.
                                3
                            } else if offset >= half - edge {
                                kerb
                            } else if offset >= half - edge - paint {
                                9
                            } else if half >= 9 && (offset - half / 3).abs() < paint {
                                if d < 21 {
                                    10
                                } else if z & 63 < 8 {
                                    9
                                } else if dark {
                                    13
                                } else {
                                    14
                                }
                            } else if dark {
                                3
                            } else {
                                7
                            };
                        }
                    }
                    a.tiles(336, h, &surface);
                }
            }
        }
    }
    // The headlamp masks are baked for each steering step at each pitch.
    // Keyed gaps in the mask let asphalt and painted lines show through.
    a.mark("BEAMS");
    a.palette(
        231,
        &[
            0, 0x151b29, 0x1b2232, 0x202838, 0x293041, 0x323949, 0x394252, 0x464d57, 0x51575f,
            0x5b6065, 0x666969, 0x737371, 0x818076, 0x918d7b, 0x9d987e, 0xada582,
        ],
    );
    {
        let width = 128;
        for split in [false, true] {
            let h = if split { 32 } else { 96 };
            {
                let classic = false;
                for steering in -4..=4 {
                    let mut beam = vec![0u8; width * h];
                    for y in 0..h {
                        let d = 14 + (y * 100 / h) as i32;
                        let shift = art::light_axis(steering, classic, d)
                            - art::light_axis(steering, classic, 64);
                        for x in 0..width {
                            let value = art::beam(
                                (x as i32 - width as i32 / 2) * (128 / width as i32) - shift,
                                d,
                            );
                            let spot = [0, 4, 1, 5, 6, 2, 7, 3, 1, 5, 0, 4, 7, 3, 6, 2]
                                [(x & 3) + 4 * (y & 3)];
                            if value > 0 && spot < 3 + (value / 4) {
                                beam[y * width + x] = value.min(15) as u8;
                            }
                        }
                    }
                    a.tiles(width, h, &beam);
                }
            }
        }
    }
    // Short, translucent-looking pools for nearby traffic. The empty
    // texels preserve lane markings, and the cars are drawn on top.
    a.mark("LIGHTS");
    a.palette(230, &[0, 0x393e54, 0x626470, 0x827e70, 0xa89e7c]);
    for split in [false, true] {
        for step in 0..4 {
            let width = 16 * (step + 2);
            let mut pool = vec![0u8; width * 16];
            let h = if split { 3 + step } else { 6 + step * 3 };
            for y in 0..h {
                for x in 0..width {
                    let dx =
                        (((2 * x + 1) as i32 - width as i32).abs() * 100 / width as i32 - 36).abs();
                    let dy = ((2 * y + 1) as i32 - h as i32) * 100 / h as i32;
                    let k = dx * dx * 2 + dy * dy;
                    let check = (x ^ y) & 1;
                    if k < 9000 && (check == 0 || k < 1700) && (k < 6200 || (x + y) % 4 == 0) {
                        pool[(16 - h + y) * width + x] = if k < 570 {
                            4
                        } else if k < 1400 {
                            3
                        } else if k < 4250 {
                            2
                        } else {
                            1
                        };
                    }
                }
            }
            a.tiles(width, 16, &pool);
        }
    }

    // The cockpit shares the mountain columns. The two additional rows
    // cover the road *before* traffic, at no cost in sprite columns.
    // 16 scroll phases decouple the cones from the moving background.
    a.mark("DASH_LIGHTS");
    a.palette(
        232,
        &[
            0, 0x151f26, 0x19262c, 0x202c32, 0x263336, 0x303b3c, 0x394343, 0x434c48, 0x4c554d,
            0x565e53, 0x64695b, 0x727461, 0x827f6b, 0x958f77, 0xa39e86, 0xb6ac92,
        ],
    );
    let start = a.c.len();
    for (slope, near) in [22, 18, 14].into_iter().enumerate() {
        for steer in -4..=4 {
            for scroll in 0..16 {
                let phase = ground_light::Atlas::<3, 9, 16>::checked_index(
                    slope as u16,
                    (steer + 4) as u16,
                    scroll as u16,
                )
                .unwrap();
                assert_eq!(a.c.len() - start, phase as usize * 42 * 128);
                let mut pixels = vec![0; 336 * 32];
                for y in 0..32i32 {
                    for x in 0..320i32 {
                        let value = art::forward_beam(x - 160, y, near, steer);
                        let spot = [0, 12, 3, 15, 8, 4, 11, 7, 2, 14, 1, 13, 10, 6, 9, 5]
                            [((x & 3) + 4 * (y & 3)) as usize];
                        if value > 0 && spot < 2 + value * 2 / 3 {
                            pixels[(y * 336 + scroll + x) as usize] = value as u8;
                        }
                    }
                }
                a.tiles(336, 32, &pixels);
            }
        }
    }
    // link.py enforces the 16 MiB limit on video.bin after packing.
    println!("C-ROM before packing {} bytes", a.c.len());
    std::fs::write(out.join("c1.bin"), a.c).unwrap();
    std::fs::write(out.join("pal.bin"), a.pal).unwrap();
    std::fs::write(out.join("physics.bin"), physics).unwrap();
    std::fs::write(out.join("track.bin"), tracks).unwrap();
    std::fs::write(out.join("profile.bin"), profiles).unwrap();
    let mut f = std::fs::File::create(out.join("tiles.rs")).unwrap();
    write!(f, "{}", a.defs).unwrap();
}
