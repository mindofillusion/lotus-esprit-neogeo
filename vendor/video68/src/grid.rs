//! Conservative specializations for the two fixed sprite layouts.
pub const GRID_SIZE: u16 = 19;
pub const LINE_LIMIT: u16 = 96;
pub const CAR_STRIPS: u16 = 10;
/// Worst fixed load in each band includes the sky and track. Overhead signs
/// do not overlap the player in this camera. Reserve every roadside strip.
pub const fn traffic_room(horizon: u16, road: u16, props: u16) -> u16 {
    let fixed = if horizon > road { horizon } else { road };
    LINE_LIMIT.saturating_sub(fixed).saturating_sub(props)
}
pub const TRAFFIC: u16 = traffic_room(21 + 22 + 16, 21 + 22 + 12, 24);

/// Masks in painter order. The closer vehicle takes priority.
/// Bits 0..9 identify nonempty columns of a single group.
pub fn visible_pair(back: u16, front: u16) -> [u16; 2] {
    let mask = (1u16 << CAR_STRIPS) - 1;
    let (back, front) = (back & mask, front & mask);
    if back.count_ones() + front.count_ones() > TRAFFIC as u32 {
        [0, front]
    } else {
        [back, front]
    }
}
#[repr(C)]
#[derive(Default, Clone, Copy, Debug, PartialEq, Eq)]
pub struct Entry {
    pub distance: u16,
    pub lateral: i16,
    pub model: u16,
}
/// Descending distance. An equal incoming key goes before the existing key,
/// so the vehicle submitted first retains foreground priority in Venturi.
pub fn enqueue<const N: usize>(slots: &mut [Entry; N], used: &mut usize, item: Entry) -> bool {
    if *used >= N {
        return false;
    }
    let mut i = *used;
    while i > 0 && slots[i - 1].distance <= item.distance {
        slots[i] = slots[i - 1];
        i -= 1;
    }
    slots[i] = item;
    *used += 1;
    true
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn stable_foreground() {
        let mut list = [Entry::default(); 3];
        let mut len = 0;
        for (model, distance) in [(1, 0), (2, 0), (3, 65535)] {
            assert!(enqueue(
                &mut list,
                &mut len,
                Entry {
                    distance,
                    model,
                    lateral: -100
                }
            ))
        }
        assert_eq!(list.map(|v| v.model), [3, 2, 1]);
        let prev = list;
        assert!(!enqueue(&mut list, &mut len, Entry::default()));
        assert_eq!(prev, list);
        assert_eq!(len, 3)
    }
    #[test]
    fn saturation() {
        assert_eq!(traffic_room(99, 0, 2), 0);
        assert_eq!(TRAFFIC, 13);
        assert_eq!(visible_pair(7, 1023), [7, 1023]);
        assert_eq!(visible_pair(15, 1023), [0, 1023]);
        assert_eq!(visible_pair(1023, 15), [0, 15])
    }
}
