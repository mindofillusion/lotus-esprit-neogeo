//! Align all cars to the road raster. All coordinates here are local to the
//! player's viewport. Camera pan and the HUD margin are applied once at blit.
use super::{Line, Road, ViewMode, LAP};

pub(super) fn gap(distance: i32, player: i32) -> i32 {
    (distance - player + LAP / 2).rem_euclid(LAP) - LAP / 2
}

// Generated alongside rear.idx. Projected rear and front axle midpoints
// in 1/100 pixel from the centre of the bottom edge at reference height 39.
const AXLES: [[i16; 4]; 91] = include!("../data/axles.rs");

fn sample(angle: i32) -> [f32; 4] {
    AXLES[(45 + angle / 2) as usize].map(|v| v as f32 / 100.)
}

/// Pose whose wheelbase most closely follows the local lane tangent.
/// Apparent orientation is distinct from a driver's steering.
fn parallel(slope: f32) -> i32 {
    let sign = if slope < 0. { -1 } else { 1 };
    let mut best = 0;
    let mut error = f32::MAX;
    for n in 0..=20 {
        let a = sign * 2 * n;
        let [x, y, u, v] = sample(a);
        let d = ((u - x) - slope * (v - y)).abs();
        if d < error {
            best = a;
            error = d;
        }
    }
    best
}

pub(super) struct Traffic {
    pub x: i32,
    pub bottom: i32,
    pub angle: i32,
    pub height: i32,
    #[cfg(test)]
    pub rear_x: f32,
    #[cfg(test)]
    pub rear_y: f32,
    #[cfg(test)]
    pub slope: f32,
}

impl Traffic {
    pub fn yaw(&self, car: super::Car, human: bool) -> i32 {
        self.angle
            + if human {
                2 * car.steering
            } else {
                car.steering / 2
            }
    }

