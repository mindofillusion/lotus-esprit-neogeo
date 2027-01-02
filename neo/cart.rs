#![no_std]
// MC68000. The IR68 startup enters ir68_frame after a vertical interrupt.
use core::ptr::{read_volatile as read, write_volatile as write};
include!("tiles.rs");
mod body;
#[cfg(kit_ground_light)]
use ir68_3d::ground_light;
#[cfg(not(kit_ground_light))]
mod ground_light;
#[allow(dead_code)]
mod motor;
mod pal;
static COLORS: &[u8; 8192] = include_bytes!("pal.bin");
static TRACKS: &[u8; 8448] = include_bytes!("track.bin");
static PROFILE: &[u8; 135168] = include_bytes!("profile.bin");
include!("layout.rs");

#[repr(align(2))]
struct Words<const N: usize>([u8; N]);
static COUNTS: &[u8; 1428] = include_bytes!("counts.bin");
static COLUMNS: Words<{ ((TREES - CARS) / 21 * 64) as usize }> =
    Words(*include_bytes!("columns.bin"));
static SKY_IDS: Words<66> = Words(*include_bytes!("sky_ids.bin"));
static HIGH_MAP: Words<{ 816 * 189 * 2 }> = Words(*include_bytes!("road_high.bin"));
static LOW_MAP: Words<{ 816 * 63 * 2 }> = Words(*include_bytes!("road_low.bin"));
static LIGHT_MAP: Words<{ 432 * 42 * 2 }> = Words(*include_bytes!("road_light.bin"));
static PARALLAX: Words<1920> = Words(*include_bytes!("sky.bin"));
const V: *mut u16 = 0x3c0002 as _;
#[inline(always)]
unsafe fn addr(x: u16) {
    write(0x3c0000 as *mut u16, x)
}
#[inline(always)]
unsafe fn put(x: u16) {
    write(V, x)
}
#[inline(always)]
unsafe fn stride(x: u16) {
    write(0x3c0004 as *mut u16, x)
}
static mut FIRST: u16 = 1;
// The two lists have disjoint SCB1 and SCB4 columns. Only change their
// visibility in vertical blank, after every tile in a view is ready.
static mut YLIST: [u16; 188] = [0; 188];
static mut PAGE: u16 = 1;
static mut READY: bool = false;
// Sky and ridge columns stay linked. The road goes between them so that
// the last two rows of the ridge strips can illuminate the tarmac.
unsafe fn hide_view(start: u16) {
    let base = 0x8200 + start;
    addr(base);
    put(0);
    addr(base + 21);
    for _ in 0..5 {
        put(0);
        put(0);
        put(0);
        put(0);
    }
    put(0);
    put(0);
    addr(base + 63);
    for _ in 0..7 {
        put(0);
        put(0);
        put(0);
        put(0);
    }
    put(0);
    put(0);
    put(0);
}
unsafe fn show_view(start: u16, list: *const u16) {
    let base = 0x8200 + start;
    addr(base);
    put(*list);
    addr(base + 21);
    let mut i = 21;
    while i < 41 {
        put(*list.add(i));
        put(*list.add(i + 1));
        put(*list.add(i + 2));
        put(*list.add(i + 3));
        i += 4;
    }
    put(*list.add(41));
    put(*list.add(42));
    addr(base + 63);
    i = 63;
    while i < 91 {
        put(*list.add(i));
        put(*list.add(i + 1));
        put(*list.add(i + 2));
        put(*list.add(i + 3));
        i += 4;
    }
    put(*list.add(91));
    put(*list.add(92));
    put(*list.add(93));
}
unsafe fn present() {
    if !READY {
        return;
    }
    let old = 190 - PAGE;

    let list = core::ptr::addr_of!(YLIST).cast::<u16>();
    if LOTUS.page == 1 {
        // Permanent links were installed in both pages at the start.
        // During blanking only the strip heads and the moving objects change.
        hide_view(old);
        if LOTUS.players == 2 {
            hide_view(old + 94);
        } else {
            addr(0x8200 + old + 94);
            for _ in 0..12 {
                put(0);
            }
        }
        show_view(PAGE, list);
        if LOTUS.players == 2 {
            show_view(PAGE + 94, list.add(94));
        } else {
            addr(0x8200 + PAGE + 94);
            for i in 94..106 {
                put(*list.add(i));
            }
        }
    } else {
        addr(0x8200 + old);
        let mut i = 0;
        while i < 188 {
            put(0);
            i += 1;
        }
        addr(0x8200 + PAGE);
        i = 0;
        while i < 188 {
            put(*list.add(i));
            i += 1;
        }
    }
    PAGE = old;
    READY = false;
}
#[inline(never)]
unsafe fn draw(tile: u32, pal: u16, x: i16, y: i16, w: u16, h: u16) {
    if FIRST + w > 189 {
        return;
    }
    let first = FIRST + PAGE - 1;
    let reflect = pal & 0x8000 != 0;
    let attribute = (pal << 8) | (pal >> 15);
    let skip = if w == 21 && h == 5 && pal < 88 { 2 } else { 0 };
    let list = core::ptr::addr_of_mut!(YLIST)
        .cast::<u16>()
        .add((FIRST - 1) as usize);
    FIRST += w;
    let yy = ((504 - y) as u16) << 7 | h;

    // Chained SCB3 strips inherit the previous column's Y and size.
    // Mirrored roads keep explicit X coordinates in descending order.
    addr(0x8400 + first);
    if reflect {
        let mut xx = ((x + 320) as u16) << 7;
        let mut count = 0;
        while count < w {
            *list.add(count as usize) = yy;
            put(xx);
            xx -= 2048;
            count += 1;
        }
    } else {
        *list = yy;
        put((x as u16) << 7);
        let mut count = 1;
        while count < w && !(w == 21 && pal < 88) {
            *list.add(count as usize) = 64;
            count += 1;
        }
    }
    // The three fixed strips occupy the same slots on each back page.
    // X and Y keep moving even when the tile map can be reused.
    if w == 21 {
        let slot = (if PAGE == 1 { 0 } else { 6 })
            + (if first >= PAGE + 94 { 3 } else { 0 })
            + (if pal >= 88 {
                2
            } else if h == 2 {
                1
            } else {
                0
            });
        let key = tile | ((pal as u32 & 0x8000) << 16) | (((pal & 128) as u32) << 16);
        let cell = core::ptr::addr_of_mut!(CACHE).cast::<u32>().add(slot);
        if *cell == key {
            return;
        }
        *cell = key;
    }
    let at = first << 6;
    // The logical roads fit 816 strips of 21 columns in each view.
    // Cache the logical strip. Resolve its physical page only on a miss.
    if w == 21 {
        if h == 9 {
            mapped::<9>(
                HIGH_MAP
                    .0
                    .as_ptr()
                    .cast::<u16>()
                    .add((tile - (ASPHALT - SAVED)) as usize),
                attribute,
                at,
            );
            return;
        }
        if h == 3 {
            mapped::<3>(
                LOW_MAP
                    .0
                    .as_ptr()
                    .cast::<u16>()
                    .add((tile - (SPLIT - SAVED)) as usize),
                attribute | 16,
                at,
            );
            return;
        }
    }
    let tile = if w == 21 && pal >= 52 && pal < 85 {
        let n = (pal - 52) as usize;
        let offset = tile - (SKIES - SAVED) - 440 * n as u32;
        let ridge = RIDGES + n as u32 * 160;
        if h == 2 {
            ridge + offset - 280
        } else {
            let start = *SKY_IDS.0.as_ptr().cast::<u16>().add(n) + offset as u16;
            // At rounded scroll 320 the last, clipped SCB1 column in the
            // direct layout reached into this course's ridge, not the next sky.
            if offset >= 140 {
                let tail = (ridge + offset - 140) as u16;
                if h == 5 {
                    upload::<5>(start, attribute, at, 20, 7);
                    upload::<5>(tail, attribute, at + 1280, 1, 7);
                } else {
                    upload::<7>(start, attribute, at, 20, 7);
                    upload::<7>(tail, attribute, at + 1280, 1, 7);
                }
                return;
            }
            start as u32
        }
    } else if tile >= BEAMS - SAVED && tile < DASH_LIGHTS - SAVED {
        LAMPS + (tile - (BEAMS - SAVED))
    } else {
        tile
    };
    if tile as u16 > 0xffff - 280 {
        upload_slow(tile, attribute, at, w, h, skip);
        return;
    }
    let a = attribute | ((tile >> 16) as u16) << 4;
    match h {
        1 => upload::<1>(tile as u16, a, at, w, 1),
        // Each mountain column spans two tiles. Give the summit and
        // foothills their own palette without adding a sprite column.
        2 if pal == 231 || pal < 8 => upload::<2>(tile as u16, a, at, w, 2),
        2 => upload::<2>(tile as u16, a + (112 << 8), at, w, 2),
        3 if (48..52).contains(&pal) || pal == 87 => upload::<3>(tile as u16, a, at, w, 6),
        3 => upload::<3>(tile as u16, a, at, w, 3),
        4 => upload::<4>(tile as u16, a, at, w, 4 + skip as u16),
        5 => upload::<5>(tile as u16, a, at, w, 7),
        6 => upload::<6>(tile as u16, a, at, w, 6),
        7 => upload::<7>(tile as u16, a, at, w, 7),
        10 => upload::<10>(tile as u16, a, at, w, 10),
        9 => upload::<9>(tile as u16, a, at, w, 9),
        _ => upload_slow(tile, attribute, at, w, h, skip),
    }
}
// One SCB1 attribute per strip. The host checks that all indices share a page.
#[inline(never)]
unsafe fn mapped<const H: usize>(mut src: *const u16, a: u16, mut at: u16) {
    let mut left = 21;
    while left != 0 {
        addr(at);
        macro_rules! row {
            ($i:expr) => {
                if H > $i {
                    put(*src.add($i));
                    put(a);
                }
            };
        }
        row!(0);
        row!(1);
        row!(2);
        row!(3);
        row!(4);
        row!(5);
        row!(6);
        row!(7);
        row!(8);
        src = src.add(H);
        at += 64;
        left -= 1;
    }
}
static mut CACHE: [u32; 12] = [0; 12];
#[inline(never)]
unsafe fn upload<const H: u16>(mut tile: u16, a: u16, mut at: u16, mut width: u16, pitch: u16) {
    while width != 0 {
        addr(at);
        if H > 0 {
            put(tile + 0);
            put(a);
        }
        if H > 1 {
            put(tile + 1);
            put(if H == 2 && a >> 8 >= 164 && a >> 8 < 197 {
                a + (33 << 8)
            } else {
                a
            });
        }
        if H > 2 {
            put(tile + 2);
            put(a);
        }
        if H > 3 {
            put(tile + 3);
            put(a);
        }
        if H > 4 {
            put(tile + 4);
            put(a);
        }
        if H > 5 {
            put(tile + 5);
            put(a);
        }
        if H > 6 {
            put(tile + 6);
            put(a);
        }
        if H > 7 {
            put(tile + 7);
            put(a);
        }
        if H > 8 {
            put(tile + 8);
            put(a);
        }
        if H > 9 {
            put(tile + 9);
            put(a);
        }
        tile += pitch;
        at += 64;
        width -= 1;
    }
}
// The high tile bits in the attribute word can change within a strip.
#[inline(never)]
unsafe fn upload_slow(mut t: u32, a: u16, mut at: u16, w: u16, h: u16, skip: u32) {
    let mut rem = w;
    while rem > 0 {
        rem -= 1;
        addr(at);
        let mut rows = h;
        while rows > 0 {
            rows -= 1;
            put(t as u16);
            put(a | ((t >> 16) as u16) << 4);
            t += 1;
        }
        t += skip;
        at += 64;
    }
}
unsafe fn text(x: u16, y: u16, p: u16, s: &[u8]) {
    stride(32);
    addr(0x7001 + (x << 5) + y);
    for c in s {
        put((p << 12) | (*c as u16));
    }
    stride(1);
}
unsafe fn number(x: u16, y: u16, v: u16) {
    let mut a = v;
    let mut b = 0;
    while a >= 100 {
        a -= 100;
        b += 1;
    }
    let mut c = 0;
    while a >= 10 {
        a -= 10;
        c += 1;
    }
    stride(32);
    addr(0x7001 + (x << 5) + y);
    put(0x1030 + b);
    put(0x1030 + c);
    put(0x1030 + a);
    stride(1);
}
unsafe fn clear() {
    CACHE = [0; 12];
    addr(0x7000);
    for _ in 0..1280 {
        put(0);
    }
    addr(0x8200);
    for _ in 0..381 {
        put(0);
    }
    FIRST = 1;
    READY = false;
}
#[derive(Copy, Clone)]
#[repr(C)]
struct Driver {
    z: u16,
    x: i16,
    speed: i16,
    steer: i16,
    view: u16,
    flash: u16,
    brake: u16,
    place: u16,
}
const EMPTY: Driver = Driver {
    z: 0,
    x: 0,
    speed: 0,
    steer: 0,
    view: 0,
    flash: 0,
    brake: 0,
    place: 0,
};
#[repr(C)]
struct State {
    page: u16,
    course: u16,
    players: u16,
    time: u16,
    last: u16,
    other: u16,
    rank: u16,
    pause: u16,
    cars: [Driver; 20],
    moving: u16,
}
#[no_mangle]
static mut LOTUS: State = State {
    page: 0,
    course: 0,
    players: 1,
    time: 0,
    last: 0,
    other: 0,
    rank: 0,
    pause: 0,
    cars: [EMPTY; 20],
    moving: 0,
};
#[inline(always)]
unsafe fn car(i: u16) -> *mut Driver {
    core::ptr::addr_of_mut!(LOTUS.cars)
        .cast::<Driver>()
        .add(i as usize)
}
#[inline(always)]
unsafe fn sample(z: u16) -> u16 {
    *TRACKS.get_unchecked(((LOTUS.course << 8) | ((z >> 5) & 255)) as usize) as u16
}
#[no_mangle]
pub unsafe extern "C" fn ir68_init() {
    stride(1);
    clear();
    for i in 0..4096 {
        let v =
            (*COLORS.get_unchecked(i * 2) as u16) << 8 | *COLORS.get_unchecked(i * 2 + 1) as u16;
        write((0x400000 as *mut u16).add(i), v);
    }
    write(0x401ffe as *mut u16, 0);
    addr(0x8000);
    for _ in 0..381 {
        put(0xfff);
    }
    LOTUS.players = 1;
}
unsafe fn start() {
    clear();
    // Identical placement of both panorama strips in each view/page.
    let mut head = 0x8201;
    while head < 0x8201 + 376 {
        addr(head + 1);
        for _ in 0..20 {
            put(64);
        }
        addr(head + 43);
        for _ in 0..20 {
            put(64);
        }
        head += 94;
    }
    LOTUS.page = 1;
    LOTUS.time = 0;
    LOTUS.rank = 0;

    text(0, 0, 0, b" P1     KM/H   POS       LAP    CAM     ");
    text(2, 0, 2, b"1");
    if LOTUS.players == 1 {
        text(0, 1, 0, b" GEAR   RPM             FUEL           ");
    } else {
        text(0, 14, 0, b" P2     KM/H   POS       LAP    CAM     ");
        text(2, 14, 2, b"2");
    }
    CLOCK = ir68_3d::timeline::Pal::new();
    LOTUS.pause = 0;
    PADS = [pal::START; 2];
    let track = 514 * LOTUS.course as usize;
    PERIOD = (*SURFACE.get_unchecked(track) as u16) * 8;
    LAP_RAW = (PERIOD as i32) << 13;
    let mut offset = 344064i32;
    GRID_OFFSET = 0;
    while offset >= PERIOD as i32 {
        offset -= PERIOD as i32;
        GRID_OFFSET += 1;
    }
    let base = *SURFACE.get_unchecked(track + 1) as u16 * 128 / 3;
    for i in 0..20u16 {
        grid_slot(i, base);
    }
}
#[inline(never)]
unsafe extern "C" fn grid_slot(i: u16, base: u16) {
    // One measured starting draw, ordered from the back of the grid.
    // The automatic entry is repeatable on both Neo Geo controllers.
    const GRID: [(i16, i16, i16); 19] = [
        (64, 689, -2),
        (-128, 19, -2),
        (0, -769, -2),
        (128, -459, -2),
        (0, -403, -1),
        (-128, 863, -2),
        (0, -216, 1),
        (128, -734, -1),
        (0, 799, -2),
        (-128, 267, 1),
        (0, -23, -2),
        (128, 193, -2),
        (0, 856, 2),
        (-128, 325, -1),
        (0, 546, 2),
        (128, 817, 2),
        (0, 935, -2),
        (-64, -855, -1),
        (64, 116, -1),
    ];

    let p = &mut *car(i);
    *p = EMPTY;
    *core::ptr::addr_of_mut!(ORDER).cast::<u16>().add(i as usize) = 19 - i;
    let s = motion(i);
    *s = FRESH;
    if i < LOTUS.players {
        s.x = if i == 0 { -64 } else { 64 };
        p.x = transverse(s.x);
        player(i).x = (s.x as i32) << 16;
        // In split screen P2 replaces the nearest rival, including its grid offset.
        if i == 1 {
            advance(p, s, QUEUE);
        }
    } else {
        let prev = motion(i - 1);
        s.raw = prev.raw;
        s.carry = prev.carry;
        p.z = (*car(i - 1)).z;
        advance(p, s, QUEUE);
        let (x, delta, dx) = *GRID.get_unchecked((i - 1) as usize);
        s.x = x;
        s.direction = dx;
        s.target = (base as i16 + delta) as u16;
        p.x = transverse(x);
    }
}
const END: u16 = 16384;
#[derive(Clone, Copy)]
#[repr(C)]
struct Motion {
    raw: i32,
    velocity: u16,
    carry: i16,
    target: u16,
    direction: i16,
    x: i16,
}
const FRESH: Motion = Motion {
    raw: 0,
    velocity: 0,
    carry: 0,
    target: 0,
    direction: 0,
    x: 0,
};
static mut FLEET: [Motion; 20] = [FRESH; 20];
static mut PADS: [pal::Player; 2] = [pal::START; 2];
static mut PERIOD: u16 = 0;
#[inline(always)]
unsafe fn motion(i: u16) -> &'static mut Motion {
    &mut *core::ptr::addr_of_mut!(FLEET)
        .cast::<Motion>()
        .add(i as usize)
}
#[inline(always)]
unsafe fn player(i: u16) -> &'static mut pal::Player {
    &mut *core::ptr::addr_of_mut!(PADS)
        .cast::<pal::Player>()
        .add(i as usize)
}
// 33 courses, each with a header and 256 pairs of signed bend / gradient values.
static BOUNDS: &[u8; 16896] = include_bytes!("corridors.bin");
static SURFACE: &[u8; 16962] = include_bytes!("physics.bin");
#[inline(always)]
fn transverse(x: i16) -> i16 {
    // Match the grass line (208 -> 108). Compress the far verge into
    // the remaining 22 pixels of the existing road atlas.
    let m = x.abs();
    let a = if m <= 208 {
        (m * 133 + 128) >> 8
    } else {
        108 + ((m - 208) >> 3)
    };
    if x < 0 {
        -a
    } else {
        a
    }
}
static mut GRID_OFFSET: u16 = 0;
// Distances in the Amiga benchmark use 65536 steps per course segment.
// A pair of successive rivals always leaves room for one player.
const CAR: i32 = 8192;
const QUEUE: i32 = 2 * CAR;
static mut LAP_RAW: i32 = 0;
#[inline(always)]
unsafe fn relative(a: i32, b: i32) -> i32 {
    let v = a - b;
    if v > LAP_RAW / 2 {
        v - LAP_RAW
    } else if v < -(LAP_RAW / 2) {
        v + LAP_RAW
    } else {
        v
    }
}
#[inline(always)]
unsafe fn advance(p: &mut Driver, s: &mut Motion, travel: i32) {
    s.raw += travel;
    let mut distance = s.carry + travel as i16;
    let mut z = p.z;
    while distance >= PERIOD as i16 {
        distance -= PERIOD as i16;
        z += 1;
    }
    s.carry = distance;
    p.z = z;
    if z >= END && p.place == 0 {
        LOTUS.rank += 1;
        p.place = LOTUS.rank;
    }
}
#[inline(never)]
unsafe extern "C" fn rival(i: u16) {
    let p = &mut *car(i);
    if p.place != 0 {
        return;
    }
    let s = motion(i);
    // The grid starts 5 1/4 segments before the timing line.
    let mut where_now = s.raw - 344064;
    if where_now < 0 {
        where_now += LAP_RAW;
    }
    if where_now >= LAP_RAW {
        where_now -= LAP_RAW;
    }
    let at = ((LOTUS.course as usize) << 9) + ((where_now as usize >> 16) << 1);
    let left = (*BOUNDS.get_unchecked(at) as i8 as i16) * 16;
    let right = (*BOUNDS.get_unchecked(at + 1) as i8 as i16) * 16;
    if s.x >= right {
        s.direction = -s.direction.abs();
        s.x -= 4;
    } else if s.x < left {
        s.direction = s.direction.abs();
        s.x += 4;
    } else {
        s.x += s.direction;
    }
    let gap = s.target.saturating_sub(s.velocity);
    s.velocity = (s.velocity + (gap >> 7) + 1).min(s.target);
    let mut distance = s.velocity;
    if i < 19 {
        let next = motion(i + 1);
        let room = next.raw - s.raw - QUEUE;
        if room < (distance as i32) && (*car(i + 1)).place == 0 {
            distance = room.max(0) as u16;
            // Keep the car identities and swap the pace, including the
            // direction of motion. Passing is handled by the player.
            core::mem::swap(&mut next.velocity, &mut s.velocity);
            core::mem::swap(&mut next.target, &mut s.target);
            core::mem::swap(&mut next.direction, &mut s.direction);
            (*car(i + 1)).speed = pal::kph(next.velocity);
            (*car(i + 1)).steer = next.direction;
        }
    }
    advance(p, s, distance as i32);
    p.speed = pal::kph(s.velocity);
    p.steer = s.direction;
    let target = transverse(s.x);
    p.x += (target - p.x).clamp(-8, 8);
}
// Use the swept trapezoid at the actual overlap depth. X and Z here
// are in simulation coordinates, independent of the selected camera.
#[inline(always)]
fn width(gap: i32, dx: i16, a: i16, b: i16) -> i16 {
    let z = (((gap * 3) >> 9) as i16).clamp(1 - body::LENGTH, body::LENGTH - 1);
    if dx >= 0 {
        body::clearance(z, a, b, 64)
    } else {
        body::clearance(-z, b, a, 64)
    }
}
// Four object slots per segment. The table stores the centre in sixteenths
// and the combined half-width or response type. Rendering reads the same slots.
static ROADSIDE: &[u8; 67584] = include_bytes!("roadside.bin");
#[inline(always)]
unsafe fn roadside(slot: u16) -> *const u8 {
    ROADSIDE.as_ptr().add(((LOTUS.course as usize) << 11) + (slot as usize) * 2)
}

