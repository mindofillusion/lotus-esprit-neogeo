//! Lay out the physical C bank after IR68's sprite pass.
use super::tile_pages::{pack, PAGE, TILE};
use super::*;
fn append(bank: &mut Vec<u8>, source: &[u8], size: usize, page: u16, name: &str) {
    let base = bank.len() / TILE;
    let packed = pack(source, size, base).expect("IR68 tile page too small");
    assert_eq!(packed.attribute, page << 4);
    // Verify every reference against the uncompressed stream before linking.
    for (block, word) in source
        .chunks_exact(size * TILE)
        .zip(packed.words.chunks_exact(2))
    {
        let offset = (u16::from_be_bytes([word[0], word[1]]) as usize - base % PAGE) * TILE;
        assert_eq!(block, &packed.planes[offset..offset + size * TILE]);
    }
    assert_eq!(packed.words.len(), source.len() / (size * TILE) * 2);
    println!(
        "{}: {} -> {} bytes + {} P",
        name,
        source.len(),
        packed.planes.len(),
        packed.words.len()
    );
    fs::write(format!("{name}.bin"), packed.words).unwrap();
    bank.extend(packed.planes);
}

pub fn build() {
    let src = fs::read("direct.bin").unwrap();
    let saved = fs::read("c1.bin").unwrap().len() - src.len();
    let offset = |id: u32| id as usize * TILE - saved;
    let mut c = src[..offset(SKIES)].to_vec();
    let mut sky = Vec::new();
    let mut ridge = Vec::new();
    for scene in src[offset(SKIES)..offset(ASPHALT)].chunks_exact(440 * TILE) {
        sky.extend_from_slice(&scene[..280 * TILE]);
        ridge.extend_from_slice(&scene[280 * TILE..]);
    }
    assert_eq!(ridge.len(), 33 * 160 * TILE);
    append(&mut c, &sky, 280, 0, "sky_ids");
    let mountains = c.len() / TILE;
    c.extend(ridge);
    append(
        &mut c,
        &src[offset(ASPHALT)..offset(SPLIT)],
        1,
        0,
        "road_high",
    );
    let lamps = c.len() / TILE;
    c.extend_from_slice(&src[offset(BEAMS)..offset(DASH_LIGHTS)]);
    assert!(c.len() <= PAGE * TILE);
    let gap = PAGE * TILE - c.len();
    c.resize(PAGE * TILE, 0);
    append(&mut c, &src[offset(SPLIT)..offset(BEAMS)], 1, 1, "road_low");
    append(&mut c, &src[offset(DASH_LIGHTS)..], 1, 1, "road_light");
    assert!(c.len() <= 2 * PAGE * TILE);
    println!("C {} bytes including {} alignment", c.len(), gap);
    fs::write("video.bin", c).unwrap();
    fs::write(
        "layout.rs",
        format!(
            "const SAVED:u32={};\nconst RIDGES:u32={mountains};\nconst LAMPS:u32={lamps};\n",
            saved / TILE
        ),
    )
    .unwrap();
}