    pub fn project(
        map: &Road,
        lines: &[Line],
        lane: i32,
        depth: i32,
        behind: i32,
        mode: ViewMode,
    ) -> Option<Self> {
        let row = map.car_row(depth)?;
        let near = map.height - 1;
        let origin = row.min(near as f32);
        let visible = origin.round() as i32;
        let (obj, _, clip) = map.object16(depth)?;
        let section = |at: i32| lines[at.clamp(0, near) as usize];
        let field = |l: Line| 138. + (lane - l.offset) as f32 * l.fixed_width as f32 / 32768.;
        // In a hidden valley the scanned row belongs to the foreground.
        // Keep the car on its own surface and let the crest clip its wheels.
        let hidden = clip + 1 < visible || obj.fixed_width < 640;
        let at = section(visible);
        let base = if hidden || at.fixed_width == 0 {
            obj
        } else {
            at
        };
        let dy = if behind > 0 {
            // Continue the very interval that paints the bottom road margin.
            let span = map.height as f32 - map.car_row(65536)?;
            span * behind as f32 / 65536.
        } else {
            0.
        };
        if dy > map.height as f32 * 1.35 {
            return None;
        }
        let near_height = if mode == ViewMode::High { 31. } else { 39. };
        let w = obj.fixed_width as f32 / 16.;
        let step = (w * near_height * 0.41 / 256.).round().max(5.) as i32;
        // On a crest, adjacent scanlines can come from different hills.
        // Never fit the wheelbase to a background section beyond the car.
        let mut forward = section(visible - step);
        let limit = depth + 3 * 65536;
        if forward.depth * 256 > limit {
            forward = map.object16(limit).map(|p| p.0).unwrap_or(base);
        }
        let (slope, dw) = if hidden || forward.fixed_width <= 0 || visible - step < map.horizon {
            (0., 0.)
        } else {
            (
                (field(forward) - field(base)) / step as f32,
                (base.fixed_width - forward.fixed_width) as f32 / (16. * step as f32),
            )
        };
        let w = (w + dw.max(0.) * dy).max(1.);
        let height = (near_height * w / 256.).round().max(1.) as i32;
        let rear_x = field(base) - slope * dy;
        let rear_y = origin + dy;
        if rear_y - height as f32 >= map.height as f32 + 8. {
            return None;
        }
        let angle = if height < 5 { 0 } else { parallel(slope) };
        let [x, y, u, v] = sample(angle);
        let scale = height as f32 / 39.;
        // Compensate for discrete pixel rows and divide the remaining
        // angular quantisation error equally between the two axles.
        let bottom = (rear_y + y * scale).round();
        let delta = rear_y - (bottom - y * scale);
        let residual = (u - x - slope * (v - y)) * scale;
        let left = rear_x - x * scale + slope * delta - residual * 0.5;
        Some(Self {
            x: left.round() as i32,
            bottom: bottom as i32,
            angle,
            height,
            #[cfg(test)]
            rear_x,
            #[cfg(test)]
            rear_y,
            #[cfg(test)]
            slope,
        })
    }
}
// Test-only checks reuse the actual placement submitted to the blitter.
#[cfg(test)]
#[derive(Clone, Copy, Debug)]
pub(super) struct Observation {
    pub driver: usize,
    pub yaw: i32,
    pub height: i32,
    pub rear: [f32; 2],
    pub front: [f32; 2],
    pub error: [f32; 2],
    pub steering: bool,
    pub clip: i32,
    pub label: &'static str,
}
#[cfg(test)]
impl Traffic {
    pub(super) fn observe(
        &self,
        driver: usize,
        yaw: i32,
        steering: bool,
        clip: i32,
    ) -> Observation {
        let a = (yaw.signum() * ((yaw.abs() + 1) / 2) * 2).clamp(-90, 90);
        let [x, y, u, v] = sample(a);
        let scale = self.height as f32 / 39.;
        let rx = self.x as f32 + x * scale;
        let ry = self.bottom as f32 - y * scale;
        let fx = self.x as f32 + u * scale;
        let fy = self.bottom as f32 - v * scale;
        let residual = |x: f32, y: f32| x - self.rear_x - (self.rear_y - y) * self.slope;
        Observation {
            driver,
            yaw: a,
            height: self.height,
            rear: [rx, ry + 8.],
            front: [fx, fy + 8.],
            error: [residual(rx, ry), residual(fx, fy)],
            steering,
            clip,
            label: "traffic",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn both_lanes_follow_the_painted_perspective() {
        for h in [96, 208] {
            let road = Road::new(0, 0, 0, h);
            let mut rows = [Line::default(); 216];
            road.scan_arcade(&mut rows);
            for lane in [-768, 0, 768] {
                let mut last_road = 0;
                let mut last_height = 0;
                for d in (-48..=160).rev() {
                    let Some(p) = Traffic::project(
                        &road,
                        &rows,
                        lane,
                        d.max(0) * 4096,
                        (-d).max(0) * 4096,
                        ViewMode::Chase,
                    ) else {
                        continue;
                    };
                    assert!(p.height >= last_height && p.bottom >= last_road - 1);
                    last_road = p.bottom;
                    last_height = p.height;
                    let a = p.observe(1, p.angle, false, h + 16);
                    assert!(a.error.iter().all(|v| v.abs() < 2.1), "{a:?}");
                    assert!(p.angle.abs() <= 22);
                    if lane == 0 {
                        assert_eq!(p.angle, 0);
                    }
                    if d == 0 {
                        assert!(p.angle * lane <= 0);
                        assert_eq!(p.height, 39);
                    }
                    let row = p.rear_y.round() as usize;
                    if row < h as usize {
                        let road = rows[row];
                        let marking =
                            road.center as f32 + lane as f32 * road.fixed_width as f32 / 32768.;
                        assert!((marking - a.rear[0]).abs() < 2.);
                    }
                }
            }
        }
        assert_eq!(gap(15, LAP - 5), 20);
        assert_eq!(gap(LAP - 20, 5), -25);
    }
    #[test]
    fn every_course_and_elevation() {
        for course in 0..33 {
            for d in (0..LAP).step_by(1913) {
                for mode in [
                    ViewMode::Chase,
                    ViewMode::High,
                    ViewMode::Hood,
                    ViewMode::Cabin,
                ] {
                    let mut road = Road::new(course, d, 24, 208);
                    road.camera(mode.rise());
                    let mut rows = [Line::default(); 216];
                    road.scan_arcade(&mut rows);
                    for lane in [-1024, -256, 512] {
                        for z in [0, 1, 2, 4, 8, 12, 24, 50, 96] {
                            if let Some(p) =
                                Traffic::project(&road, &rows, lane, z * 65536, 0, mode)
                            {
                                assert!(p.height > 0 && p.height <= 39);
                                assert!(p.rear_x.is_finite() && p.rear_y.is_finite());
                                let a = p.observe(1, p.angle, false, 224);
                                if p.height >= 12 && (0.0..320.).contains(&p.rear_x) {
                                    assert!(
                                        a.error.iter().all(|v| v.abs() < 3.),
                                        "{course} {d} {mode:?} z={z} h={} slope={} {a:?}",
                                        p.height,
                                        p.slope
                                    );
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