#[inline(never)]
unsafe fn verge(p: &mut Driver, s: &mut Motion, d: &mut pal::Player, track: i32) {
    // The test zone starts when the nose passes the marker and ends as
    // the rear catches up. Test the swept length even while off the road.
    let mut nose = track + s.velocity as i32 + CAR;
    if nose & CAR != 0 {
        return;
    }
    if nose >= LAP_RAW {
        nose -= LAP_RAW;
    }
    let marker = roadside((nose >> 14) as u16);
    let kind = *marker.add(1);
    if kind == 0 {
        return;
    }
    let (centre, radius) = match kind {
        1 => (if s.x < 0 { -288 } else { 288 }, 40),
        131 => (*marker as i8 as i16 * 16, 72),
        128 | 129 | 162 | 163 => (*marker as i8 as i16 * 16, 64),
        _ => (*marker as i8 as i16 * 16, kind as i16),
    };
    let dx = centre - s.x;
    if dx < -radius || dx >= radius {
        return;
    }
    if kind == 163 {
        s.velocity -= s.velocity.saturating_sub(3413) >> 1;
        return;
    }
    let force = 16 + (s.velocity >> 9) as i16;
    if kind == 162 {
        if d.feedback != 0 {
            return;
        }
    } else {
        s.velocity >>= 1;
        p.flash = force as u16;
    }
    d.kick = if dx < 0 { force } else { -force };
    d.feedback = if dx < 0 { -8 } else { 8 };
}

