//! One update per vertical blank. The Z80 slews between targets on timer B.
//! 16 stops both engines, 17 parks one. Bit 7 selects the second driver.
pub const STOP: u8 = 16;
pub const PARK: u8 = 17;
pub const IDLE: u8 = 18;
pub const LOAD: u8 = 55;
pub const BLIP: u8 = 15;

// Esprit Turbo SE. The quoted speeds at 7,000 rpm already include
// each ratio and the final drive. Never multiply by the ratios twice.
const KPH_AT_7000: [u32; 5] = [70, 115, 170, 228, 287];
const IDLE_RPM: u32 = 1080;
const STEPS: u32 = (LOAD - 1) as u32;

const fn gear(v: usize) -> usize {
    if v < 66 {
        0
    } else if v < 104 {
        1
    } else if v < 142 {
        2
    } else if v < 180 {
        3
    } else {
        4
    }
}

const fn rpm(v: usize, g: usize) -> u32 {
    let end = KPH_AT_7000[g];
    let value = (7000 * v as u32 + end / 2) / end;
    if value < IDLE_RPM {
        IDLE_RPM
    } else {
        value
    }
}

const CURVE: &[(i32, i32)] = &[
    (1000, 88),
    (1500, 170),
    (2000, 232),
    (2500, 288),
    (3000, 327),
    (3500, 349),
    (3900, 354),
    (4500, 350),
    (5000, 342),
    (5500, 331),
    (6000, 312),
    (6250, 300),
    (6500, 289),
    (6750, 278),
    (7000, 264),
];

pub const fn torque(rpm: i32) -> i32 {
    let mut i = 1;
    while i < CURVE.len() {
        let (a, low) = CURVE[i - 1];
        let (b, high) = CURVE[i];
        if rpm <= b {
            return (low * (b - rpm) + high * (rpm - a) + (b - a) / 2) / (b - a);
        }
        i += 1;
    }
    panic!("outside the engine range")
}

// The engine and the YM2610 use the same torque interpolation. The graph
// describes one engine: power limits wheel force, it is not a second boost.
pub const fn power_tenths(rpm: i32) -> i32 {
    (torque(rpm) * rpm + 477) / 955
}

const RATIOS: [i32; 5] = [336, 205, 138, 103, 82];
const MASS_KG: i32 = 1305;
const GRIP_N: i32 = 8200;
const EFFICIENCY: i32 = 88;

// The clutch slips during launch, until engine and transmission agree.
const fn loaded_rpm(v: usize, g: usize) -> u32 {
    let n = rpm(v, g);
    let slip = 1700 + 37 * v as u32;
    if v < 27 && n < slip {
        slip
    } else {
        n
    }
}

const fn wheel_force(v: usize) -> i32 {
    let g = gear(v);
    let n = loaded_rpm(v, g) as i32;
    // At 7000 rpm and 70 km/h, omega / v = 37.70 radians/metre in first.
    // Scale by ratio relative to first. Use i64 for offline products only.
    let drive =
        (torque(n) as i64 * RATIOS[g] as i64 * 3770 * EFFICIENCY as i64 / (336 * 100 * 100)) as i32;
    let available = if v == 0 {
        drive
    } else {
        power_tenths(n) * 360 * EFFICIENCY / (v as i32 * 100)
    };
    let force = if drive < available { drive } else { available };
    if force > GRIP_N {
        GRIP_N
    } else {
        force
    }
}

// Signed change in 1/256 km/h per 50 Hz tick, rounded to nearest.
const fn delta(newtons: i32) -> i16 {
    ((newtons * 36 * 256 + MASS_KG * 250) / (MASS_KG * 500)) as i16
}

pub const BRAKE: i16 = -166; // approximately 9 m/s² plus road load
pub const GRASS: i16 = -86;
pub static ACCEL: [i16; 231] = acceleration(true);
pub static COAST: [i16; 231] = acceleration(false);
const fn acceleration(power: bool) -> [i16; 231] {
    let mut table = [0; 231];
    let mut i = 0;
    while i <= 230 {
        let v = i as i32;
        let losses = 186 + (305 * v * v + 5000) / 10000;
        table[i] = if power {
            delta(wheel_force(i) - losses)
        } else {
            -delta(losses + 340 + (250 / (1 + gear(i) as i32)))
        };
        i += 1;
    }
    table
}

// One packed word per speed. Gear and bar count in the upper byte,
// rpm step (0..54). No division in the time-critical MC68000 path.
pub static DIAL: [u16; 231] = dial(false);
pub static LAUNCH: [u16; 231] = dial(true);
const fn dial(loaded: bool) -> [u16; 231] {
    let mut t = [0; 231];
    let mut v = 0;
    while v <= 230 {
        let g = gear(v);
        let n = if loaded { loaded_rpm(v, g) } else { rpm(v, g) };
        let range = 7000 - IDLE_RPM;
        let step = ((n - IDLE_RPM) * STEPS + range / 2) / range;
        let bars = (n + 350) / 700;
        t[v] = ((g as u16 + 1) << 12) | ((bars as u16) << 8) | step as u16;
        v += 1;
    }
    t
}

#[inline(always)]
pub unsafe fn instrument(speed: i16, gas: bool) -> u16 {
    let index = speed as usize;
    if gas {
        *LAUNCH.get_unchecked(index)
    } else {
        *DIAL.get_unchecked(index)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn force_and_time() {
        let mut speed = 0;
        let mut ticks = 0;
        for target in [66, 100, 104, 142, 180, 200, 230] {
            while speed < target * 256 {
                speed += ACCEL[speed / 256] as usize;
                ticks += 1;
                assert!(ticks < 2000);
            }
            println!("{target} km/h at {} ticks", ticks);
            if target == 100 {
                assert!((247..=253).contains(&ticks));
            }
        }
        for i in 0..=230 {
            assert!(ACCEL[i] > 0 && COAST[i] < 0);
            assert!(wheel_force(i) <= GRIP_N);
            assert!(
                wheel_force(i) * i as i32 * 100
                    <= 360 * EFFICIENCY * power_tenths(loaded_rpm(i, gear(i)) as i32)
            );
            assert_eq!(unsafe { instrument(i as i16, true) }, LAUNCH[i]);
        }
        assert!(ACCEL[66] < ACCEL[65]);
        assert!(ACCEL[180] < ACCEL[179]);
    }
    #[test]
    fn bounded_commands_and_upshifts() {
        assert_eq!(rpm(0, 0), IDLE_RPM);
        assert_eq!(rpm(230, 4), 5610);
        for v in 1..=230 {
            let step = DIAL[v] & 255;
            assert_eq!(step < (DIAL[v - 1] & 255), [66, 104, 142, 180].contains(&v));
            assert!(step < LOAD as u16);
            let approx = IDLE_RPM + step as u32 * (7000 - IDLE_RPM) / STEPS;
            assert!(approx.abs_diff(rpm(v, gear(v))) <= 56);
        }
        assert_eq!(IDLE + LOAD * 2 - 1, 127);
        assert!(STOP < PARK && PARK < IDLE && BLIP < LOAD);
    }
    #[test]
    fn se_gearing() {
        for (g, ratio) in RATIOS.map(|v| v as u32).into_iter().enumerate() {
            let end = KPH_AT_7000[g];
            assert_eq!(rpm(end as usize, g), 7000);
            assert!((end * ratio).abs_diff(23520) < 100);
        }
    }
}
