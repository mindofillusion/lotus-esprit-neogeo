//! Deterministic capture harness. Runs the normal race step and all AI cars.
use super::*;
use std::io::{BufWriter, Write};
#[test]
#[ignore = "Set LOTUS_CAPTURE to a directory for RGB24 frames at 50 Hz"]
fn film() {
    let dir = std::env::var("LOTUS_CAPTURE").unwrap();
    let mut v = Canvas::new();
    v.tribute = true;
    let mut csv = BufWriter::new(std::fs::File::create(format!("{dir}/projection.csv")).unwrap());
    writeln!(
        csv,
        "scene,frame,id,role,gap,steer,yaw,height,rx,ry,fx,fy,clip,rear_error,front_error"
    )
    .unwrap();
    for (name, course, start, driver, lane, gap, speed, frames, mode) in [
        ("left", 0, 200, 6, -72, 680, 166, 135, ViewMode::Chase),
        ("right", 4, 200, 2, 72, 570, 183, 117, ViewMode::Chase),
        ("high", 0, 200, 6, -72, 680, 166, 135, ViewMode::High),
        ("grid", 0, 250, 6, -72, 2710, 201, 100, ViewMode::Chase),
        ("pair", 0, 200, 6, -72, 2710, 201, 102, ViewMode::Chase),
        ("contact", 0, 18400, 5, -72, 1860, 193, 98, ViewMode::Chase),
        ("curve", 0, 18400, 5, -72, 1860, 193, 98, ViewMode::Chase),
        ("crest", 8, 5000, 3, -72, 1750, 174, 94, ViewMode::Chase),
    ] {
        let mut r = Race::new(Panel::default().setup());
        r.tick = 500;
        r.course = course;
        v.views = [mode; 2];
        for (j, c) in r.cars.iter_mut().enumerate() {
            c.distance = start + 6500 + 950 * j as i32;
            c.x = lane_center((j % 3) as u16) as i32;
            c.speed = 170;
            c.gear = 5;
        }
        r.cars[0].distance = start;
        r.cars[0].x = 0;
        r.cars[0].speed = speed;
        r.cars[driver].distance = start + gap;
        r.cars[driver].x = lane;
        r.cars[driver].speed = 155 + (driver as i32 * 7) % 41 + course as i32 % 10;
        if name == "grid" {
            for j in 1..GRID {
                r.cars[j].x = if j % 2 == 0 { -72 } else { 72 };
                r.cars[j].distance = start + 800 + ((j - 1) / 2) as i32 * 540;
                r.cars[j].speed = 155 + (j as i32 * 7) % 41;
            }
        }
        if name == "pair" {
            r.cars[5].x = 72;
            r.cars[5].distance = start + 780;
            r.cars[5].speed = 190;
        }
        if name == "curve" || name == "contact" {
            r.cars[1].distance = start + 600;
            r.cars[1].x = 72;
            r.cars[1].speed = 162;
            r.cars[3].distance = start + if name == "curve" { 5900 } else { 2510 };
            r.cars[3].x = 0;
        }
        let mut out = BufWriter::new(std::fs::File::create(format!("{dir}/{name}.rgb")).unwrap());
        let mut data = vec![0u8; 320 * 224 * 3];
        for t in 0..frames {
            let ctrl = name == "curve" || name == "contact" || name == "crest";
            let me = r.cars[0];
            let force = bend(r.course, me.distance) * me.speed * me.speed / 420000;
            let turn = if ctrl {
                if (force - me.x).abs() >= 3 {
                    (force - me.x).signum()
                } else {
                    0
                }
            } else {
                0
            };
            r.advance([
                Input {
                    gas: ctrl || r.cars[0].speed < speed,
                    turn,
                    ..Input::default()
                },
                Input::default(),
            ]);
            let player = r.cars[0];
            let other = r.cars[driver];
            if t % 10 == 0 {
                println!(
                    "{name} {t} gap={} x={} me={} hit={}",
                    other.distance - player.distance,
                    other.x,
                    player.x,
                    player.hit
                );
            }
            v.race(&r);
            for obs in &v.observations {
                let gap = passing::gap(r.cars[obs.driver].distance, player.distance);
                let [rx, ry] = obs.rear;
                let [fx, fy] = obs.front;
                let errs = format!(",{:.2},{:.2}", obs.error[0], obs.error[1]);
                writeln!(
                    csv,
                    "{name},{t},{},{},{gap},{},{},{},{rx:.2},{ry:.2},{fx:.2},{fy:.2},{}{errs}",
                    obs.driver, obs.label, obs.steering, obs.yaw, obs.height, obs.clip
                )
                .unwrap();
            }
            for (rgb, &pixel) in data.chunks_exact_mut(3).zip(&v.pixels) {
                rgb.copy_from_slice(&pixel.to_be_bytes()[1..]);
            }
            out.write_all(&data).unwrap();
        }
    }
}