// Keep the broad phase independent of the sprite and Driver arrays.
// Scan backwards so a correction can resume at the next lower slot.
#[inline(never)]
unsafe extern "C" fn candidate(mut last: u16, centre: i32) -> u16 {
    // A lap spans an integer number of segments. All three windows
    // have identical low words and only a quarter segment can match.
    const MIN16: u16 = (2 * CAR as u16).wrapping_neg();
    const MIN32: u32 = (2 * CAR as u32).wrapping_neg();
    let high = centre + CAR;
    let before = high - LAP_RAW;
    let after = high + LAP_RAW;
    let mut ptr = core::ptr::addr_of!(FLEET).cast::<Motion>().add(last as usize);
    while last > 0 {
        ptr = ptr.sub(1);
        let value = (*ptr).raw;
        if (value - high) as u16 >= MIN16 &&
            ((value - high) as u32 >= MIN32 ||
             (value - before) as u32 >= MIN32 ||
             (value - after) as u32 >= MIN32) {
            break;
        }
        last -= 1;
    }
    last
}

#[inline(never)]
unsafe extern "C" fn drive(i: u16, key: u16, edge: u16) {
    let p = &mut *car(i);
    if edge & 64 != 0 {
        p.view += 1;
        if p.view == 3 {
            p.view = 0;
        }
    }
    if LOTUS.time < 150 || p.place > 0 {
        return;
    }
    let s = motion(i);
    let d = player(i);
    if p.flash != 0 {
        p.flash -= 1;
    }
    let mut track = s.raw - 344064;
    if track < 0 {
        track += LAP_RAW;
    }
    if track >= LAP_RAW {
        track -= LAP_RAW;
    }
    let at = 514 * LOTUS.course as usize + 2 + ((track as usize >> 16) << 1);
    let bend = *SURFACE.get_unchecked(at) as i8 as i16;
    let hill = *SURFACE.get_unchecked(at + 1) as i8 as i16;
    // The preceding velocity and steering move the car before the new
    // controls and transmission are sampled.
    // The reference latches ground contact every other simulation
    // step, before lateral integration. Each player owns a sample.
    // The two views sample on opposite ticks. In split screen P1's
    // surface flag reaches the engine one tick after sampling.
    if (LOTUS.time & 1) == i {
        d.sample = s.x;
    }
    if LOTUS.players == 1 || i == 1 || LOTUS.time & 1 != 0 {
        d.ground = d.sample;
    }
    d.travel(s.velocity, p.brake == 0 && s.direction != 0, bend);
    s.x = (d.x >> 16) as i16;
    let mut travel = s.velocity as i32;
    verge(p, s, d, track);
    let mut j = 20;
    while j > 0 {
        let centre = s.raw + travel;
        let found = candidate(j, centre);
        if found == 0 { break; }
        j = found - 1;
        if j == i { continue; }
        let other = motion(j);
        let dz = relative(other.raw, centre);
        let dx = s.x - other.x;
        if dx.abs() > 96 {
            continue;
        }
        let q = &mut *car(j);
        if q.place != 0 {
            continue;
        }
        let bot = j >= LOTUS.players;
        let angle = if bot { q.steer / 2 } else { q.steer };
        // Retain the reference side contact zone even at a tapered tip.
        let limit = width(dz, dx, p.steer, angle).max(64);
        // The reference interval includes the right edge only.
        if dx < 1 - limit || dx > limit {
            continue;
        }
        if dz >= 0 && s.velocity > other.velocity {
            // For a diagonal entry the correction can exceed this
            // tick's travel. A signed remainder lets the road and lap
            // counter wait for the axle without scrolling backwards.
            travel -= CAR - dz;
            travel = travel.max(-s.raw);
            if d.kick == 0 {
                let force = 16 + (s.velocity >> 11) as i16;
                if dx <= 0 {
                    d.kick = -force;
                    d.feedback = 8;
                } else {
                    d.kick = force;
                    d.feedback = -8;
                }
                p.flash = force as u16;
                s.velocity = ((s.velocity as u32 * 5) >> 3) as u16;
            }
        } else if bot {
            // The outside rival is deflected, without braking the player.
            let clearance = limit;
            if dx <= 0 {
                other.x = s.x + clearance;
                other.direction = other.direction.abs();
            } else {
                other.x = s.x - clearance;
                other.direction = -other.direction.abs();
            }
            q.steer = other.direction;
        } else {
            s.x = if dx <= 0 {
                other.x - limit
            } else {
                other.x + limit
            };
            s.x = s.x.clamp(-384, 384);
            d.x = (s.x as i32) << 16;
        }
    }
    advance(p, s, travel);
    // Duo latches input one tick later than solo. The
    // throttle becomes active again one tick after the impulse.
    let controls = if LOTUS.time <= 150 + LOTUS.players { 0 } else { key };
    let power = controls & 48 == 16 && d.kick == 0;
    s.velocity = d.tick(s.velocity, controls, hill);
    s.direction = if power { 1 } else { 0 };
    p.steer = if d.lock < 0 {
        -((-d.lock + 4) >> 3)
    } else {
        (d.lock + 4) >> 3
    };
    p.brake = if key & 32 != 0 { 20 } else { 0 };
    p.speed = pal::kph(s.velocity);
    p.x = transverse(s.x);
}

