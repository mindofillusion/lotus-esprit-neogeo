//! Budget a scene before writing any hardware registers. Coordinates here are LSPC rows.
//! Use a shadow of SCB3 for the fixed layers, with the reserved region cleared.
//! In particular the first strip after that region must not be chained to it.
use crate::order::{allocate, Group, Lines, OrderError, Placement};

/// Entry zero is unused. Include off-screen columns, sticky chains and vertical wrap.
/// Returns demand before the 96-column cut. Intended for tooling or static layers.
pub fn demand(scb3: &[u16; 382]) -> [u16; 512] {
    let mut delta = [0i16; 513];
    let (mut top, mut height) = (0, 0);
    for &v in &scb3[1..] {
        if v & 64 == 0 {
            top = 512 - ((v >> 7) as usize);
            top &= 511;
            height = ((v & 63) as usize * 16).min(512);
        }
        let end = top + height;
        delta[top] += 1;
        delta[end.min(512)] -= 1;
        if end > 512 {
            delta[0] += 1;
            delta[end - 512] -= 1;
        }
    }
    let mut sum = 0;
    core::array::from_fn(|i| {
        sum += delta[i];
        sum as u16
    })
}

#[derive(Clone, Copy, Debug)]
pub struct Object {
    pub group: Group,
    pub x: i16,
    pub width: u16,
    /// Top in screen coordinates. Supply the entire hardware span, including transparent rows.
    pub top: i16,
    pub rows: u16,
}

/// Input order sets survival priority, e.g. player then traffic then effects.
/// The placed survivors are sorted by layer, ground contact and input index.
/// fixed[y] is the load of all non-managed strips in this viewport.
/// A clipped object still consumes its full column count if partly visible.
/// Callers must disable all unused slots, and use the same placement for SCB1..4.
pub fn plan<const N: usize, const H: usize>(
    objects: &[Object; N],
    fixed: &[u16; H],
    first: u16,
    end: u16,
) -> Result<[Option<Placement>; N], OrderError> {
    if first == 0 || end > 382 || end < first || H == 0 || H > 512 {
        return Err(OrderError::InvalidRange);
    }
    let mut budget = Lines::after_fixed(fixed, 96);
    let mut slots = end - first;
    let mut groups = objects.map(|o| o.group);
    for (g, o) in groups.iter_mut().zip(objects) {
        let span = o.rows.min(512);
        if o.width == 0
            || o.x >= 320
            || i32::from(o.x) + i32::from(o.width) <= 0
            || slots < g.columns
            || !budget.reserve_wrapped(o.top, span, g.columns)
        {
            g.columns = 0
        } else {
            slots -= g.columns
        }
    }
    allocate(&groups, first, end)
}
#[cfg(test)]
mod tests {
    use super::*;
    fn obj(ground: i16, columns: u16) -> Object {
        Object {
            group: Group {
                ground,
                columns,
                layer: 0,
            },
            top: 12,
            rows: 32,
            x: 2,
            width: 16,
        }
    }
    #[test]
    fn chain_and_wrap() {
        let mut v = [0; 382];
        v[0] = 1;
        v[1] = 64;
        v[2] = (8 << 7) + 1;
        v[3] = 127;
        v[4] = 32;
        let a = demand(&v);
        for (i, n) in a.into_iter().enumerate() {
            assert_eq!(n, if (8..504).contains(&i) { 1 } else { 3 })
        }
    }
    #[test]
    fn priority_and_depth_are_independent() {
        let mut traffic = obj(100, 4);
        traffic.x = -15;
        let mut off = obj(200, 20);
        off.x = -16;
        let set = [off, obj(170, 5), obj(120, 7), traffic, obj(190, 2)];
        let mut fixed = [0; 224];
        fixed[34] = 86;
        let p = plan(&set, &fixed, 8, 26).unwrap();
        assert_eq!(
            p.map(|s| s.map(|v| v.first)),
            [None, Some(12), None, Some(8), None]
        );
        assert!(matches!(
            plan(&set, &fixed, 0, 9),
            Err(OrderError::InvalidRange)
        ));
    }
    #[test]
    fn second_span_failure_does_not_consume_first() {
        let mut a = obj(0, 4);
        a.top = 210;
        a.rows = 320;
        let mut b = obj(0, 4);
        b.top = 210;
        let mut fixed = [92; 224];
        fixed[0] = 93;
        let p = plan(&[a, b], &fixed, 1, 6).unwrap();
        assert_eq!(p[0], None);
        assert_eq!(p[1].unwrap().first, 1)
    }
    #[test]
    fn saturation_and_full_height() {
        let mut a = obj(0, 1);
        a.top = 100;
        a.rows = 512;
        let mut fixed = [0; 224];
        fixed[99] = 120;
        assert_eq!(plan(&[a], &fixed, 1, 3).unwrap(), [None]);
        assert!(plan(&[a], &[95; 224], 1, 3).unwrap()[0].is_some())
    }
}
