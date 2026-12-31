#![no_std]
// MC68000. The IR68 startup enters ir68_frame after a vertical interrupt.
use core::ptr::{read_volatile as read, write_volatile as write};
include!("tiles.rs");
mod body;
#[cfg(kit_ground_light)]
use ir68_3d::ground_light;
#[cfg(not(kit_ground_light))]
mod ground_light;
mod motor;
static COLORS: &[u8; 8192] = include_bytes!("pal.bin");
static TRACKS: &[u8; 8448] = include_bytes!("track.bin");
static PROFILE: &[u8; 135168] = include_bytes!("profile.bin");
include!("layout.rs");

#[repr(align(2))]
struct Words<const N: usize>([u8; N]);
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
        }
        show_view(PAGE, list);
        if LOTUS.players == 2 {
            show_view(PAGE + 94, list.add(94));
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
#[inline(always)]
fn curve(v: u16) -> i16 {
    (v & 7) as i16 - 3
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
    let mut side = -41i16;
    for i in 0..20u16 {
        let p = &mut *car(i);
        *p = EMPTY;
        *core::ptr::addr_of_mut!(SUBSTEP)
            .cast::<u16>()
            .add(i as usize) = 0;
        *core::ptr::addr_of_mut!(ORDER).cast::<u16>().add(i as usize) = 19 - i;
        p.x = side;
        side = -side;
        p.z = (i >> 1) * 62 + (i & 1);
        (*core::ptr::addr_of_mut!(PATHS)
            .cast::<ir68_race::Rival>()
            .add(i as usize))
        .tag = 0;
    }
}
const LINE: ir68_race::Driver = ir68_race::Driver {
    notice: 240,
    commit: 55,
    clearance: 34,
    dodge: 46,
    stride: 2,
    interval: 1,
};
static mut PATHS: [ir68_race::Rival; 20] = [ir68_race::Rival {
    tag: 0,
    lane: 0,
    goal: 0,
    cooldown: 0,
}; 20];
// Separate substeps keep the 16-byte Driver ABI used by IR68 contacts.
static mut SUBSTEP: [u16; 20] = [0; 20];
const END: u16 = 16384;
// Same cruise limits and lane targets for all rivals, evaluated offline.
static TARGETS: [u8; 160] = {
    let mut t = [0; 160];
    let mut i = 0;
    while i < 160 {
        t[i] =
            (156 + (((i >> 3) * 13) & 31) - ((i & 7) as i16 - 3).unsigned_abs() as usize * 4) as u8;
        i += 1;
    }
    t
};
static LANES: [i16; 4] = [-55, 0, 55, 55];
// Same centrifugal term as 0.8.10, tabulated for the 68000.
static FORCE: [i8; 112] = {
    let mut t = [0; 112];
    let mut k = 0;
    while k < 112 {
        let v = (k & 15) as i16;
        t[k] = (((k / 16) as i16 - 3) * v * v * 5 / 1024) as i8;
        k += 1;
    }
    t
};
#[inline(never)]
unsafe extern "C" fn drive<const AI: bool>(i: u16, key: u16, edge: u16) {
    let p = &mut *car(i);
    let ai = AI;
    if !ai && edge & 64 != 0 {
        p.view += 1;
        if p.view == 5 {
            p.view = 0;
        }
    }
    if LOTUS.time < 150 || p.place > 0 {
        return;
    }
    let bend = curve(sample(p.z));
    let mut turn = 0;
    let push = if ai {
        p.speed < *TARGETS.get_unchecked(((i << 3) + (bend + 3) as u16) as usize) as i16
    } else {
        key & 16 != 0
    };
    let index = p.speed as usize;
    let braking = !ai && key & 32 != 0;
    let step = if braking {
        motor::BRAKE + *motor::COAST.get_unchecked(index)
    } else if (p.x + body::ON_ROAD) as u16 > (2 * body::ON_ROAD) as u16 && p.speed > 68 {
        motor::GRASS
    } else if push {
        *motor::ACCEL.get_unchecked(index)
    } else {
        *motor::COAST.get_unchecked(index)
    };
    p.brake = if braking { 20 } else { 0 };
    // Low byte: fractional km/h. High byte: carry in sixteenths of z.
    let rem = core::ptr::addr_of_mut!(SUBSTEP)
        .cast::<u16>()
        .add(i as usize);
    let old = *rem;
    let part = (old & 255) as i16 + step;
    let speed = p.speed + (part >> 8);
    // Rivals always accelerate below 69 and coast from at most 187.
    // Contacts can only reduce speed, so they cannot touch either limit.
    p.speed = if ai { speed } else { speed.clamp(0, 230) };
    let distance = (old >> 8) + p.speed as u16;
    *rem = ((distance & 15) << 8)
        | if !ai && (speed < 0 || speed >= 230) {
            0
        } else {
            part as u16 & 255
        };
    if ai {
        let driver = &*car(0);
        let path = *LANES.get_unchecked(((i + (p.z >> 10)) & 3) as usize);
        let ai_state = &mut *core::ptr::addr_of_mut!(PATHS)
            .cast::<ir68_race::Rival>()
            .add(i as usize);
        let lane = LINE.step(
            ai_state,
            i + 1 + ((p.z >> 10) << 5),
            path,
            driver.x,
            (p.z - driver.z) & 8191,
        );
        if p.x < lane - 2 {
            turn = 1;
        } else if p.x > lane + 2 {
            turn = -1;
        }
    } else {
        if key & 4 != 0 {
            turn -= 1;
        }
        if key & 8 != 0 {
            turn += 1;
        }
    }
    if p.steer < turn * 4 {
        p.steer += 1;
    } else if p.steer > turn * 4 {
        p.steer -= 1;
    }
    if p.flash != 0 {
        p.flash -= 1;
    }
    if p.speed > 0 {
        let force = *FORCE.get_unchecked((((bend + 3) << 4) + (p.speed >> 4)) as usize) as i16;
        p.x = (p.x + turn * 4 - force).clamp(-130, 130);
        p.z += distance >> 4;
        if p.z >= END {
            LOTUS.rank += 1;
            p.place = LOTUS.rank;
        }
    }
}
// Precompute every combination of nose angles and longitudinal offsets.
// The hot path only needs a byte read, including for opposite steering.
static WIDTHS: [u8; 9 * 9 * 96] = {
    let mut table = [0u8; 9 * 9 * 96];
    let mut i = 0;
    while i < 9 * 9 * 96 {
        table[i] = body::clearance(
            (i % 96) as i16 - 48,
            (i / 864) as i16 - 4,
            ((i / 96) % 9) as i16 - 4,
            body::WIDTH,
        ) as u8;
        i += 1;
    }
    table
};
#[inline(always)]
unsafe fn space(gap: i16, right: i16, left: i16) -> i16 {
    let index = 3888 + right * 864 + left * 96 + gap;
    *WIDTHS.get_unchecked(index as usize) as i16
}
// Clamp the following car between its neighbours, in track order.
// When both sides close, fall back behind the blocking bumper and
// recheck the new interval. Never turn off contact during hit recovery.
#[inline(never)]
unsafe extern "C" fn fit(id: u16, cursor: u16, count: u16) {
    let order = core::ptr::addr_of!(ORDER).cast::<u16>();
    let p = &mut *car(id);
    let x = p.x;
    let human = id < LOTUS.players;
    let a = if human { p.steer } else { p.steer / 2 };
    let mut lo = -130i16;
    let mut hi = 130i16;
    let mut j = cursor;
    let mut left = count;
    loop {
        left -= 1;
        if j == 0 {
            j = 20;
        }
        j -= 1;
        let other = *order.add(j as usize);
        let q = &*car(other);
        let gap = ((q.z - p.z + 4096) & 8191) as i16 - 4096;
        if gap >= body::LENGTH {
            break;
        }
        if q.place != 0 || gap <= -body::LENGTH {
            if left == 0 {
                break;
            }
            continue;
        }
        let dx = x - q.x;
        if dx.abs() >= 100 {
            if left == 0 {
                break;
            }
            continue;
        }
        let b = if other < LOTUS.players {
            q.steer
        } else {
            q.steer / 2
        };
        if dx < 0 {
            hi = hi.min(q.x - space(-gap, b, a));
        } else {
            lo = lo.max(q.x + space(gap, a, b));
        }
        if lo > hi || lo > x + 14 || hi < x - 14 {
            let z = p.z.saturating_sub((body::LENGTH - gap) as u16);
            p.speed = p.speed.min(q.speed);
            if human && p.flash == 0 {
                p.flash = 24;
                p.speed -= p.speed >> 3;
            }
            if z == p.z {
                break;
            }
            p.z = z;
            if left + 1 == count {
                return;
            }
            lo = -130;
            hi = 130;
            left = count;
            j = cursor;
        }
        if left == 0 {
            break;
        }
    }
    p.x = x.max(lo).min(hi);
    if p.x != x && human && p.flash == 0 {
        p.flash = 24;
        p.speed -= p.speed >> 4;
    }
}
// Reuse the order of the previous tick. The last car of a lap can be
// immediately behind the first, so cut the circular list in an empty gap.
static mut ORDER: [u16; 20] = [0; 20];
#[inline(never)]
unsafe extern "C" fn resolve() {
    let order = core::ptr::addr_of_mut!(ORDER).cast::<u16>();
    let mut first = 0usize;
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
    if ((*car(*order.add(19))).z - (*car(*order)).z) & 8191 < 128 {
        while first < 19 {
            let a = (*car(*order.add(first))).z & 8191;
            let b = (*car(*order.add(first + 1))).z & 8191;
            first += 1;
            if a - b >= 128 {
                break;
            }
            if first == 19 {
                first = 0;
                break;
            }
        }
    }
    let mut cursor = first;
    let mut count = 0usize;
    while count < 20 {
        let id = *order.add(cursor);
        if count > 0 && (*car(id)).place == 0 {
            let prev = if cursor == 0 { 19 } else { cursor - 1 };
            let near = (*car(*order.add(prev))).z;
            if ((near - (*car(id)).z + 4096) & 8191) < 4096 + body::LENGTH as u16 {
                fit(id, cursor as u16, count as u16);
                // After a rear contact, a neighbour can pass the slowed
                // car. Keep resolved entries in depth order for the next one.
                let z = (*car(id)).z;
                let mut pos = cursor;
                while pos != first {
                    let k = if pos == 0 { 19 } else { pos - 1 };
                    let q = *order.add(k);
                    if ((z - (*car(q)).z + 4096) & 8191) <= 4096 {
                        break;
                    }
                    *order.add(pos) = q;
                    pos = k;
                }
                *order.add(pos) = id;
            }
        }
        cursor += 1;
        if cursor == 20 {
            cursor = 0;
        }
        count += 1;
    }
}
// Match the road atlas, with 16-bit intermediates even in the outer lanes.
#[inline(always)]
fn axis(lane: i16, fine: i16, turn: i16, d: i16) -> i16 {
    let s = 128 - d;
    let bend = ((((s * s) >> 4) * turn.abs()) + 64) >> 7;
    160 - fine - lane * d / 8 + if turn < 0 { -bend } else { bend }
}
// Use a single signed 16-bit projection for the tyre pose and its lights.
#[inline(never)]
extern "C" fn orientation(lane: u16, x: u16, turn: u16, d: u16, steer: u16) -> i16 {
    let lateral = (lane as i16 * 16 - x as i16) >> 4;
    let bend = (turn as i16 * (128 - d as i16)) >> 8;
    lateral + bend + steer as i16 / 4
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
static mut NEAR: [i16; VISIBLE * 2] = [0; VISIBLE * 2];
#[inline(never)]
unsafe extern "C" fn lamps(steer: u16, view: u16, split: u16, height: u16) {
    let split = split != 0;
    let horizon = height as i16;
    let steer = steer as i16;
    let pose = (steer + 4) as u16;
    let mut frame = pose;
    let center = if view == 4 {
        frame += 9;
        static ARCADE_SHIFT: [i16; 9] = [-27, -17, -10, -3, 0, 3, 10, 17, 27];
        *ARCADE_SHIFT.get_unchecked(pose as usize)
    } else {
        static CHASE_SHIFT: [i16; 9] = [-16, -12, -8, -4, 0, 4, 8, 12, 16];
        *CHASE_SHIFT.get_unchecked(pose as usize)
    };
    let tile = BEAMS - SAVED
        + if split {
            864 + frame as u32 * 16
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
        for i in 0..20 {
            rank += (z - (*car(i)).z) >> 15;
        }
        *slot = rank;
    }
    *slot
}
// Four sections of five columns by nine tiles, baked with the steering
// wheel in place. All tiles are in bank 0 before the compressed cars.
static COCKPIT: Words<{ 9 * 116 * 45 * 2 }> = Words(*include_bytes!("cockpit.bin"));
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
// Both forward cameras share the first 112 scanlines of player one's
// projection. Solo uses the remaining lines for the car interior.
#[inline(never)]
unsafe extern "C" fn panel(id: u16, y: i16) {
    let p = &*car(id);
    let duo = LOTUS.players == 2;
    let top = y + 80;
    let h = if duo { 2 } else { 9 };
    if p.view == 2 {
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
        motor::instrument(p.speed, gas) & 255
    };
    let speed = (p.speed as u16 + 2) >> 2;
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
        cockpit_section(9 * 56 + pose * 59 + speed, at + 640);
        cockpit_section(9 * 115 + pose, at + 960);
    }
}
unsafe fn render(id: u16) {
    let pos = position(id);
    let view_start = FIRST;
    let p = *car(id);
    let split = LOTUS.players == 2;
    let y = if id == 0 { 0 } else { 112 };
    let height = if split { 112 } else { 224 };
    let t = sample(p.z);
    let at = ((LOTUS.course as usize) << 12) | (((p.z as usize >> 3) & 1023) << 2);
    let spec = PROFILE.as_ptr().add(at);
    let aim = *spec as i8 as i16;
    let rise = *spec.add(1) as i8 as i16;
    let heading = ((*spec.add(2) as u16) << 8) | *spec.add(3) as u16;
    let clouds = *PARALLAX.0.as_ptr().cast::<u16>().add(heading as usize);
    let plane = SKIES - SAVED + LOTUS.course as u32 * 440;
    let sky = plane + ((clouds >> 4) * 7) as u32;
    let cockpit = p.view == 2 || p.view == 3;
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
    let idx = ((turn.abs() * 17 + 8 + side) * 4) as u16 + ((p.z >> 4) & 3);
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
        (if p.z & 64 == 0 { 88 } else { 128 }) + LOTUS.course + flag,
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
            lamps(p.steer as u16, p.view, split as u16, (y + horizon) as u16);
        }
    }

    let kind = t >> 5;
    let mut tree = 0;
    while tree < (if cockpit { 0 } else { 2 }) {
        let j = tree;
        tree += 1;
        let d = (ir68_traffic::gap(0, 0, p.z + j * 83, 0) & 255) as i16;
        let u = 6 + (((d as u16) * (d as u16)) >> 9) as i16;
        let side = if ((p.z + j * 83) >> 8 ^ j) & 1 == 0 {
            -1
        } else {
            1
        };
        let x = axis(lane, fine, turn, u) + side * (u * 2 + 14);
        let sz = ((u >> 4) as u16).min(if split { 3 } else { 7 });
        let foot = horizon + ((depth * u) >> 7);
        let trim = if sz < 2 {
            2
        } else if sz < 6 {
            1
        } else {
            0
        };
        if x >= -28 && x < 348 && (!split || id == 0 || foot >= (sz as i16 + 1) * 16) {
            draw(
                TREES - SAVED + ((kind * 8 + sz) * 30 + trim * 6) as u32,
                48 + kind,
                x - 40 + trim as i16 * 16,
                y + foot - 96,
                5 - trim * 2,
                6,
            );
        }
    }
    let gap = core::ptr::addr_of_mut!(NEAR).cast::<i16>();
    let order = gap.add(VISIBLE).cast::<u16>();
    let mut used = 0usize;
    let capacity = if split {
        if cockpit {
            3
        } else {
            5
        }
    } else {
        VISIBLE
    };
    // ORDER is already sorted by the solver. Walk it from the closest
    // rear quarter visible in this view towards the horizon.
    let sorted = core::ptr::addr_of!(ORDER).cast::<u16>();
    let mut at = 0usize;
    while at < 19 && *sorted.add(at) != id {
        at += 1;
    }
    let mut left = 19;
    while left > 0 {
        let next = if at == 19 { 0 } else { at + 1 };
        if (p.z - (*car(*sorted.add(next))).z) & 8191 > 7 {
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
        let dz = ((q.z - p.z + 7) & 8191) as i16 - 7;
        if dz > 720 {
            break;
        }
        if q.place != 0 {
            continue;
        }
        write(gap.add(used), dz);
        write(order.add(used), j);
        used += 1;
    }
    let mut l = used;
    let limit = view_start + 94
        - if cockpit {
            20
        } else if LOTUS.course == 24 {
            5
        } else {
            7
        };
    if LOTUS.course == 24 && !cockpit && (!split || used < 5) {
        // Light falls on the ground, behind all cars in the display list.
        let mut lamp = 0usize;
        while lamp < used && lamp < (if split { 1 } else { 2 }) {
            let dz = read(gap.add(lamp)).max(0);
            if dz > 220 {
                break;
            }
            let q = &*car(read(order.add(lamp)));
            let ahead = *DIST.get_unchecked(((dz + 42) >> 2) as usize) as i16;
            let d = *DIST.get_unchecked((dz >> 2) as usize) as i16;
            let yaw = orientation(
                lane as u16,
                q.x as u16,
                turn as u16,
                d as u16,
                q.steer as u16,
            );
            let x = axis(lane, fine, turn, d) + ((q.x * d) >> 7) + ((yaw.clamp(-10, 10) * d) >> 5);
            let step = ((ahead - 16) >> 4).clamp(0, 3) as u16;
            let cols = step + 2;
            let foot = horizon + ((depth * ahead) >> 7);
            if FIRST + cols + 10 <= limit && x > 0 && x < 320 {
                static OFFSET: [u16; 4] = [0, 2, 5, 9];
                let tile = LIGHTS - SAVED
                    + (if split { 14 } else { 0 })
                    + *OFFSET.get_unchecked(step as usize) as u32;
                draw(tile, 230, x - cols as i16 * 8, y + foot - 16, cols, 1);
            }
            lamp += 1;
        }
    }
    while l > 0 {
        l -= 1;
        let dz = read(gap.add(l));
        if dz > 720 {
            continue;
        }
        let j = read(order.add(l));
        let q = &*car(j);
        let d = *DIST.get_unchecked(((dz.max(0) as u16) >> 2) as usize) as i16;
        let x = axis(lane, fine, turn, d) + ((q.x * d) >> 7);
        let foot = horizon + ((depth * d) >> 7);
        let scale = if p.view == 1 { 31 } else { 39 };
        let size = ((d * scale + 64) >> 7).clamp(6, 39) as u16;
        // The instantaneous road tangent and the car's axle spacing use
        // the same sign, independently of position on the screen.
        let yaw = orientation(
            lane as u16,
            q.x as u16,
            turn as u16,
            d as u16,
            q.steer as u16,
        );
        if x > -48 && x < 368 {
            // Reserve the nearest car when a dashboard takes twenty columns.
            if l == 0
                || (cockpit && FIRST + 7 + 3 <= limit)
                || (!cockpit
                    && (if LOTUS.course == 24 {
                        l < 2 || FIRST + 14 <= limit
                    } else {
                        l < 3 || FIRST + 18 <= limit
                    }))
            {
                // Low traffic follows the 34 high-camera sizes, 21 poses
                // per size. In duo vehicle() already selects the low bank.
                let bank_size = if cockpit && !split { size + 34 } else { size };
                vehicle(x, y + foot, bank_size, yaw as u16, j + q.brake, limit);
            }
        }
    }
    let floor = y + height - 5;
    match p.view {
        0 | 1 => vehicle(
            160,
            floor,
            if p.view == 0 { 39 } else { 31 },
            p.steer as u16,
            id + p.brake,
            189,
        ),
        4 => vehicle_pose(
            160,
            floor,
            (((if split { ARCADE_DUO } else { ARCADE }) - CARS) / 21) as u16 + (p.steer + 4) as u16,
            id + p.brake,
            189,
        ),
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
        let dial = motor::instrument(p.speed, LOTUS.last & 48 == 16);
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
static DIST: [u8; 181] = {
    let mut a = [0u8; 181];
    let mut k = 0;
    while k < 181 {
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
        text(7, 24, 2, b"RUST / IR68     V 0.8.16");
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
            drive::<false>(0, keys, button);
            if LOTUS.players == 2 {
                drive::<false>(1, other, button2);
            }
            button = 0;
            button2 = 0;
            for j in LOTUS.players..20 {
                drive::<true>(j, 0, 0);
            }
            if LOTUS.time >= 150 {
                resolve();
            }
            write(core::ptr::addr_of_mut!(LOTUS.moving), 0);
        }
        if button & 64 != 0 {
            let c = &mut *car(0);
            c.view += 1;
            if c.view == 5 {
                c.view = 0;
            }
        }
        if button2 & 64 != 0 && LOTUS.players == 2 {
            let c = &mut *car(1);
            c.view += 1;
            if c.view == 5 {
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
        94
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
    let msg = if LOTUS.page != 1 || LOTUS.pause != 0 {
        motor::STOP
    } else {
        let id = if LOTUS.players == 2 { now & 1 } else { 0 };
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
            let rev = motor::IDLE + motor::instrument(p.speed, gas) as u8;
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
