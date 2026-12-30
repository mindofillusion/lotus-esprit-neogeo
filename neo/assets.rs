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
#[test]
#[ignore = "Build the Neo Geo C ROM and track tables"]
fn export_neo() {
    let out = std::path::PathBuf::from(std::env::var("NEO_BUILD").unwrap());
    std::fs::create_dir_all(&out).unwrap();
    let mut a = Cart {
        c: vec![0; 128],
        pal: vec![0; 8192],
        defs: String::new(),
    };
    let mut v = Canvas::new();
    v.tribute = true;
    v.clip = 224;
    for (i, c) in [0xfff5dc, 0xffc040, 0x52faff, 0xff5353].iter().enumerate() {
        a.palette(i, &[0, *c, 0x060915]);
    }
    let logo = [
        0, 0x030303, 0x303030, 0x686868, 0xaaa79a, 0xdedbc8, 0xfffff4, 0x13301d, 0x1f5227,
        0x397633, 0x7d8a44, 0x875207, 0xc45c09, 0xed8a06, 0xffae09, 0xffda28,
    ];
    a.palette(4, &logo);
    a.mark("TITLE");
    v.menu(&Panel::default());
    a.image(320, 128, &logo, &v.pixels[..320 * 128]);
    a.mark("CREDITS");
    v.picture(include_bytes!("../data/ui1.rgb"), 1);
    a.image(320, 224, &logo, &v.pixels);
    let instruments = [
        0, 0x03040a, 0x161624, 0x333548, 0x697287, 0x99b0bc, 0xeaf0e4, 0xffcd30, 0x530010,
        0x990009, 0xe01311, 0xff5030, 0x1c742c, 0x67d329, 0x1669bd, 0x34c7f5,
    ];
    a.palette(5, &instruments);
    a.mark("NOSE");
    for small in [false, true] {
        for cabin in [false, true] {
            for step in 0..6 {
                v.pixels.fill(0x1000000);
                let mut c = Car::default();
                c.speed = step * 42;
                c.gear = step.max(1);
                v.onboard(c, 0, if small { 112 } else { 224 }, cabin);
                a.image(
                    320,
                    64,
                    &instruments,
                    &rect(&v, 0, if small { 48 } else { 160 }, 320, 64),
                );
            }
        }
    }
    a.mark("OLD");
    for frame in 0..9 {
        v.pixels.fill(0x1000000);
        v.paint_sprite(
            bank(110),
            frame,
            80,
            80,
            0,
            &[
                0, 0xc44, 0x222, 0x666, 0xccc, 0x040, 0x420, 0x660, 0x880, 0x333, 0xb00, 0x111,
                0x777, 0xeee, 0x444, 0xff0,
            ],
            Some(0),
        );
        a.image(96, 48, &instruments, &rect(&v, 32, 32, 96, 48));
    }
    for j in 0..40 {
        a.palette(j + 8, &rear::palette(j % 20, j >= 20));
    }
    a.mark("CARS");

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
                let x = (112 - width) / 2;

                for i in 0..width {
                    let mut low = 0;
                    for j in 0..h {
                        let c = p.pixels[(((2 * i + 1) * p.w) / (2 * width)
                            + ((2 * j + 1) * p.h) / (2 * h) * p.w)
                            as usize];
                        if c != 0 {
                            tile[((47 - h + j) * 112 + x + i) as usize] = c;
                            low = j;
                        }
                    }
                    if low > h / 2 {
                        for d in 1..=1 + h / 16 {
                            let y = (47 - h + low + d).min(47);
                            tile[(y * 112 + x + i) as usize] = 1;
                        }
                    }
                }
                a.tiles(112, 48, &tile);
            }
        }
    }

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
    let mut tracks = Vec::new();
    let mut profiles = Vec::new();
    a.mark("SKIES");
    for course in 0..33 {
        let data = bank(course as usize);
        let theme = word(data, 2);
        let scene = art::Landscape::new(theme, course);
        let mountains = bank(96 + theme);
        let col = |k: usize| word(data, 4 + 2 * k);
        let ramp = [0x222, 0x666, 0xccc, 0x040, col(0), col(1), col(2)];
        let sky = |x: i32, y: i32| scene.sky(x, y);
        let mut p = vec![
            0,
            sky(5, -88),
            sky(5, -67),
            sky(5, -51),
            sky(5, -33),
            sky(5, -20),
            sky(5, -6),
            0xffe6a3,
            0xfffede,
        ];
        for (j, &c) in ramp.iter().enumerate() {
            p.push(scene.peak(j, c));
        }
        a.palette(52 + course as usize, &p);

        // One 320-pixel cloud cycle per 960-pixel ridge cycle.
        let mut skybox = Vec::new();
        for y in 0..112 {
            for x in 0..640 {
                skybox.push(sky(x % 320, y - 102));
            }
        }
        a.image(640, 112, &p, &skybox);
        let mut ridge = Vec::new();
        for y in 0..32 {
            for x in 0..1280 {
                let x = x % 960;
                let off = (x / 320) * 1280 + y * 40 + (x % 320) / 8;
                let mut k = 0;
                for b in 0..3 {
                    k |= ((mountains[off + b * 3840] >> (7 - x % 8)) & 1) << b;
                }
                ridge.push(if k == 7 { 0 } else { 9 + k });
            }
        }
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
        // Half a period later, the same pixels show the opposite verge,
        // kerb and road. Ink 13/14 switches the broken lane markings.
        let mut next = surface.clone();
        for k in 1..=3 {
            next.swap(k, k + 4);
        }
        surface.extend([surface[9], surface[7]]);
        next.extend([next[3], next[9]]);
        a.palette(88 + course as usize, &surface);
        a.palette(128 + course as usize, &next);
        for sample in 0..256 {
            let z = sample * LAP / 256;
            let (seg, _) = segment(course, z);
            let elev = data[scene_offset(seg as u16) as usize + 1] as i8;
            let grade = if elev == 0 {
                1
            } else if elev < 0 {
                2
            } else {
                0
            };
            let curve = (bend(course, z) + 35) / 10;
            let tree = match theme {
                0 | 3 | 9 => 1,
                2 => 2,
                4 | 8 => 3,
                _ => 0,
            };
            tracks.push((curve + grade * 7 + tree * 32) as u8);
        }
        // Preserve the physics samples. Smooth the visible road independently
        // across the lap boundary. One record for eight units of distance.
        let mut headings = vec![0i32; 1025];
        for i in 0..1024 {
            headings[i + 1] = headings[i] + bend(course, i as i32 * LAP / 1024);
        }
        let closure = (headings[1024] + 3840).div_euclid(7680) * 7680 - headings[1024];
        for i in 0..1024 {
            let mut curve = 0;
            let mut slope = 0;
            for k in -7i32..=7 {
                let w = 8 - k.abs();
                let z = (i as i32 + 5 + k) * LAP / 1024;
                curve += bend(course, z) * w;
                let (seg, _) = segment(course, z);
                let e = data[scene_offset(seg as u16) as usize + 1] as i8;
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
                        let half = 6 + d * 3 / 2;
                        let cx = 168 - lane * d / 8 + (bend * s * s + 1024) / 2048;
                        // Equal lengths in world space compress into the horizon.
                        let z = 9216 / (d + 2) + 16 * phase;
                        let dark = (z >> 6) & 1 == 0;
                        let edge = (half / 13).max(1);
                        let paint = (half / 46).max(1);
                        for (x, pixel) in row.iter_mut().enumerate() {
                            let x = x as i32;
                            let offset = (x - cx).abs();
                            let grit = (x * 29 ^ y * 17 ^ z * 13) & 127;
                            *pixel = if offset >= half {
                                if d > 24 && grit < 3 {
                                    12
                                } else if dark {
                                    1
                                } else {
                                    5
                                }
                            } else if offset >= half - edge {
                                if dark {
                                    2
                                } else {
                                    6
                                }
                            } else if offset >= half - edge - paint {
                                9
                            } else if (offset - half / 3).abs() < paint {
                                if d < 21 {
                                    10
                                } else if z & 63 < 8 {
                                    9
                                } else if dark {
                                    13
                                } else {
                                    14
                                }
                            } else if d > 50 && grit == 0 {
                                11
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
    assert!(a.c.len() <= 32 * 1024 * 1024);
    println!("C-ROM {} bytes", a.c.len());
    std::fs::write(out.join("c1.bin"), a.c).unwrap();
    std::fs::write(out.join("pal.bin"), a.pal).unwrap();
    std::fs::write(out.join("track.bin"), tracks).unwrap();
    std::fs::write(out.join("profile.bin"), profiles).unwrap();
    let mut f = std::fs::File::create(out.join("tiles.rs")).unwrap();
    write!(f, "{}", a.defs).unwrap();
}
