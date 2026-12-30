#![windows_subsystem = "windows"]
mod video;
use lotus_arcade::{race::*, *};
use minifb::{Key as K, KeyRepeat, Scale, Window, WindowOptions};
use video::*;
fn input(w: &Window, i: usize, mode: usize) -> Input {
    let [l, r, u, d, a, b, m, p] = if i == 0 {
        [K::Left, K::Right, K::Up, K::Down, K::X, K::W, K::C, K::V]
    } else {
        [K::Q, K::D, K::Z, K::S, K::F, K::G, K::R, K::T]
    };
    let held = |k| w.is_key_down(k);
    let edge = |k| w.is_key_pressed(k, KeyRepeat::No);
    Input {
        turn: held(r) as i32 - held(l) as i32,
        gas: held(if mode == 1 { u } else { a }) || held(u),
        brake: held(if mode == 0 { b } else { d }) || held(d),
        shift: edge(p) as i32 - edge(m) as i32,
    }
}

// F2 inspection is isolated from race and championship state.
struct Survey {
    race: Race,
    phase: i32,
}
impl Survey {
    fn start() -> Self {
        let mut race = Race::new(Panel::default().setup());
        race.course = 1;
        race.tick = 400;
        race.cars[0].x = 0;
        for other in &mut race.cars[1..] {
            other.time = 1;
        }
        let mut survey = Self { race, phase: 640 };
        survey.seek(0, 0);
        survey
    }
    fn seek(&mut self, change: i32, step: i32) {
        if change != 0 {
            self.race.course = (self.race.course as i32 + change).rem_euclid(33) as u8;
            self.phase = 0;
        }
        let count = word(bank(self.race.course as usize), 0) as i32 * 16;
        self.phase = (self.phase + step).rem_euclid(count);
        self.race.cars[0].distance = (self.phase * LAP + count - 1) / count;
    }
}
#[test]
fn survey_wrap() {
    let mut s = Survey::start();
    assert_eq!(s.race.course, 1);
    s.seek(-1, -1);
    assert_eq!(s.phase, 122 * 16 - 1);
    s.seek(0, 1);
    assert_eq!(s.race.cars[0].distance, 0);
    s.seek(-1, 0);
    assert_eq!(s.race.course, 32);
    s.seek(1, 0);
    assert_eq!(s.race.course, 0);
}
const TITLE: &str = "Lotus Esprit Turbo Challenge : the tribute";
fn main() {
    let mut w = Window::new(
        TITLE,
        320,
        224,
        WindowOptions {
            scale: Scale::X2,
            resize: true,
            ..Default::default()
        },
    )
    .unwrap();
    w.set_target_fps(50);
    let mut v = Canvas::new();
    v.tribute = true;
    v.views = [ViewMode::Chase; 2];
    let mut panel = Panel::default();
    let mut race: Option<Race> = None;
    let mut paused = false;
    let mut survey: Option<Survey> = None;
    while w.is_open() {
        let horizon = w.is_key_pressed(K::F3, KeyRepeat::No);
        let artwork = w.is_key_pressed(K::F4, KeyRepeat::No);
        let mut changed = horizon || artwork;
        v.extended ^= horizon;
        v.tribute ^= artwork;
        for (i, key) in [K::F5, K::F6].into_iter().enumerate() {
            if w.is_key_pressed(key, KeyRepeat::No) {
                v.views[i] = v.views[i].next();
                changed = true;
            }
        }
        if changed {
            let mode = if v.tribute { "Tribute" } else { "Amiga" };
            let extra = if v.extended { " + Horizon" } else { "" };
            w.set_title(&format!(
                "{TITLE}   /   {mode}{extra}   /   J1 {}   J2 {}",
                v.views[0].name(),
                v.views[1].name()
            ));
        }
        let tap = |k| w.is_key_pressed(k, KeyRepeat::No);
        if let Some(view) = &mut survey {
            if tap(K::F2) || tap(K::Escape) {
                survey = None;
                v.menu(&panel)
            } else {
                let step = w.is_key_down(K::Right) as i32 - w.is_key_down(K::Left) as i32;
                let single = tap(K::Period) as i32 - tap(K::Comma) as i32;
                view.seek(tap(K::Down) as i32 - tap(K::Up) as i32, step + single);
                v.race(&view.race);
                v.survey_label(view.race.course, view.phase)
            }
        } else if let Some(r) = &mut race {
            if tap(K::Escape) || (r.done && tap(K::Enter) && !r.next()) {
                race = None;
                panel.press(Key::B);
                paused = false;
                continue;
            }
            if !r.done && tap(K::P) {
                paused = !paused
            }
            if !paused && w.is_active() {
                r.advance([
                    input(&w, 0, r.setup.controls[0]),
                    input(&w, 1, r.setup.controls[1]),
                ])
            }
            v.race(r);
            if paused {
                v.center(100, "PAUSE", 2, ICE)
            }
        } else {
            if tap(K::F2) && panel.page() == Page::Home {
                survey = Some(Survey::start());
            }
            if tap(K::Escape) && panel.page() == Page::Home {
                break;
            }
            for (k, key) in [
                (K::Up, Key::Up),
                (K::Down, Key::Down),
                (K::Left, Key::Left),
                (K::Right, Key::Right),
                (K::Enter, Key::A),
                (K::Escape, Key::B),
                (K::Space, Key::Start),
            ] {
                if tap(k) {
                    if let Some(s) = panel.press(key) {
                        race = Some(Race::new(s));
                    }
                    break;
                }
            }
            v.menu(&panel)
        }
        if w.update_with_buffer(&v.pixels, 320, 224).is_err() {
            break;
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn screens() {
        let mut v = Canvas::new();
        let mut p = Panel::default();
        for _ in 0..4 {
            v.menu(&p);
            p.press(Key::A);
            v.menu(&p);
            p.press(Key::B);
            p.press(Key::Down);
        }
        for two in [false, true] {
            let mut s = p.setup();
            s.two = two;
            let mut r = Race::new(s);
            for frame in 0..5000 {
                r.advance(
                    [Input {
                        gas: true,
                        ..Input::default()
                    }; 2],
                );
                if frame % 25 == 0 || r.done {
                    v.pixels.fill(0xdeadbeef);
                    v.race(&r);
                    assert!(!v.pixels.contains(&0xdeadbeef));
                    if !two && frame == 500 {
                        if let Ok(path) = std::env::var("PREVIEW") {
                            let mut bytes = b"P6\n320 224\n255\n".to_vec();
                            for x in &v.pixels {
                                bytes.extend_from_slice(&x.to_be_bytes()[1..])
                            }
                            std::fs::write(path, bytes).unwrap()
                        }
                    }
                }
                if r.done {
                    break;
                }
            }
            assert!(r.done);
        }
    }
}
