use crate::Setup;
pub const GRID: usize = 20;
pub const LAP: i32 = 120000;
pub const FINISH: i32 = LAP * 2;
#[derive(Clone, Copy, Default)]
pub struct Input {
    pub turn: i32,
    pub gas: bool,
    pub brake: bool,
    pub shift: i32,
}
#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub struct Car {
    pub x: i32,
    pub distance: i32,
    pub speed: i32,
    pub gear: i32,
    pub time: u32,
    pub hit: u8,
    pub steering: i32,
    pub braking: bool,
    pub fuel_used: u32,
}
pub struct Race {
    pub setup: Setup,
    pub cars: [Car; GRID],
    pub course: u8,
    pub tick: u32,
    pub scores: [u16; GRID],
    pub done: bool,
}
#[no_mangle]
pub extern "C" fn gear_limit(gear: u16) -> u16 {
    40u16.wrapping_add(gear.wrapping_mul(38))
}
#[no_mangle]
pub extern "C" fn lane_center(lane: u16) -> i16 {
    (lane as i16).wrapping_mul(72).wrapping_sub(72)
}
#[no_mangle]
pub extern "C" fn width_offset(depth: u16) -> u16 {
    depth.wrapping_mul(2).wrapping_add(53916)
}
#[no_mangle]
pub extern "C" fn pattern_offset(width: u16) -> u16 {
    width.wrapping_mul(8).wrapping_add(47516)
}
#[no_mangle]
pub extern "C" fn scene_offset(index: u16) -> u16 {
    index.wrapping_mul(12).wrapping_add(164)
}
#[no_mangle]
pub extern "C" fn points(position: u16) -> u16 {
    42u16.wrapping_sub(position.wrapping_mul(2))
}

#[no_mangle]
pub extern "C" fn car_stage_offset(depth: u16) -> u16 {
    depth.wrapping_mul(2).wrapping_add(54428)
}

