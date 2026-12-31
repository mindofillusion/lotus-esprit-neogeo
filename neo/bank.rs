//! Declare the two vehicle banks using the same IRSP builder as Venturi.
use ir68_2d::assets::SpriteBank;
use std::fs;
include!("tiles.rs");
#[cfg(kit_tile_pages)]
use ir68_2d::assets::tile_pages;
mod pages;
#[cfg(not(kit_tile_pages))]
mod tile_pages;
fn main() {
    if std::env::args().nth(1).as_deref() == Some("pages") {
        return pages::build();
    }
    // Use the portal library offline so the target needs no division.
    let mut offsets = Vec::new();
    for x in 0..960 {
        offsets.extend(
            ir68_2d::parallax(x, 960, 320, 320, false)
                .unwrap()
                .to_be_bytes(),
        );
    }
    fs::write("sky.bin", offsets).unwrap();

    let source = fs::read("c1.bin").unwrap();
    let mut sprites = SpriteBank::new(CARS).unwrap();
    let cars = &source[CARS as usize * 128..TREES as usize * 128];
    let anchors = fs::read("anchors.bin").unwrap();
    assert_eq!(anchors.len(), 1428);
    for (i, pose) in cars.chunks_exact(21 * 128).enumerate() {
        let centre = anchors.get(i).copied().unwrap_or(56);
        sprites.push(pose, 3, [centre as _, 44], &[0; 21]).unwrap();
    }
    assert_eq!(TREES - CARS, 1428 * 21);
    assert_eq!(sprites.count(), 1428);
    fs::write("cart.sprites", sprites.bytes()).unwrap();
}
