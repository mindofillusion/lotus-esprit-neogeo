//! Offline course data. Offsets and palette words are big endian.
pub const LAP: i32 = 120000;
pub struct Course {
    pub theme: usize,
    pub colors: [usize; 8],
    segments: &'static [u8],
}

fn word(bytes: &[u8], pos: usize) -> usize {
    u16::from_be_bytes([bytes[pos], bytes[pos + 1]]) as usize
}
pub fn course_data(index: u8) -> Course {
    let bytes = include_bytes!("../data/courses.bin");
    let i = index as usize * 2;
    let a = &bytes[68 + word(bytes, i)..68 + word(bytes, i + 2)];
    let segments = a[18..].chunks_exact(2);
    assert!(segments.len() > 0 && segments.remainder().is_empty());
    Course {
        theme: word(a, 0),
        colors: core::array::from_fn(|k| word(a, 2 + k * 2)),
        segments: &a[18..],
    }
}
impl Course {
    pub fn raw_segments(&self) -> &[u8] {
        self.segments
    }
    fn segment(&self, z: i32) -> (usize, usize) {
        let t = z.rem_euclid(LAP) as usize * self.count();
        (t / LAP as usize, t % LAP as usize)
    }
    fn count(&self) -> usize {
        self.segments.len() / 2
    }
    pub fn slope(&self, z: i32) -> i8 {
        self.segments[2 * self.segment(z).0 + 1] as i8
    }
    pub fn bend(&self, z: i32) -> i32 {
        let (j, f) = self.segment(z);
        let k = |i: usize| self.segments[2 * (i % self.count())] as i8 as i32;
        // Track offsets are subtracted from screen X. Positive input turns right.
        -(k(j) * (LAP - f as i32) + k(j + 1) * f as i32) * 5 / LAP
    }
}
