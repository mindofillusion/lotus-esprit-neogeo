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

// One packed word per speed. Gear and bar count in the upper byte,
// rpm step (0..54). No division in the time-critical MC68000 path.
pub static DIAL: [u16; 231] = {
    let mut t = [0; 231];
    let mut v = 0;
    while v <= 230 {
        let g = gear(v);
        let range = 7000 - IDLE_RPM;
        let step = ((rpm(v, g) - IDLE_RPM) * STEPS + range / 2) / range;
        let bars = (rpm(v, g) + 350) / 700;
        t[v] = ((g as u16 + 1) << 12) | ((bars as u16) << 8) | step as u16;
        v += 1;
    }
    t
};

#[cfg(test)]
mod tests {
    use super::*;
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
        for (g, ratio) in [336, 205, 138, 103, 82].into_iter().enumerate() {
            let end = KPH_AT_7000[g];
            assert_eq!(rpm(end as usize, g), 7000);
            assert!((end * ratio).abs_diff(23520) < 100);
        }
    }
}
