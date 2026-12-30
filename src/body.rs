//! Trapezoids on the road, independent of the viewpoint. A car extends
//! from z (rear bumper) to z + LENGTH (nose). Steering moves the rear
//! centre by -s and the nose by 3s. The front is 12 units narrower.
pub const LENGTH: i16 = 48;
pub const TAPER: i16 = 6;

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