pub fn bank(index: usize) -> &'static [u8] {
    let bytes = include_bytes!("../data/graphics.bin");
    let start = u32::from_le_bytes(bytes[index * 4..index * 4 + 4].try_into().unwrap()) as usize;
    assert!(start > 0);
    &bytes[start..]
}
pub fn word(d: &[u8], p: usize) -> usize {
    u16::from_be_bytes([d[p], d[p + 1]]) as usize
}
pub fn segment(course: u8, z: i32) -> (usize, usize) {
    let a = bank(course as usize);
    let n = word(a, 0);
    let t = z.rem_euclid(LAP) as usize * n;
    (t / LAP as usize, t % LAP as usize)
}
pub fn bend(course: u8, z: i32) -> i32 {
    let a = bank(course as usize);
    let (j, f) = segment(course, z);
    let k = |i: usize| a[scene_offset((i % word(a, 0)) as u16) as usize] as i8 as i32;
    // Track offsets are subtracted from screen X. Positive input turns right.
    -(k(j) * (LAP - f as i32) + k(j + 1) * f as i32) * 5 / LAP
}
impl Race {
    pub fn new(setup: Setup) -> Self {
        let mut r = Self {
            setup,
            cars: [Car::default(); GRID],
            course: setup.courses().start,
            tick: 0,
            scores: [0; GRID],
            done: false,
        };
        r.grid();
        r
    }
    fn grid(&mut self) {
        self.tick = 0;
        self.done = false;
        for (i, c) in self.cars.iter_mut().enumerate() {
            *c = Car {
                x: if i % 2 == 0 { -48 } else { 48 },
                distance: (i / 2) as i32 * 850,
                gear: 1,
                ..Car::default()
            }
        }
    }
    pub fn next(&mut self) -> bool {
        if !self.done || self.course + 1 >= self.setup.courses().end {
            return false;
        }
        self.course += 1;
        self.grid();
        true
    }
    pub fn players(&self) -> usize {
        if self.setup.two {
            2
        } else {
            1
        }
    }
    pub fn rank(&self, i: usize) -> u16 {
        let a = self.cars[i];
        1 + self
            .cars
            .iter()
            .enumerate()
            .filter(|(j, b)| {
                if a.time > 0 {
                    b.time > 0 && (b.time, *j) < (a.time, i)
                } else {
                    b.time > 0 || (b.distance, *j) > (a.distance, i)
                }
            })
            .count() as u16
    }
    pub fn advance(&mut self, inputs: [Input; 2]) {
        if self.done {
            return;
        }
        self.tick += 1;
        if self.tick <= 150 {
            return;
        }
        let n = self.players();
        let field = self.cars;
        for (i, c) in self.cars.iter_mut().enumerate() {
            if c.time != 0 {
                continue;
            }
            c.hit = c.hit.saturating_sub(1);
            let curve = bend(self.course, c.distance);
            let u = if i < n {
                inputs[i]
            } else {
                // Pick a clear lane from a common snapshot, including across the lap seam.
                let desired = ((i as i32 + c.distance / 18000) % 3) as u16;
                let gap = |x: i32| {
                    field
                        .iter()
                        .enumerate()
                        .filter(|(j, q)| *j != i && q.time == 0 && (q.x - x).abs() < 40)
                        .map(|(_, q)| (q.distance - c.distance).rem_euclid(LAP))
                        .min()
                        .unwrap_or(LAP)
                };
                let target = (0..3)
                    .map(|k| lane_center(k) as i32)
                    .max_by_key(|&x| {
                        gap(x).min(1800)
                            - (x - c.x).abs() * 3
                            - (x - lane_center(desired) as i32).abs() * 4
                    })
                    .unwrap();
                let blocked = gap(c.x) < 480;
                Input {
                    turn: (target - c.x).signum(),
                    brake: blocked && c.speed > 80,
                    gas: c.speed
                        < 155 + (i as i32 * 7) % 41 + self.course as i32 % 10 - curve.abs(),
                    ..Input::default()
                }
            };
            if i < n && self.setup.manual[i] {
                c.gear = (c.gear + u.shift).clamp(1, 5)
            } else {
                c.gear = (1 + (c.speed - 28).max(0) / 38).min(5)
            }
            c.braking = u.brake;
            c.steering += (4 * u.turn - c.steering).signum();
            let cap = gear_limit(c.gear as u16) as i32;
            let dv = if u.brake {
                -6
            } else if c.x.abs() > 102 && c.speed > 68 {
                -4
            } else if c.speed > cap {
                -3
            } else if u.gas {
                if c.speed < 90 {
                    3
                } else {
                    1
                }
            } else {
                -1
            };
            c.speed = (c.speed + dv).clamp(0, 230);
            if dv > 0 {
                c.speed = c.speed.min(cap)
            }
            if c.speed > 0 {
                c.x = (c.x + u.turn.clamp(-1, 1) * 4 - curve * c.speed * c.speed / 420000)
                    .clamp(-160, 160);
            }
            c.distance += c.speed;
            c.fuel_used += c.speed as u32 * if u.gas { 10 } else { 6 };
            if c.distance >= FINISH {
                c.time = self.tick - 150
            }
        }
        for i in 0..n {
            for j in i + 1..GRID {
                let (a, b) = self.cars.split_at_mut(j);
                let p = &mut a[i];
                let q = &mut b[0];
                if p.time + q.time == 0
                    && p.hit == 0
                    && q.hit == 0
                    && ((p.distance - q.distance + LAP / 2).rem_euclid(LAP) - LAP / 2).abs() < 320
                    && (p.x - q.x).abs() < 34
                {
                    let dir = if p.x < q.x { -1 } else { 1 };
                    p.x = (p.x + dir * 22).clamp(-160, 160);
                    q.x = (q.x - dir * 22).clamp(-160, 160);
                    p.speed = p.speed * 2 / 3;
                    q.speed = q.speed * 2 / 3;
                    p.hit = 30;
                    q.hit = 30;
                }
            }
        }
        if self.cars[..n].iter().all(|c| c.time > 0) {
            self.done = true;
            for i in 0..GRID {
                self.scores[i] += points(self.rank(i))
            }
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::Panel;
    #[test]
    fn season() {
        let mut r = Race::new(Panel::default().setup());
        for course in 0..7 {
            assert_eq!(r.course, course);
            for _ in 0..6000 {
                r.advance(
                    [Input {
                        gas: true,
                        ..Input::default()
                    }; 2],
                );
                if r.done {
                    break;
                }
            }
            assert!(r.done);
            assert_eq!(r.scores.iter().sum::<u16>(), 420 * (course as u16 + 1));
            assert_eq!(r.next(), course < 6);
        }
    }
    #[test]
    fn dual() {
        let mut s = Panel::default().setup();
        s.two = true;
        s.manual[0] = true;
        let mut r = Race::new(s);
        for _ in 0..500 {
            r.advance([
                Input {
                    gas: true,
                    ..Input::default()
                },
                Input::default(),
            ])
        }
        assert!(r.cars[0].speed <= 81);
        assert_eq!(r.cars[1].distance, 0);
        assert!(!r.done)
    }
    #[test]
    fn impact() {
        let mut r = Race::new(Panel::default().setup());
        r.tick = 150;
        r.cars[1].x = r.cars[0].x;
        r.advance([Input::default(); 2]);
        assert_eq!(r.cars[0].hit, 30)
    }
}

#[test]
fn all_routes() {
    let mut setup = crate::Panel::default().setup();
    for level in 0..4 {
        setup.level = level;
        setup.two = true;
        let mut r = Race::new(setup);
        for course in setup.courses() {
            assert_eq!(r.course, course);
            for _ in 0..6500 {
                let mut controls = [Input::default(); 2];
                for (j, u) in controls.iter_mut().enumerate() {
                    u.gas = true;
                    u.turn = (-r.cars[j].x).signum()
                }
                r.advance(controls);
                if r.done {
                    break;
                }
            }
            assert!(r.done);
            assert!(r.cars[1].time > 0);
            assert_eq!(r.next(), course + 1 < setup.courses().end)
        }
    }
}

#[test]
fn corner_sign_matches_projected_road() {
    use crate::projection::{Line, Road};
    for (course, z, direction) in [(0, 47500, 1), (3, 53200, -1)] {
        let road = Road::new(course, z, 0, 208);
        let mut rows = [Line::default(); 216];
        road.scan_arcade(&mut rows);
        let center = rows
            .iter()
            .filter(|l| l.width > 0)
            .max_by_key(|l| l.width)
            .unwrap()
            .center;
        let ahead = rows
            .iter()
            .filter(|l| l.width > 0)
            .min_by_key(|l| (l.depth - 48).abs())
            .unwrap();
        assert_eq!((ahead.center - center).signum(), direction);
        assert_eq!(bend(course, z).signum(), direction);
    }
}
