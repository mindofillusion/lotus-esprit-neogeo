//! Capacity planning for fixed layers. This reports missing strips without
//! altering the source, clipping a chain, or assuming a strip is disposable.
use crate::priority::{Candidate, Failure, Role};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Reservation<const H: usize> {
    /// Minimal compulsory load on each line, including wrap at line 512.
    pub active: [u16; H],
    /// Required reduction of the fixed layers, per line. A value larger
    /// than the fixed load cannot be solved by simplifying scenery alone.
    pub relief: [u16; H],
    /// Global strip indices still needed, independent of line pressure.
    pub missing_slots: u16,
    /// Number of slots required by the visible protected groups.
    pub slots: u16,
}

impl<const H: usize> Reservation<H> {
    pub fn first_congested(&self) -> Option<usize> {
        self.relief.iter().position(|&n| n != 0)
    }
    pub fn fits(&self) -> bool {
        self.missing_slots == 0 && self.first_congested().is_none()
    }
    pub fn can_fix_with_scenery(&self) -> bool {
        self.missing_slots == 0 && self.active.iter().all(|&n| n <= 96)
    }
}

/// Compute a lower bound before the fixed scene is committed. Pass Player
/// for all human views, or Hazard to cover humans and dangers together.
/// Covers visible portions only. The caller must re-run the scheduler after
/// changing the fixed scene. Actual groups can occupy multiple adjacent lines.
pub fn minimum<const H: usize>(
    objects: &[Candidate],
    fixed: &[u16; H],
    available: u16,
    floor: Role,
) -> Result<Reservation<H>, Failure> {
    if H == 0
        || H > 512
        || available > 381
        || fixed.iter().any(|&v| v > 381)
        || !matches!(floor, Role::Player | Role::Hazard)
    {
        return Err(Failure::InvalidPool);
    }
    let mut active = [0u16; H];
    let mut slots = 0u16;
    for (i, c) in objects.iter().enumerate() {
        if c.columns == 0 || c.rows == 0 || c.compact >= c.columns {
            return Err(Failure::InvalidGroup);
        }
        if objects[..i].iter().any(|d| d.id == c.id) {
            return Err(Failure::DuplicateId);
        }
        if c.role < floor {
            continue;
        }
        let width = if c.compact != 0 { c.compact } else { c.columns };
        let mut visible = false;
        for dy in 0..c.rows.min(512) {
            let line = (c.top.wrapping_add(dy as i16) as usize) & 511;
            if line >= H {
                continue;
            }
            visible = true;
            active[line] = active[line]
                .checked_add(width)
                .ok_or(Failure::InvalidGroup)?;
        }
        if visible {
            slots = slots.checked_add(width).ok_or(Failure::InvalidGroup)?;
        }
    }
    let relief = core::array::from_fn(|i| {
        (u32::from(fixed[i]) + u32::from(active[i]))
            .saturating_sub(96)
            .min(65535) as u16
    });
    Ok(Reservation {
        active,
        relief,
        missing_slots: slots.saturating_sub(available),
        slots,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    fn actor(id: u16, top: i16, role: Role) -> Candidate {
        Candidate {
            id,
            role,
            top,
            rows: 4,
            columns: 8,
            compact: 2,
            ground: 0,
            layer: 0,
            retained: false,
            urgency: 0,
        }
    }
    #[test]
    fn report_wrap_and_existing_overflow() {
        let a = actor(0, -2, Role::Player);
        let b = actor(1, 1, Role::Hazard);
        let c = actor(2, 510, Role::Traffic);
        let fixed = [95, 94, 93, 0, 97];
        let r = minimum(&[a, b, c], &fixed, 4, Role::Hazard).unwrap();
        assert_eq!(r.active, [2, 4, 2, 2, 2]);
        assert_eq!(r.relief, [1, 2, 0, 0, 3]);
        assert_eq!(r.first_congested(), Some(0));
        assert!(r.can_fix_with_scenery());
        let safe = minimum(&[a, b, c], &[94, 92, 93, 0, 94], 4, Role::Hazard).unwrap();
        assert!(safe.fits());
    }
    #[test]
    fn slots_and_unavoidable_conflicts() {
        let mut a = actor(1, 0, Role::Player);
        let b = actor(2, 20, Role::Player);
        let r = minimum(&[a, b], &[0; 16], 1, Role::Player).unwrap();
        assert_eq!(r.missing_slots, 1);
        assert!(!r.can_fix_with_scenery());
        a.columns = 97;
        a.compact = 0;
        a.rows = 600;
        let r = minimum(&[a], &[0; 512], 381, Role::Player).unwrap();
        assert!(!r.can_fix_with_scenery());
        assert_eq!(r.relief, [1; 512]);
        assert_eq!(
            minimum(&[a, a], &[0; 16], 1, Role::Player),
            Err(Failure::DuplicateId)
        );
    }
}
