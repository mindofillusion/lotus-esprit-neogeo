//! Stable sprite allocation. Layer first, then projected ground contact, then insertion order.
//! All strips belonging to the same object stay adjacent. Transparent pixels do not occlude.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Group {
    pub layer: i16,
    pub ground: i16,
    pub columns: u16,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Placement {
    pub first: u16,
    pub columns: u16,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OrderError {
    NoSpace,
    InvalidRange,
}

/// Return the starting hardware sprite of each group. The region is half-open.
/// Setting columns to zero excludes an object, without changing its logical ID.
/// Use the same allocation for the tiles, scale and both positions.
pub fn allocate<const N: usize>(
    groups: &[Group; N],
    first: u16,
    end: u16,
) -> Result<[Option<Placement>; N], OrderError> {
    if first == 0 || end > 382 || end < first {
        return Err(OrderError::InvalidRange);
    }
    let mut left = end - first;
    for g in groups {
        left = left.checked_sub(g.columns).ok_or(OrderError::NoSpace)?;
    }
    let mut starts = [first; N];
    for i in 0..N {
        for j in i + 1..N {
            let (back, front) =
                if (groups[i].layer, groups[i].ground) > (groups[j].layer, groups[j].ground) {
                    (j, i)
                } else {
                    (i, j)
                };
            starts[front] += groups[back].columns;
        }
    }
    Ok(core::array::from_fn(|i| {
        (groups[i].columns != 0).then_some(Placement {
            first: starts[i],
            columns: groups[i].columns,
        })
    }))
}

/// Clip integer screen bounds before the hardware wraps X and Y. Keep partially visible strips.
pub fn visible(x: i16, y: i16, width: u16, height: u16) -> bool {
    width != 0
        && height != 0
        && x < 320
        && y < 224
        && i32::from(x) + i32::from(width) > 0
        && i32::from(y) + i32::from(height) > 0
}

/// Admit a whole group or none. Call in gameplay importance order before allocating.
/// Pass the residual budget after fixed layers. A zero-height span is rejected.
pub struct Lines<const H: usize> {
    left: [u16; H],
}
impl<const H: usize> Lines<H> {
    pub const fn new(budget: u16) -> Self {
        Self { left: [budget; H] }
    }
    pub fn reserve(&mut self, top: i16, height: u16, columns: u16) -> bool {
        let start = top.max(0) as usize;
        let end = ((i32::from(top) + i32::from(height)).max(0) as usize).min(H);
        if start >= end || columns == 0 || self.left[start..end].iter().any(|&v| v < columns) {
            return false;
        }
        for v in &mut self.left[start..end] {
            *v -= columns;
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn g(ground: i16, columns: u16) -> Group {
        Group {
            ground,
            columns,
            layer: 0,
        }
    }
    #[test]
    fn stable_and_atomic() {
        let groups = [
            g(204, 12),
            g(99, 4),
            g(99, 10),
            g(-30, 0),
            Group {
                layer: 1,
                ..g(0, 2)
            },
        ];
        assert_eq!(
            allocate(&groups, 55, 83)
                .unwrap()
                .map(|x| x.map(|p| p.first)),
            [Some(69), Some(55), Some(59), None, Some(81)]
        );
        assert_eq!(allocate(&groups, 55, 82), Err(OrderError::NoSpace));
        assert_eq!(allocate(&groups, 0, 83), Err(OrderError::InvalidRange));
    }
    #[test]
    fn clip() {
        assert!(visible(-15, 223, 16, 1));
        assert!(!visible(-16, 0, 16, 2));
        assert!(!visible(320, 0, 1, 1));
        assert!(!visible(0, 224, 1, 1));
        assert!(!visible(0, 0, 0, 2));
    }
    #[test]
    fn admit() {
        let mut lines = Lines::<224>::new(16);
        assert!(lines.reserve(180, 48, 12));
        assert!(!lines.reserve(170, 20, 6));
        assert!(lines.reserve(170, 10, 16));
        assert!(lines.reserve(180, 50, 4));
        assert!(!lines.reserve(180, 50, 1));
        assert!(!lines.reserve(-10, 10, 3));
    }
    #[test]
    fn permutations() {
        for i in 0..729 {
            let groups: [Group; 6] =
                core::array::from_fn(|j| g((i / 3usize.pow(j as u32) % 3) as i16, j as u16 + 1));
            let placements = allocate(&groups, 1, 22).unwrap();
            let mut order = [0, 1, 2, 3, 4, 5];
            order.sort_unstable_by_key(|&j| (groups[j].ground, j));
            let mut cursor = 1;
            for j in order {
                let p = placements[j].unwrap();
                assert_eq!(p.first, cursor);
                cursor += p.columns;
            }
            assert_eq!(cursor, 22);
        }
    }
}
impl<const H: usize> Lines<H> {
    pub fn after_fixed(fixed: &[u16; H], max: u16) -> Self {
        Self {
            left: fixed.map(|n| max.saturating_sub(n)),
        }
    }
    /// Hardware Y is nine bits. Check both spans before consuming any slots.
    pub fn reserve_wrapped(&mut self, top: i16, height: u16, columns: u16) -> bool {
        if H > 512 || height == 0 || columns == 0 {
            return false;
        }
        let start = (top as usize) & 511;
        let end = start + usize::from(height.min(512));
        let tail = start.min(H)..end.min(H);
        let head = 0..end.saturating_sub(512).min(H);
        if tail.is_empty() && head.is_empty() {
            return false;
        }
        let indices = tail.chain(head);
        if indices.clone().any(|i| self.left[i] < columns) {
            return false;
        }
        for i in indices {
            self.left[i] -= columns
        }
        true
    }
}