#[inline(always)]
unsafe fn instruments(i: u16) -> u16 {
    let d = player(i);
    let rev = ((d.rpm.saturating_sub(1080) as u32 * 598) >> 16).min(54) as u16;
    ((d.gear + 1) << 12) | (((d.rpm + 350) / 700).min(10) << 8) | rev
}
// Sort for drawing only.
static mut ORDER: [u16; 20] = [0; 20];
#[inline(never)]
unsafe extern "C" fn resolve() {
    let order = core::ptr::addr_of_mut!(ORDER).cast::<u16>();
    let mut i = 1usize;
    while i < 20 {
        let id = *order.add(i);
        let z = (*car(id)).z & 8191;
        let mut j = i;
        while j > 0 {
            let prev = *order.add(j - 1);
            if (*car(prev)).z & 8191 >= z {
                break;
            }
            *order.add(j) = prev;
            j -= 1;
        }
        *order.add(j) = id;
        i += 1;
    }
}
#[inline(always)]
fn axis(lane: i16, fine: i16, turn: i16, d: i16) -> i16 {
    let s = 128 - d;
    let bend = ((((s * s) >> 4) * turn.abs()) + 64) >> 7;
    160 - fine - lane * d / 8 + if turn < 0 { -bend } else { bend }
}
// Use a single signed 16-bit projection for the tyre pose and its lights.
#[inline(never)]
extern "C" fn orientation(lane: u16, x: u16, turn: u16, d: u16, steer: u16) -> i16 {
    // Secant of the same quadratic that produces the road. Near axle
    // distance d, far axle approx d - d*d/512. Round only once, symmetrically.
    let d = d as i16;
    let bend = turn as i16 * (128 - d + ((d * d) >> 10));
    let offset = (lane as i16 * 16 - x as i16) * 8 + bend + steer as i16 * 32;
    (offset + 64) >> 7
}
#[inline(never)]
unsafe extern "C" fn vehicle(x: i16, y: i16, size: u16, angle: u16, paint: u16, limit: u16) {
    let frame = (if LOTUS.players == 2 { 714 } else { 0 })
        + (size - 6) * 21
        + ((angle as i16).clamp(-10, 10) + 10) as u16;
    vehicle_pose(x, y, frame, paint, limit);
}
#[inline(always)]
unsafe fn vehicle_pose(x: i16, y: i16, frame: u16, paint: u16, limit: u16) {
    // IR68 sprites68 gives each column its own top and occupied height.
    let mut col = COLUMNS.0.as_ptr().cast::<u16>().add((frame as usize) << 5);
    let count = *col;
    if FIRST + count > limit {
        return;
    }
    let first = FIRST + PAGE - 1;
    let mut list = core::ptr::addr_of_mut!(YLIST)
        .cast::<u16>()
        .add((FIRST - 1) as usize);
    FIRST += count;
    let mut xx = ((x + *col.add(1) as i16) as u16) << 7;
    col = col.add(2);
    addr(0x8400 + first);
    let mut left = count;
    while left > 0 {
        left -= 1;
        put(xx);
        xx += 2048;
    }
    let mut address = first << 6;
    let attr = (8 + paint) << 8;
    let base = ((504 - y) as u16) << 7;
    let mut left = count;
    while left > 0 {
        left -= 1;
        let v = *col;
        *list = base + v;
        addr(address);
        put(*col.add(1));
        put(attr);
        if v & 63 > 1 {
            put(*col.add(2));
            put(attr);
        }
        if v & 63 > 2 {
            put(*col.add(3));
            put(attr);
        }
        address += 64;
        list = list.add(1);
        col = col.add(4);
    }
}
const VISIBLE: usize = 10;
static mut NEAR: [i16; VISIBLE * 6] = [0; VISIBLE * 6];
#[inline(never)]
unsafe extern "C" fn lamps(steer: u16, split: u16, height: u16) {
    let split = split != 0;
    let horizon = height as i16;
    let steer = steer as i16;
    let pose = (steer + 4) as u16;
    let frame = pose;
    static CHASE_SHIFT: [i16; 9] = [-16, -12, -8, -4, 0, 4, 8, 12, 16];
    let center = *CHASE_SHIFT.get_unchecked(pose as usize);
    let tile = BEAMS - SAVED
        + if split {
            432 + frame as u32 * 16
        } else {
            frame as u32 * 48
        };
    draw(
        tile,
        231,
        96 + center,
        horizon + if split { 4 } else { 14 },
        8,
        if split { 2 } else { 6 },
    );
}
// Update the numeric position display every eight ticks.
static mut PLACES: [u16; 2] = [0; 2];
#[inline(never)]
unsafe extern "C" fn position(id: u16) -> u16 {
    let slot = core::ptr::addr_of_mut!(PLACES)
        .cast::<u16>()
        .add(id as usize);
    if LOTUS.time < 2 || ((LOTUS.time + id) & 7) == 0 {
        let z = (*car(id)).z;
        let mut rank = 1;
        // Use an explicit count. With a range iterator the 68000 backend
        // could reuse a carry flag overwritten by the rank accumulator.
        let mut i = 0u16;
        while i != 20 {
            rank += z.wrapping_sub((*car(i)).z) >> 15;
            i += 1;
        }
        *slot = rank;
    }
    *slot
}
// Four sections of five columns by nine tiles, baked with the steering
// wheel in place. All tiles are in bank 0 before the compressed cars.
static COCKPIT: Words<{ 9 * 133 * 45 * 2 }> = Words(*include_bytes!("cockpit.bin"));
#[inline(never)]
unsafe fn cockpit_section(frame: u16, mut at: u16) {
    let mut tile = COCKPIT.0.as_ptr().cast::<u16>().add(frame as usize * 45);
    for _ in 0..5 {
        addr(at);
        for offset in 0..9 {
            put(*tile.add(offset));
            put(0x600);
        }
        tile = tile.add(9);
        at += 64;
    }
}
// The rear axle can already be behind us while the nose remains in sight.
// Use full z resolution at the camera. At -44 even the low camera projects
// the top of a 39-pixel pose below the 112-line viewport.
static CLOSE: [i16; 108] = {
    let mut t = [0; 108];
    let mut i = 0;
    while i < 108 {
        t[i] = (9216 / (28 + i)) as i16;
        i += 1;
    }
    t
};
// Keep the rank lookup separate. The loop is bounded even during grid setup.
#[inline(never)]
unsafe extern "C" fn in_order(id: u16) -> usize {
    let ids = core::ptr::addr_of!(ORDER).cast::<u16>();
    let mut at = 0usize;
    loop {
        if read(ids.add(at)) == id || at == 19 {
            return at;
        }
        at += 1;
    }
}
#[inline(never)]
unsafe extern "C" fn queue(id: u16, lane: u16, turn: u16, limit: u16) -> u32 {
    let p = &*car(id);
    let camera = ((LOTUS.players - 1) * 3 + p.view) as usize;
    let capacity = *([8usize, 8, 8, 5, 4, 4]).get_unchecked(camera);
    let low = camera != 0;
    let gap = core::ptr::addr_of_mut!(NEAR).cast::<i16>();
    let order = gap.add(VISIBLE).cast::<u16>();
    let mut used = 0usize;
    let angles = gap.add(2 * VISIBLE);
    let scales = gap.add(3 * VISIBLE).cast::<u16>();
    let depths = gap.add(4 * VISIBLE);
    let mut reserved = FIRST;
    let scale = 39;
    // ORDER is already sorted by the solver. Walk it from the closest
    // rear quarter visible in this view towards the horizon.
    let tail = 15018u16;
    let sorted = core::ptr::addr_of!(ORDER).cast::<u16>();
    let mut at = in_order(id);
    let mut left = 19;
    while left > 0 {
        let next = if at == 19 { 0 } else { at + 1 };
        if relative(motion(id).raw, motion(*sorted.add(next)).raw) as u32 > tail as u32 {
            break;
        }
        at = next;
        left -= 1;
    }
    let mut left = 20;
    while left > 0 && used < capacity {
        left -= 1;
        let j = *sorted.add(at);
        at = if at == 0 { 19 } else { at - 1 };
        if j == id {
            continue;
        }
        let q = &*car(j);
        let raw = relative(motion(j).raw, motion(id).raw);
        if raw < -15018 {
            continue;
        }
        if raw > 245760 {
            break;
        }
        let dz = ((raw * 3) >> 10) as i16;
        let delta = q.x - p.x;
        // A bumper at contact reaches the nose on the high camera.
        // Leave lateral room for the wide sprites as cars draw level.
        let extra = ((48 - dz).clamp(0, 32) * delta.clamp(-33, 33)) >> 5;
        let edge = body::ON_ROAD.max(q.x.abs());
        let draw_x = (q.x + extra).clamp(-edge, edge);
        if q.place != 0 {
            continue;
        }
        // Reserve actual widths from nearest to farthest. Drawing then
        // proceeds in reverse order, without dropping an intermediate car.
        let d = if dz < 64 {
            *CLOSE.get_unchecked((dz + 44) as usize)
        } else {
            *DIST.get_unchecked((dz >> 2) as usize) as i16
        };
        let size = ((d * scale + 64) >> 7).clamp(6, 39) as u16;
        let yaw = orientation(
            lane as u16,
            draw_x as u16,
            turn as u16,
            d.min(128) as u16,
            q.steer as u16,
        )
        .clamp(-10, 10);
        let frame = (if low { 714 } else { 0 }) + (size - 6) * 21 + (yaw + 10) as u16;
        let count = *COUNTS.get_unchecked(frame as usize) as u16;
        if reserved + count > limit {
            break;
        }
        reserved += count;
        *gap.add(used) = dz;
        *order.add(used) = j;
        *angles.add(used) = yaw;
        *scales.add(used) = size;
        *depths.add(used) = d;
        *depths.add(VISIBLE + used) = draw_x;
        used += 1;
    }
    ((reserved as u32) << 16) | used as u32
}
// Both forward cameras share the first 112 scanlines of player one's
// projection. Solo uses the remaining lines for the car interior.

