use super::{rgb, Canvas, Car, ICE, SUN};
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ViewMode {
    Chase,
    High,
    Hood,
    Cabin,
    Classic,
}
impl ViewMode {
    pub const ALL: [Self; 5] = [
        Self::Chase,
        Self::High,
        Self::Hood,
        Self::Cabin,
        Self::Classic,
    ];
    pub fn next(self) -> Self {
        Self::ALL[(self as usize + 1) % 5]
    }
    pub fn name(self) -> &'static str {
        ["Poursuite", "Haute", "Capot", "Cockpit", "Arcade"][self as usize]
    }
    pub fn rise(self) -> i32 {
        match self {
            Self::High => -18,
            Self::Hood => 9,
            Self::Cabin => 5,
            _ => 0,
        }
    }
    pub fn pan(self, c: Car) -> i32 {
        match self {
            Self::Hood | Self::Cabin => -(c.steering * 2),
            _ => 0,
        }
    }
}
impl Canvas {
    fn dial(&mut self, x: i32, y: i32, r: i32, frac: i32, top: i32) {
        for j in -r..=r {
            for i in -r..=r {
                let d = j * j + i * i;
                if d <= r * r && y + j >= top {
                    self.rect(
                        x + i,
                        y + j,
                        1,
                        1,
                        if d >= (r - 1) * (r - 1) {
                            0x87919b
                        } else {
                            0x10121a
                        },
                    );
                }
            }
        }
        for mark in 0..=10 {
            let a = mark as f32 * 0.47 - 2.35;
            self.rect(
                x + ((r - 3) as f32 * a.sin()).round() as i32,
                y - ((r - 3) as f32 * a.cos()).round() as i32,
                1,
                2,
                if mark > 8 { 0xff5030 } else { ICE },
            );
        }
        let a = frac.clamp(0, 100) as f32 * 0.047 - 2.35;
        for n in 0..r - 3 {
            self.rect(
                x + (n as f32 * a.sin()).round() as i32,
                y - (n as f32 * a.cos()).round() as i32,
                2,
                2,
                0xff6820,
            )
        }
        self.rect(x - 1, y - 1, 3, 3, 0xdddfdf);
    }
    pub fn onboard(&mut self, c: Car, y: i32, h: i32, cabin: bool) {
        let bottom = y + h;
        let small = h == 112;
        let size = if small { 18 } else { 31 };
        let hood = bottom - size;
        for n in 0..size {
            let edge = 102 + n * 2;
            self.rect(
                140 - edge,
                hood + n,
                2 * edge,
                1,
                rgb(if n < 2 {
                    0xf74
                } else if n < size / 3 {
                    0xe21
                } else {
                    0xc11
                }),
            );
            for s in [-1, 1] {
                let x = 140 + s * (edge - 17);
                self.rect(x - 3, hood + n, 4, 1, 0xff6530);
                self.rect(x + 2, hood + n, 2, 1, 0x8a1111);
            }
        }
        self.rect(137, hood + 3, 7, 4, 0xffd030);
        self.rect(139, hood + 4, 3, 2, 0x25602b);
        if !cabin {
            return;
        }
        let height = if small { 29 } else { 50 };
        let dash = bottom - height;
        for row in 8..h - height {
            let edge = (17 - 19 * (row - 8) / (h - height - 8)).max(0);
            self.rect(0, y + row, edge, 1, 0x171526);
            self.rect(280 - edge, y + row, edge, 1, 0x171526);
        }
        self.rect(0, dash, 320, height, 0x14151d);
        self.rect(0, dash, 279, 3, 0x514b49);
        self.rect(0, dash + 4, 279, 2, 0x292739);
        let r = if small { 10 } else { 17 };
        let cy = dash + height / 2 + 2;
        for x in [15, 221] {
            for k in 0..4 {
                self.rect(x, cy - 7 + k * 4, 42, 2, 0x41404a);
            }
        }
        self.dial(117, cy, r, c.speed * 100 / 230, y);
        self.dial(
            163,
            cy,
            r,
            c.speed * 100 / super::gear_limit(c.gear as u16) as i32,
            y,
        );
        self.text(137, cy - 4, &c.gear.to_string(), 1, SUN);
        let wheel = if small { 41 } else { 56 };
        let wx = 140 + c.steering * 3;
        for dx in -wheel..=wheel {
            let py = bottom + wheel - height - 3 - ((wheel * wheel - dx * dx) as f32).sqrt() as i32;
            if py < bottom {
                self.rect(
                    140 + dx,
                    py,
                    1,
                    5.min(bottom - py),
                    if (140 + dx - wx).abs() < 2 {
                        0xffb720
                    } else {
                        0x05060b
                    },
                );
            }
        }
    }
    pub(super) fn chase(
        &mut self,
        c: Car,
        driver: usize,
        y: i32,
        _h: i32,
        high: bool,
        proj: &super::passing::Traffic,
    ) {
        let yaw = proj.yaw(c, true);
        let frame = super::rear::Pose::traffic(yaw, high as usize, proj.height);
        let bottom = y + 8 + proj.bottom;
        #[cfg(test)]
        {
            let mut observed = proj.observe(driver, yaw, c.steering != 0, _h);
            observed.label = "player";
            self.observations.push(observed);
        }
        self.traffic(
            &frame,
            driver,
            c.braking,
            proj.x,
            bottom,
            y + 8,
            proj.height,
        );
    }
}
