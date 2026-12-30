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
    for h in [7, 10, 14, 18, 23, 27, 31, 35, 39] {
        for k in -10..=10 {
            let p = rear::Pose::traffic(k * 2, 0, h);
            let mut tile = vec![0u8; 112 * 48];
            let x = (112 - p.w) / 2;
            for i in 0..p.w {
                let mut low = 0;
                for j in 0..h {
                    let c = p.pixels[(i + j * p.w) as usize];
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
        let mut skybox = Vec::new();
        for y in 0..112 {
            for x in 0..320 {
                let mut v = sky(x as i32, y as i32 - 99);
                if y >= 80 {
                    let off = (y - 80) * 40 + x / 8;
                    let mut k = 0;
                    for b in 0..3 {
                        k |= (((mountains[off + b * 3840] >> (7 - x % 8)) & 1) as usize) << b;
                    }
                    if k < 7 {
                        v = scene.peak(k, ramp[k]);
                    }
                }
                skybox.push(v);
            }
        }
        a.image(320, 112, &p, &skybox);
        let mut surface = vec![0];
        for k in 3..11 {
            surface.push(rgb(if k == 3 || k == 7 {
                scene.verge(k, col(k))
            } else {
                col(k)
            }));
        }
        surface.extend([0xfaf5e0, 0xdd2718, 0x182118, 0xfacf40]);
        a.palette(88 + course as usize, &surface);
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
    }
    a.mark("ASPHALT");
    let road = bank(89);
    for small in [false, true] {
        if small {
            a.mark("SPLIT");
        }
        let h = if small { 80 } else { 144 };
        let mut surface = vec![0u8; 320 * h];
        for grade in 0..3i32 {
            for turn in -3..=3i32 {
                for side in -8..=8i32 {
                    for phase in 0..4i32 {
                        let horizon = if small {
                            15 + 4 * (grade - 1)
                        } else {
                            16 + 10 * (grade - 1)
                        };
                        for y in 0..h as i32 {
                            let row = &mut surface[y as usize * 320..][..320];
                            if y < horizon {
                                row.fill(0);
                                continue;
                            }
                            let d = ((y - horizon) * 128 / (h as i32 - horizon - 4)).min(135);
                            let w = (d * 3 / 2 + 6).clamp(14, 230);
                            let s = 128 - d;
                            let cx = 160 - side * (d + 4) / 8 + turn * s * s / 512;
                            let stripe = ((8192 / (d + 5) + phase * 16) >> 5) & 1;
                            let start = long(road, pattern_offset(w as u16) as usize) + 42;
                            row.fill((1 + 4 * stripe) as u8);
                            for x in (cx - w).max(0)..(cx + w).min(320) {
                                let u = (x - cx + w) as usize;
                                let value = pair(road, start + u / 8, 23662, u);
                                row[x as usize] = (1 + 4 * stripe) as u8 + value as u8;
                            }
                        }
                        a.tiles(320, h, &surface);
                    }
                }
            }
        }
    }
    assert!(a.c.len() <= 64 * 1024 * 1024);
    println!("C-ROM {} bytes", a.c.len());
    std::fs::write(out.join("c1.bin"), a.c).unwrap();
    std::fs::write(out.join("pal.bin"), a.pal).unwrap();
    std::fs::write(out.join("track.bin"), tracks).unwrap();
    let mut f = std::fs::File::create(out.join("tiles.rs")).unwrap();
    write!(f, "{}", a.defs).unwrap();
}