#[inline(never)]
unsafe extern "C" fn panel(id: u16, y: i16) {
    let p = &*car(id);
    let duo = LOTUS.players == 2;
    let top = y + 80;
    let h = if duo { 2 } else { 9 };
    if p.view == 1 {
        let (tile, palette) = if LOTUS.course == 24 {
            (if duo { OPEN_DUO } else { OPEN }, 7)
        } else {
            (if duo { NOSE_DUO } else { NOSE }, 5)
        };
        draw(tile, palette, 0, top - 16, 20, h + 1);
        return;
    }
    let gas = (if id == 0 { LOTUS.last } else { LOTUS.other }) & 48 == 16;
    let rev = if LOTUS.time < 150 && gas {
        motor::BLIP as u16
    } else {
        instruments(id) & 255
    };
    let speed = ((p.speed as u16 + 2) >> 2).min(75);
    // Keep the entire chain on the same twenty sprite columns, even on lock.
    let first = FIRST + PAGE - 1;
    let list = core::ptr::addr_of_mut!(YLIST)
        .cast::<u16>()
        .add((FIRST - 1) as usize);
    *list = ((504 - top) as u16) << 7 | h;
    for i in 1..20 {
        *list.add(i) = 64;
    }
    FIRST += 20;
    addr(0x8400 + first);
    put(0);
    let at = first << 6;
    if duo {
        // Repeat one tile pair at both ends of the chain. The middle eight
        // columns include the rounded housing and both independent dials.
        for side in [at, at + 14 * 64] {
            for i in 0..6 {
                addr(side + i * 64);
                put(FLANK_DUO as u16);
                put(0x600);
                put(FLANK_DUO as u16 + 1);
                put(0x600);
            }
        }
        upload::<2>(LEFT_TRIM_DUO as u16, 0x600, at + 384, 2, 2);
        upload::<2>(TACH_DUO as u16 + rev * 4, 0x600, at + 512, 2, 2);
        upload::<2>(SPEEDO_DUO as u16 + speed * 4, 0x600, at + 640, 2, 2);
        upload::<2>(RIGHT_TRIM_DUO as u16, 0x600, at + 768, 2, 2);
    } else {
        let pose = (p.steer + 4) as u16;
        cockpit_section(pose, at);
        cockpit_section(9 + pose * 55 + rev, at + 320);
        cockpit_section(9 * 56 + pose * 76 + speed, at + 640);
        cockpit_section(9 * 132 + pose, at + 960);
    }
}

