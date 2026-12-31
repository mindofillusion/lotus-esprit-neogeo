//! Offline controls for the Lotus SE sound driver. The torque samples are
//! approximations read from the supplied Automobile-Catalog / ProfessCars
//! graph. The synthesizer mappings below are artistic choices, not boost
//! pressure measurements. No waveform is generated.
use std::path::Path;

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

fn torque(rpm: i32) -> i32 {
    for pair in CURVE.windows(2) {
        let [(a, low), (b, high)] = [pair[0], pair[1]];
        if rpm <= b {
            return (low * (b - rpm) + high * (rpm - a) + (b - a) / 2) / (b - a);
        }
    }
    unreachable!("outside the engine range")
}

fn controls(rpm: i32) -> [u8; 2] {
    let nm = torque(rpm);
    // Shaft power in tenths of a kW. 197 kW at 6500 rpm on the SE.
    let power = (nm * rpm + 477) / 955;
    // Drive turbine speed by power under load; trim the exhaust carriers
    // around peak torque, in 0.75 dB steps. The Z80 adds its own inertia.
    let turbine = (((power - 600) * 130 + 685) / 1370).clamp(0, 130);
    let loss = (354 - nm + 11) / 23;
    [turbine as u8, loss as u8]
}

pub fn export(out: &Path) {
    // One control pair per intermediate Z80 rev step, from idle to 7000.
    let table: Vec<_> = (0..=216)
        .flat_map(|i| controls(1080 + (5920 * i + 108) / 216))
        .collect();
    std::fs::write(out.join("motor.bin"), table).unwrap();
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn torque_and_power_peaks_are_distinct() {
        assert_eq!(torque(3900), 354);
        assert_eq!((torque(6500) * 6500 + 4775) / 9550, 197);
        assert_eq!(controls(1080)[0], 0);
        assert_eq!(controls(3900)[1], 0);
        assert_eq!(controls(6500)[0], 130);
        assert!(controls(3900)[0] < controls(6500)[0]);
        assert!(controls(7000)[0] < controls(6500)[0]);
        for rpm in 1080..=7000 {
            let [spool, loss] = controls(rpm);
            assert!(spool <= 130 && loss <= 12);
            assert!(torque(rpm) <= 354);
        }
    }
}
