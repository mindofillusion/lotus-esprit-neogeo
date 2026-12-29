//! Selection and drawing have separate orders. A compact representation must be
//! an authored variant with the same vertical span, never a partial tile chain.
use crate::order::{Lines, Placement};

#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[repr(u16)]
pub enum Role {
    Effect,
    Scenery,
    Traffic,
    Hazard,
    Player,
}

#[derive(Copy, Clone)]
pub struct Candidate {
    pub id: u16,
    pub role: Role,
    pub urgency: u16,
    pub retained: bool,
    pub layer: i16,
    pub ground: i16,
    pub top: i16,
    pub rows: u16,
    pub columns: u16,
    pub compact: u16,
}
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub enum Failure {
    InvalidPool,
    InvalidGroup,
    DuplicateId,
}

/// Supply visible groups only. Coordinates are relative to the first budgeted
/// line, modulo 512. The sprite interval [first, end) belongs to this pool.
/// Retention only breaks ties within the same urgency and role.
pub fn schedule<const N: usize, const H: usize>(
    items: &[Candidate; N],
    fixed: &[u16; H],
    first: u16,
    end: u16,
) -> Result<[Option<Placement>; N], Failure> {
    if first == 0 || end > 382 || end < first || H == 0 || H > 512 {
        return Err(Failure::InvalidPool);
    }
    for (i, c) in items.iter().enumerate() {
        if c.columns == 0 || c.rows == 0 || c.compact >= c.columns {
            return Err(Failure::InvalidGroup);
        }
        if items[..i].iter().any(|other| other.id == c.id) {
            return Err(Failure::DuplicateId);
        }
    }
    let mut order: [usize; N] = core::array::from_fn(|i| i);
    order.sort_unstable_by_key(|&i| {
        let c = items[i];
        (core::cmp::Reverse((c.role, c.urgency, c.retained)), c.id)
    });
    let mut space = end - first;
    let mut load = Lines::after_fixed(fixed, 96);
    let mut chosen = [0; N];
    // Keep an entire authored silhouette for players and dangers first.
    // Only then buy extra detail. No provisional placement is exported.
    for i in order {
        let c = items[i];
        if c.role < Role::Hazard {
            continue;
        }
        let min = if c.compact > 0 { c.compact } else { c.columns };
        if min <= space && load.reserve_wrapped(c.top, c.rows, min) {
            chosen[i] = min;
            space -= min;
        }
    }
    for i in order {
        let c = items[i];
        let extra = c.columns - chosen[i];
        if extra > 0 && extra <= space && load.reserve_wrapped(c.top, c.rows, extra) {
            chosen[i] = c.columns;
            space -= extra;
        } else if chosen[i] == 0
            && c.compact > 0
            && c.compact <= space
            && load.reserve_wrapped(c.top, c.rows, c.compact)
        {
            chosen[i] = c.compact;
            space -= c.compact;
        }
    }
    order.sort_unstable_by_key(|&i| (items[i].layer, items[i].ground, items[i].id));
    let mut out = [None; N];
    let mut slot = first;
    for i in order {
        if chosen[i] > 0 {
            out[i] = Some(Placement {
                first: slot,
                columns: chosen[i],
            });
            slot += chosen[i];
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn item(id: u16) -> Candidate {
        Candidate {
            id,
            role: Role::Traffic,
            urgency: 0,
            retained: false,
            ground: 20,
            layer: 1,
            top: 0,
            rows: 18,
            columns: 4,
            compact: 0,
        }
    }
    #[test]
    fn continuity_and_preemption() {
        let a = item(1);
        let mut b = item(2);
        b.retained = true;
        assert!(schedule(&[a, b], &[92; 18], 1, 100).unwrap()[1].is_some());
        let threat = Candidate {
            role: Role::Hazard,
            ..a
        };
        assert!(schedule(&[threat, b], &[92; 18], 1, 100).unwrap()[0].is_some());
    }
    #[test]
    fn stable_ids_and_layers() {
        let player = Candidate {
            role: Role::Player,
            ..item(7)
        };
        let back = Candidate {
            layer: 0,
            ground: 80,
            ..item(3)
        };
        let a = item(2);
        let x = schedule(&[player, back, a], &[60; 18], 1, 13).unwrap();
        let y = schedule(&[a, player, back], &[60; 18], 1, 13).unwrap();
        assert_eq!(x, [y[1], y[2], y[0]]);
        assert_eq!(x.map(|p| p.unwrap().first), [9, 1, 5]);
    }
    #[test]
    fn compact_is_atomic() {
        let a = Candidate {
            compact: 2,
            top: 510,
            rows: 4,
            ..item(8)
        };
        let mut f = [92; 512];
        f[1] = 94;
        let b = Candidate {
            columns: 2,
            top: 510,
            rows: 2,
            ..item(9)
        };
        assert_eq!(
            schedule(&[a, b], &f, 1, 8)
                .unwrap()
                .map(|p| p.unwrap().columns),
            [2, 2]
        );
        assert_eq!(schedule(&[a, a], &f, 1, 8), Err(Failure::DuplicateId));
    }

    #[test]
    fn hazard_before_detail() {
        let player = Candidate {
            columns: 7,
            compact: 4,
            role: Role::Player,
            ..item(0)
        };
        let hazard = Candidate {
            columns: 4,
            compact: 2,
            role: Role::Hazard,
            ..item(1)
        };
        let v = schedule(&[player, hazard], &[89; 16], 1, 30).unwrap();
        assert_eq!(v.map(|p| p.unwrap().columns), [4, 2]);
    }
}