#[inline(never)]
unsafe extern "C" fn convoy(
    used: u16,
    lane: u16,
    turn: u16,
    limit: u16,
    fine: u16,
    depth: u16,
    base: u16,
    bank: u16,
) {
    let order = core::ptr::addr_of!(NEAR).cast::<u16>().add(VISIBLE);
    let angles = order.add(VISIBLE);
    let scales = angles.add(VISIBLE);
    let depths = scales.add(VISIBLE);
    let mut l = used as usize;
    while l > 0 {
        l -= 1;
        let j = read(order.add(l));
        let q = &*car(j);
        let d = read(depths.add(l)) as i16;
        // Continue along the tangent behind the car, not the next bend.
        // P2's opaque sky masks the overscan of the upper viewport.
        let x = if d > 128 {
            160 - fine as i16 - lane as i16 * d / 8
                + (((read(depths.add(VISIBLE + l)) as i16) * (d >> 1)) >> 6)
        } else {
            axis(lane as i16, fine as i16, turn as i16, d)
                + (((read(depths.add(VISIBLE + l)) as i16) * d) >> 7)
        };
        let foot = base as i16 + ((depth as i16 * d) >> 7);
        let size = read(scales.add(l)) + bank;
        vehicle(x, foot, size, read(angles.add(l)), j + q.brake, limit);
    }
}

#[inline(never)]
unsafe extern "C" fn scenery(
    id: u16, theme: u16, lane: i16, fine: i16, turn: i16,
    horizon: i16, depth: i16, y: i16, cockpit: u16,
) {
    let low = depth == 40;
    // Project the same markers tested by verge(), using the convoy's
    // ground plane. Eight segments fit 32 quarter-segment slots.
    let mut here = (motion(id).raw + LAP_RAW - 344064) as u32;
    if here >= LAP_RAW as u32 {
        here -= LAP_RAW as u32;
    }
    if here >= LAP_RAW as u32 {
        here -= LAP_RAW as u32;
    }
    let slots = (LAP_RAW >> 14) as u16;
    let mut slot = ((here + 16383) >> 14) as u16;
    let phase = ((here.wrapping_neg() & 16383) * 3 >> 10) as u16;
    let mut budget: u16 = if cockpit != 0 { 3 } else if low { 4 } else { 6 };
    let mut count = 0;
    while count < 32 && budget > 0 {
        if slot >= slots { slot = 0; }
        let marker = roadside(slot);
        let hit = *marker.add(1) as u16;
        if hit == 0 {
            let skip = *marker as u16;
            slot += skip;
            count += skip;
            continue;
        }
        let z = (phase + count * 48) as usize;
        slot += 1;
        count += 1;
        let u = *DIST.get_unchecked(z >> 2) as i16;
        let foot = horizon + ((depth * u) >> 7);
        if u < 32 && hit != 1 && hit < 162 {
            let board = hit >= 128;
            let bank = if board { 4 + (hit - 128).min(2) } else { theme };
            let palette = if board { 87 } else { 48 + theme };
            let level = *[0u16,0,0,1,2,2,3,3].get_unchecked((u >> 2) as usize);
            let x = axis(lane, fine, turn, u) + ((*marker as i8 as i16 * u) >> 4);
            let first = FIRST + PAGE - 1;
            *core::ptr::addr_of_mut!(YLIST).cast::<u16>().add((FIRST-1) as usize)
                = ((520-y-foot) as u16) << 7 | 1;
            FIRST += 1;
            addr(0x8400 + first);
            put(((x - 8) as u16) << 7);
            addr(first << 6);
            put((DISTANT - SAVED) as u16 + bank * 4 + level);
            put(palette << 8);
            budget -= 1;
            continue;
        }
        let patch = hit >= 162;
        if patch && u < 16 { continue; }
        let sz = ((u >> 4) as u16).min(if low { 3 } else { 7 });
        let trim = *[2u16, 2, 1, 1, 1, 1, 0, 0].get_unchecked(sz as usize);
        let mut offset = if hit == 1 { -18 } else { *marker as i8 as i16 };
        loop {
            let x = axis(lane, fine, turn, u) + ((offset * u) >> 4);
            if x >= -28 && x < 348 && (!low || foot >= (sz as i16 + 1) * 16) {
                if patch {
                    let step = (u as u16 >> 5).min(3);
                    draw(PATCHES - SAVED + (3*step) as u32, 85 + (hit as u16 - 162),
                         x-24, y+foot-14, 3, 1);
                } else {
                    let board = hit >= 128;
                    let bank = if board { 4 + (hit - 128).min(2) } else { theme };
                    let palette = if board { 87 } else { 48 + theme };
                    // Small poses have only transparent rows above the crown.
                    let rows = if sz < 2 { 1 } else if sz < 4 { 3 } else { 6 };
                    draw(TREES - SAVED + ((bank * 8 + sz) * 30 + trim * 6 + 6 - rows) as u32,
                         palette, x - 40 + trim as i16 * 16,
                         y + foot - 16 * rows as i16, 5 - trim * 2, rows);
                }
                budget -= 1;
            }
            if hit != 1 || offset > 0 || budget == 0 { break; }
            offset = 18;
        }
    }
}

