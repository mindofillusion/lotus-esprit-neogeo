//! Decode course records for the cartridge tables.
pub const LAP: i32 = 120000;
pub fn scene_offset(index: u16) -> u16 {
    index.wrapping_mul(12).wrapping_add(164)
}
pub fn bank(index: usize) -> &'static [u8] {
    let bytes = include_bytes!("../data/graphics.bin");
    let start = u32::from_le_bytes(bytes[index * 4..index * 4 + 4].try_into().unwrap()) as usize;
    assert!(start > 0);
    &bytes[start..]
}
pub fn word(d: &[u8], p: usize) -> usize {
    u16::from_be_bytes([d[p], d[p + 1]]) as usize
}
pub fn segment(course: u8, z: i32) -> (usize, usize) {
    let a = bank(course as usize);
    let n = word(a, 0);
    let t = z.rem_euclid(LAP) as usize * n;
    (t / LAP as usize, t % LAP as usize)
}
pub fn bend(course: u8, z: i32) -> i32 {
    let a = bank(course as usize);
    let (j, f) = segment(course, z);
    let k = |i: usize| a[scene_offset((i % word(a, 0)) as u16) as usize] as i8 as i32;
    // Track offsets are subtracted from screen X. Positive input turns right.
    -(k(j) * (LAP - f as i32) + k(j + 1) * f as i32) * 5 / LAP
}
