//! Scanline admission. Independent objects may overlap vertically after Y wrap.
#[derive(Clone, Copy, Default)]
#[repr(C)]
pub struct Span {
    pub top: u16,
    pub rows: u16,
    pub strips: u16,
}
impl Span {
    #[inline(always)]
    pub fn covers(&self, line: u16) -> bool {
        line.wrapping_sub(self.top) & 511 < self.rows
    }
}
/// Four objects, projected into hardware coordinates. The sum fits in a word.
#[inline(always)]
pub fn load4(objects: &[Span; 4], line: u16) -> u16 {
    let mut load = 0u16;
    for s in objects {
        if s.covers(line) {
            load = load.wrapping_add(s.strips)
        }
    }
    load
}
pub struct Budget {
    used: [u16; 512],
}
impl Budget {
    pub fn from_fixed(used: [u16; 512]) -> Self {
        Self { used }
    }
    pub fn try_add(&mut self, s: Span) -> bool {
        if s.rows == 0 || s.strips == 0 || s.strips > 96 {
            return false;
        }
        let id = |i: u16| usize::from(s.top.wrapping_add(i) & 511);
        let extent = 0..s.rows.min(512);
        if extent.clone().any(|i| self.used[id(i)] > 96 - s.strips) {
            return false;
        }
        for i in extent {
            self.used[id(i)] += s.strips
        }
        true
    }
    pub fn load(&self, line: u16) -> u16 {
        self.used[usize::from(line & 511)]
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn atomic() {
        let mut fixed = [0; 512];
        fixed[0] = 95;
        let mut q = Budget::from_fixed(fixed);
        let s = Span {
            top: 510,
            rows: 4,
            strips: 2,
        };
        assert!(!q.try_add(s));
        assert_eq!(q.load(511), 0);
        assert!(q.try_add(Span { strips: 1, ..s }));
        assert_eq!(q.load(512), 96);
        assert!(!q.try_add(s))
    }
    #[test]
    fn all() {
        let mut q = Budget::from_fixed([0; 512]);
        assert!(q.try_add(Span {
            top: 17,
            rows: 1008,
            strips: 96
        }));
        for i in 0..512 {
            assert_eq!(q.load(i), 96)
        }
    }
}