unsafe fn render(id: u16) {
    let pos = position(id);
    let view_start = FIRST;
    let mut p = *car(id);
    // Display steering that actually displaces the car. A blocked wheel
    // must not rotate the body or beams into its neighbour.
    static mut AXLES: [i16; 2] = [0; 2];
    let prev = core::ptr::addr_of_mut!(AXLES)
        .cast::<i16>()
        .add(id as usize);
    let dx = p.x - *prev;
    *prev = p.x;
    if p.view != 2 && ((p.steer > 0 && dx <= 0) || (p.steer < 0 && dx >= 0)) {
        p.steer = 0;
    }
    let split = LOTUS.players == 2;
    let y = if id == 0 { 0 } else { 112 };
    let height = if split { 112 } else { 224 };
    let road = p.z.wrapping_sub(GRID_OFFSET);
    let t = sample(road);
    let at = ((LOTUS.course as usize) << 12) | (((road as usize >> 3) & 1023) << 2);
    let spec = PROFILE.as_ptr().add(at);
    let aim = *spec as i8 as i16;
    let rise = *spec.add(1) as i8 as i16;
    let heading = ((*spec.add(2) as u16) << 8) | *spec.add(3) as u16;
    let clouds = *PARALLAX.0.as_ptr().cast::<u16>().add(heading as usize);
    let plane = SKIES - SAVED + LOTUS.course as u32 * 440;
    let sky = plane + ((clouds >> 4) * 7) as u32;
    let cockpit = p.view != 0;
    let low = split || cockpit;
    let horizon = if low { 68 + (rise >> 1) } else { 96 + rise };
    let depth = if low { 40 } else { 124 };
    // Keep the near point fixed to the driver's exact position. Compensate
    // the camera's fine scroll at the vanishing point with the bend index.
    let lane = ((p.x + 8) >> 4).clamp(-8, 8);
    let fine = p.x - lane * 16;
    let turn = (aim + fine + 4) >> 3;
    let mirrored = turn < 0;
    let side = if mirrored { -lane } else { lane };
    // 16384 raw units per marker slot = 48 units on the ground plane.
    // Only the low 17 bits contribute to the eight 16-unit road phases.
    let scroll = ((motion(id).raw as u32 * 3) >> 10) as u16;
    let idx = ((turn.abs() * 17 + 8 + side) * 4) as u16 + ((scroll >> 4) & 3);
    let base = if low { SPLIT } else { ASPHALT };
    let pitch = if low { 63 } else { 189 };
    let flag = if mirrored { 0x8000 } else { 0 };
    draw(
        sky + if low { 2 } else { 0 },
        52 + LOTUS.course,
        -((clouds & 15) as i16),
        if low { y } else { rise - 8 },
        21,
        if low { 5 } else { 7 },
    );
    draw(
        base - SAVED + idx as u32 * pitch,
        (if scroll & 64 == 0 { 88 } else { 128 }) + LOTUS.course + flag,
        -8 - fine,
        y + horizon,
        21,
        if low { 3 } else { 9 },
    );
    draw(
        plane + 280 + ((heading >> 4) * 2) as u32,
        52 + LOTUS.course,
        -((heading & 15) as i16),
        y + horizon - 32,
        21,
        2,
    );
    if LOTUS.course == 24 {
        if cockpit {
            // Extend the ridge by 32 lines and supply a separate palette.
            // Keep the 16-pixel fine scroll out of the projected beams.
            let slope = if rise < -3 {
                0u16
            } else if rise >= 4 {
                2
            } else {
                1
            };
            let phase =
                ground_light::Atlas::<3, 9, 16>::index(slope, (p.steer + 4) as u16, heading & 15);
            let head = view_start + 41;
            *core::ptr::addr_of_mut!(YLIST)
                .cast::<u16>()
                .add(head as usize) += 2;
            let at = ((PAGE + head) << 6) + 4;
            mapped::<2>(
                LIGHT_MAP.0.as_ptr().cast::<u16>().add(phase as usize * 42),
                0xe810,
                at,
            );
        } else {
            lamps(p.steer as u16, split as u16, (y + horizon) as u16);
        }
    }

    scenery(id, t >> 5, lane, fine, turn, horizon, depth, y, cockpit as u16);
    let gap = core::ptr::addr_of_mut!(NEAR).cast::<i16>();
    let angles = gap.add(2 * VISIBLE);

    let depths = gap.add(4 * VISIBLE);
    let extra = if split { 0 } else { 12 };
    let limit = view_start + if cockpit { 74 } else { extra + 87 };
    let packed = queue(id, lane as u16, turn as u16, limit);
    let mut reserved = (packed >> 16) as u16;
    let used = (packed & 65535) as usize;

    if LOTUS.course == 24 && !cockpit && (!split || used < 5) {
        // Light falls on the ground, behind all cars in the display list.
        let mut lamp = 0usize;
        while lamp < used && lamp < (if split { 1 } else { 2 }) {
            let dz = read(gap.add(lamp)).max(0);
            if dz > 220 {
                break;
            }

            let ahead = *DIST.get_unchecked(((dz + 42) >> 2) as usize) as i16;
            let d = (*depths.add(lamp)).min(128);
            let yaw = *angles.add(lamp);
            let x = axis(lane, fine, turn, d)
                + ((*depths.add(VISIBLE + lamp) * d) >> 7)
                + ((yaw.clamp(-10, 10) * d) >> 5);
            let step = ((ahead - 16) >> 4).clamp(0, 3) as u16;
            let cols = step + 2;
            let foot = horizon + ((depth * ahead) >> 7);
            if reserved + cols <= limit && x > 0 && x < 320 {
                reserved += cols;
                static OFFSET: [u16; 4] = [0, 2, 5, 9];
                let tile = LIGHTS - SAVED
                    + (if split { 14 } else { 0 })
                    + *OFFSET.get_unchecked(step as usize) as u32;
                draw(tile, 230, x - cols as i16 * 8, y + foot - 16, cols, 1);
            }
            lamp += 1;
        }
    }
    convoy(
        used as u16,
        lane as u16,
        turn as u16,
        limit,
        fine as u16,
        depth as u16,
        (y + horizon) as u16,
        if cockpit && !split { 34 } else { 0 },
    );
    let floor = y + height - 5;
    match p.view {
        0 => vehicle(160, floor, 39, p.steer as u16, id + p.brake, 189),
        _ => panel(id, y),
    }
    let row = id * 14;
    number(4, row, p.speed as u16);
    number(19, row, if p.place > 0 { p.place } else { pos });
    text(29, row, 2, &[49 + ((p.z >> 13).min(1)) as u8]);
    text(36, row, 1, &[49 + p.view as u8]);
    if LOTUS.time < 150 {
        let r = row + if split { 5 } else { 10 };
        text(
            16,
            r,
            1,
            if LOTUS.time < 50 {
                b"  3  "
            } else if LOTUS.time < 100 {
                b"  2  "
            } else {
                b"  1  "
            },
        );
    } else if LOTUS.time <= 151 {
        text(16, row + if split { 5 } else { 10 }, 0, b"\0\0\0\0\0");
    }
    if !split {
        let dial = instruments(id);
        text(6, 1, 2, &[48 + (dial >> 12) as u8]);
        let bars = if LOTUS.time < 150 && LOTUS.last & 48 == 16 {
            4
        } else {
            (dial >> 8) & 15
        };
        stride(32);
        addr(0x7002 + (12 << 5));
        for n in 0..10u16 {
            put(if n < bars {
                if n >= 8 {
                    0x3023
                } else {
                    0x2023
                }
            } else {
                32
            });
        }
        addr(0x7002 + (29 << 5));
        for n in 0..10u16 {
            put(if p.z < (10 - n) * 1700 { 0x1023 } else { 32 });
        }
        stride(1);
    }
    if p.place > 0 {
        text(14, row + 5, 1, b"FINISH  POS");
        number(26, row + 5, p.place);
    }
}
static DIST: [u8; 384] = {
    let mut a = [0u8; 384];
    let mut k = 0;
    while k < 384 {
        a[k] = (128 * 72 / (72 + k * 4)) as u8;
        k += 1;
    }
    a
};
static mut PREV: u16 = 0;
static mut CLOCK: ir68_3d::timeline::Pal = ir68_3d::timeline::Pal::new();
#[no_mangle]
pub unsafe extern "C" fn ir68_frame() {
    present();
    let now = read(0x100200 as *const u16);
    let delta = now.wrapping_sub(PREV).clamp(1, 2);
    PREV = now;
    let keys = (!read(0x300000 as *const u8)) as u16;
    let other = (!read(0x340000 as *const u8)) as u16;
    let edge = keys & !LOTUS.last;
    let next = other & !LOTUS.other;
    LOTUS.last = keys;
    LOTUS.other = other;
    engine(now, keys, other);
    FIRST = 1;
    if LOTUS.page == 2 {
        if edge != 0 {
            clear();
            LOTUS.page = 0;
        } else {
            draw(CREDITS, 4, 0, 0, 20, 14);
        }
    } else if LOTUS.page == 0 {
        if edge & 4 != 0 {
            LOTUS.course = if LOTUS.course == 0 {
                32
            } else {
                LOTUS.course - 1
            };
        }
        if edge & 8 != 0 {
            LOTUS.course = if LOTUS.course == 32 {
                0
            } else {
                LOTUS.course + 1
            };
        }
        if edge & 35 != 0 {
            LOTUS.players = 3 - LOTUS.players;
        }
        draw(TITLE, 4, 0, 0, 20, 8);
        text(7, 17, 1, b"A  PLAY      B  PLAYERS");
        text(7, 19, 0, b"COURSE  <     >     P");
        number(17, 19, LOTUS.course + 1);
        text(29, 19, 2, &[48 + LOTUS.players as u8]);
        text(7, 21, 0, b"C  CREDITS   D  HELP");
        text(7, 24, 2, b"RUST / IR68     V 0.8.23");
        if edge & 16 != 0 {
            start();
        } else if edge & 64 != 0 {
            clear();
            LOTUS.page = 2;
        } else if edge & 128 != 0 {
            clear();
            LOTUS.page = 3;
        }
    } else if LOTUS.page == 3 {
        text(8, 5, 1, b"LOTUS  /  THE TRIBUTE");
        text(6, 9, 0, b"A  GAS        B  BRAKE");
        text(6, 12, 0, b"C  CHANGE CAMERA");
        text(6, 15, 0, b"D  PAUSE      D  RESUME");
        text(6, 18, 0, b"PAUSE + B   MAIN MENU");
        text(6, 23, 2, b"PRESS A TO RETURN");
        if edge & 16 != 0 {
            clear();
            LOTUS.page = 0;
        }
    } else {
        if edge & 128 != 0 {
            LOTUS.pause ^= 1;
            text(
                16,
                6,
                1,
                if LOTUS.pause != 0 {
                    b"PAUSE"
                } else {
                    b"\0\0\0\0\0"
                },
            );
        }
        if LOTUS.pause != 0 {
            if edge & 32 != 0 {
                clear();
                LOTUS.page = 0;
            }
            return;
        }
        if (*car(0)).place != 0 && (LOTUS.players == 1 || (*car(1)).place != 0) {
            text(8, 3, 1, b"A  NEXT     B  MAIN MENU");
            if edge & 16 != 0 {
                LOTUS.course += 1;
                if LOTUS.course == 33 {
                    LOTUS.course = 0;
                }
                start();
                return;
            }
            if edge & 32 != 0 {
                clear();
                LOTUS.page = 0;
                return;
            }
        }
        let mut elapsed = delta;
        let mut changed = (edge | next) & 64 != 0;
        let mut button = edge;
        let mut button2 = next;
        while elapsed > 0 {
            elapsed -= 1;
            if !(*core::ptr::addr_of_mut!(CLOCK)).advance() {
                continue;
            }
            changed = true;
            LOTUS.time = LOTUS.time.saturating_add(1);
            write(core::ptr::addr_of_mut!(LOTUS.moving), 1);
            if LOTUS.time >= 150 {
                for j in (LOTUS.players..20).rev() {
                    rival(j);
                }
            }
            drive(0, keys, button);
            if LOTUS.players == 2 {
                drive(1, other, button2);
            }
            button = 0;
            button2 = 0;
            if LOTUS.time >= 150 {
                resolve();
            }
            write(core::ptr::addr_of_mut!(LOTUS.moving), 0);
        }
        if button & 64 != 0 {
            let c = &mut *car(0);
            c.view += 1;
            if c.view == 3 {
                c.view = 0;
            }
        }
        if button2 & 64 != 0 && LOTUS.players == 2 {
            let c = &mut *car(1);
            c.view += 1;
            if c.view == 3 {
                c.view = 0;
            }
        }
        if !changed {
            return;
        }

        if LOTUS.players == 2 {
            render(0);
            while FIRST < 95 {
                *core::ptr::addr_of_mut!(YLIST)
                    .cast::<u16>()
                    .add((FIRST - 1) as usize) = 0;
                FIRST += 1;
            }
            render(1);
        } else {
            render(0);
        }
    }
    let end = if LOTUS.page == 1 && LOTUS.players == 1 {
        106
    } else {
        188
    };
    let mut i = (FIRST - 1) as usize;
    let list = core::ptr::addr_of_mut!(YLIST).cast::<u16>();
    while i < end {
        *list.add(i) = 0;
        i += 1;
    }
    READY = true;
}

