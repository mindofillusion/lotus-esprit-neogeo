//! Small, deterministic alternatives for a fixed-depth traffic renderer.
//! The caller owns the per-scanline budget and keeps the existing z order.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Quality {
    Full,
    Compact,
    Hidden,
}

#[derive(Clone, Copy)]
pub struct Horizon {
    /// Indices increase as vehicles get smaller.
    pub smallest: u16,
    /// Number of projected vehicles needed before thinning the horizon.
    pub crowded: u16,
    /// Always keep at least this many leading strips in the list.
    pub retain: u16,
}
impl Horizon {
    #[inline(always)]
    pub fn skip(self, class: u16, count: u16, used: u16, human: bool) -> bool {
        !human && used >= self.retain && class >= self.smallest && count >= self.crowded
    }
    /// Hot-path predicate for a list represented by an exclusive end offset.
    /// The caller has already checked the class domain and the protected prefix.
    #[inline(always)]
    pub fn dense_tail<const BASE: u16, const STRIDE: u16>(self, class: u16, end: u16) -> bool {
        let start = u32::from(BASE) + u32::from(STRIDE) * u32::from(self.crowded);
        STRIDE != 0 && class >= self.smallest && u32::from(end) >= start
    }
}

#[derive(Clone, Copy)]
pub struct Alternate {
    pub class: u16,
    pub reserve: u16,
}
impl Alternate {
    /// A positive check requires the caller to supply the alternate tiles.
    #[inline(always)]
    pub fn compact(self, class: u16, slack: u16) -> bool {
        class == self.class && slack <= self.reserve
    }
    #[inline(always)]
    pub fn choose(self, class: u16, first: u16, last_start: u16, available: bool) -> Quality {
        let Some(slack) = last_start.checked_sub(first) else {
            return Quality::Hidden;
        };
        if available && self.compact(class, slack) {
            Quality::Compact
        } else {
            Quality::Full
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn edges() {
        let a = Alternate {
            class: 7,
            reserve: 4,
        };
        assert_eq!(a.choose(7, 100, 99, true), Quality::Hidden);
        assert_eq!(a.choose(7, 100, 104, true), Quality::Compact);
        assert_eq!(a.choose(7, 100, 105, true), Quality::Full);
        assert_eq!(a.choose(7, 100, 104, false), Quality::Full);
        assert_eq!(a.choose(6, 100, 104, true), Quality::Full);
    }
    #[test]
    fn records() {
        let h = Horizon {
            smallest: 65,
            crowded: 17,
            retain: 1,
        };
        for n in 0..=19 {
            for c in 36..=69 {
                assert_eq!(
                    h.dense_tail::<0x540, 6>(c, 0x540 + 6 * n),
                    h.skip(c, n, 1, false)
                );
                assert!(!h.skip(c, n, 0, false));
                assert!(!h.skip(c, n, 8, true));
            }
        }
        assert!(!h.dense_tail::<65535, 6>(65, 65535));
        assert!(!h.dense_tail::<0, 0>(65, 65535));
    }
}
/// First row whose occupied strips exceed the remaining ceiling. A result of
/// N means the entire group fits. The caller computes 96 minus its width.
#[inline(always)]
pub fn first_conflict<const N: usize>(load: &[u16; N], ceiling: u16) -> usize {
    for (i, &used) in load.iter().enumerate() {
        if used > ceiling {
            return i;
        }
    }
    N
}
#[test]
fn first_row() {
    assert_eq!(first_conflict(&[0, 90, 91, 92], 90), 2);
    assert_eq!(first_conflict(&[96, 96], 96), 2);
    assert_eq!(first_conflict(&[65535, 0], 96), 0);
    assert_eq!(first_conflict(&[], 0), 0);
}
