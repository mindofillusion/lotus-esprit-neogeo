//! Trapezoids on the road, independent of the viewpoint. A car extends
//! from z (rear bumper) to z + LENGTH (nose). Steering moves the rear
//! centre by -s and the nose by 3s. The front is 12 units narrower.
pub const LENGTH: i16 = 48;
pub const TAPER: i16 = 6;

// At d=128 the projection is 1:1. The outside of the rumble strip
// coincides with the edge of a straight car at the grass threshold.
pub const WIDTH: i16 = 72;
pub const EDGE: i16 = 144;
pub const ON_ROAD: i16 = EDGE - WIDTH / 2;
#[cfg(not(target_arch = "m68k"))]
pub fn road_half_width(d: i32) -> i32 {
    (d * EDGE as i32 + 64) >> 7
}

// Lateral displacement of the centre line across dz slices. The fixed
// point reciprocal rounds s * dz / 12 to within half a road unit.
#[inline(always)]
const fn drift(s: i16, dz: i16) -> i16 {
    (s * dz * 43 + 256) >> 9
}

// Minimum clearance for a car to the RIGHT of another. gap is the
// left car's z minus the right car's z, strictly within a car length.
// Each edge is linear, so its most restrictive point must be at one
// of the two ends of the common longitudinal interval.
#[inline(always)]
pub const fn clearance(gap: i16, right: i16, left: i16, width: i16) -> i16 {
    let dz = gap.abs();
    let (near, far) = if gap >= 0 {
        (right, left)
    } else {
        (-left, -right)
    };
    let diff = right - left;
    let taper = (dz + 4) >> 3;
    let back = width - taper + diff - drift(near, dz);
    let front = width - 2 * TAPER + taper - 3 * diff - drift(far, dz);
    if back > front {
        back
    } else {
        front
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn verges_match_tyre_contact() {
        assert_eq!(road_half_width(0),0);
        assert_eq!(road_half_width(1),1);
        assert_eq!(road_half_width(128), 144);
        for x in [-ON_ROAD, ON_ROAD] {
            assert_eq!(x.abs() + WIDTH / 2, EDGE);
            for depth in [40, 124] {
                for y in 2..=depth {
                    let d = (y * 128 + depth / 2) / depth;
                    if d >= 6 {
                        let edge = road_half_width(d);
                        let outer = (x.abs() + WIDTH / 2) as i32 * d;
                        assert!((edge * 128 - outer).abs() <= 64);
                    }
                }
            }
        }
    }
    #[test]
    fn trapezoid_matches_all_sections() {
        for a in -4..=4 {
            for b in -4..=4 {
                for gap in 1 - LENGTH..LENGTH {
                    // Independent scan of every common section, in twelfths.
                    let mut expected = 0;
                    for z in gap.max(0)..=LENGTH + gap.min(0) {
                        let rear = 12 * 72 - 12 * (b - a);
                        let widths = (2 * z - gap) * 3 / 2;
                        expected = expected.max(rear - widths + b * (z - gap) - a * z);
                    }
                    assert!((clearance(gap, a, b, 72) * 12 - expected).abs() <= 12);
                    assert_eq!(clearance(gap, a, b, 72), clearance(-gap, -b, -a, 72));
                }
            }
        }
    }
    #[test]
    fn converging_noses_and_taper() {
        assert_eq!(clearance(0, 0, 0, 72), 72);
        assert_eq!(clearance(47, 0, 0, 72), 66);
        assert!(clearance(0, -4, 4, 72) > 72);
        assert!(clearance(40, -4, 0, 72) > clearance(40, 4, 0, 72));
    }
}