// The bus carries a target, never a waveform. Each driver owns two FM
// channels. Observe the last completed physics step, including collisions.
#[inline(never)]
unsafe extern "C" fn engine(now: u16, keys: u16, other: u16) {
    // One byte per refresh, also on the starting grid and in pause.
    let msg = if LOTUS.page != 1 {
        motor::STOP
    } else if LOTUS.pause != 0 {
        6 // freeze the score, silence both engines
    } else if LOTUS.time == 0 {
        if LOTUS.course == 24 {
            5
        } else {
            4
        }
    } else {
        // Keep the low-bit mask explicit. On this m68k backend a conditional
        // select could lower to SEQ (0xff), losing the final AND 1.
        let id = now & LOTUS.players.wrapping_sub(1) & 1;
        let p = &*car(id);
        let key = if id == 0 { keys } else { other };
        let gas = key & 48 == 16;
        let level = if p.place != 0 {
            motor::PARK
        } else if LOTUS.time < 150 {
            if gas {
                motor::IDLE + motor::LOAD + motor::BLIP
            } else {
                motor::IDLE
            }
        } else {
            let rev = motor::IDLE + instruments(id) as u8;
            if gas {
                rev + motor::LOAD
            } else {
                rev
            }
        };
        level | ((id as u8) << 7)
    };
    write(0x320000 as *mut u8, msg);
}
