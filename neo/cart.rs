#![no_std]
// MC68000. The IR68 startup enters ir68_frame after a vertical interrupt.
use core::ptr::{read_volatile as read, write_volatile as write};
include!("tiles.rs");
static COLORS: &[u8; 8192] = include_bytes!("pal.bin");
static TRACKS: &[u8; 8448] = include_bytes!("track.bin");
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
unsafe fn present() {
    if !READY {
        return;
    }
    let old = 190 - PAGE;
    addr(0x8200 + old);
    let mut i = 0;
    while i < 47 {
        put(0);
        put(0);
        put(0);
        put(0);
        i += 1;
    }
    addr(0x8200 + PAGE);
    let list = core::ptr::addr_of!(YLIST).cast::<u16>();
    i = 0;
    while i < 188 {
        put(*list.add(i));
        put(*list.add(i + 1));
        put(*list.add(i + 2));
        put(*list.add(i + 3));
        i += 4;
    }
    PAGE = old;
    READY = false;
}
unsafe fn draw(tile: u32, pal: u16, x: i16, y: i16, w: u16, h: u16) {
    let first = FIRST + PAGE - 1;
    let list = core::ptr::addr_of_mut!(YLIST)
        .cast::<u16>()
        .add((FIRST - 1) as usize);
    FIRST += w;
    let yy = ((504 - y) as u16) << 7 | h;
    let mut i = 0;
    while i < w {
        *list.add(i as usize) = yy;
        i += 1;
    }
    addr(0x8400 + first);
    let mut xx = (x as u16) << 7;
    i = 0;
    while i < w {
        put(xx);
        xx += 2048;
        i += 1;
    }
    let mut t = tile;
    i = 0;
    while i < w {
        addr((first + i) << 6);
        let mut j = 0;
        while j < h {
            put(t as u16);
            put((pal << 8) | ((t >> 16) as u16) << 4);
            t += 1;
            j += 1;
        }
        i += 1;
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
    let mut b = (v & 31) as i16;
    if b >= 14 {
        b -= 14
    } else if b >= 7 {
        b -= 7
    }
    b - 3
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
    LOTUS.page = 1;
    LOTUS.time = 0;
    LOTUS.rank = 0;
    LOTUS.pause = 0;
    let mut side = -41i16;
    for i in 0..20u16 {
        let p = &mut *car(i);
        *p = EMPTY;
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
const END: u16 = 16384;
unsafe extern "C" fn drive(i: u16, key: u16, edge: u16) {
    let p = &mut *car(i);
    let ai = i >= LOTUS.players;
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
        p.speed < 156 + ((i * 13) & 31) as i16 - bend.abs() * 4
    } else {
        key & 16 != 0
    };
    if !ai && key & 32 != 0 {
        p.speed -= 6;
        p.brake = 20
    } else if p.x.abs() > 108 && p.speed > 68 {
        p.speed -= 4;
        p.brake = 0
    } else if push {
        p.speed += if p.speed < 90 { 3 } else { 1 };
        p.brake = 0
    } else {
        p.speed -= 1;
        p.brake = 0
    }
    p.speed = p.speed.clamp(0, 230);
    if ai {
        let driver = &*car(0);
        let path = (((i + (p.z >> 10)) & 3) as i16 - 1).min(1) * 55;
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
        let force = (bend * (p.speed >> 4) * (p.speed >> 4) * 5) / 1024;
        p.x = (p.x + turn * 4 - force).clamp(-130, 130);
        p.z += ((p.speed as u16 + 8) >> 4).max(1);
        if p.z >= END {
            LOTUS.rank += 1;
            p.place = LOTUS.rank;
        }
    }
}
unsafe fn contacts(i: u16) -> u16 {
    let p = &mut *car(i);
    let mut rank = 1;
    let mut index = 0u16;
    while index < 20 {
        let j = index;
        index += 1;
        if j == i {
            continue;
        }
        let q = &mut *car(j);
        rank += (p.z - q.z) >> 15;
        let dz = ((p.z - q.z + 4096) & 8191) as i16 - 4096;
        if LOTUS.time >= 150
            && dz.abs() < 22
            && (p.x - q.x).abs() < 32
            && p.flash == 0
            && q.flash == 0
            && p.place == 0
            && q.place == 0
        {
            p.flash = 24;
            q.flash = 24;
            let bounce = if p.x < q.x { -19 } else { 19 };
            p.x = (p.x + bounce).clamp(-130, 130);
            q.x = (q.x - bounce).clamp(-130, 130);
            p.speed -= p.speed >> 2;
            q.speed -= q.speed >> 2;
        }
    }
    rank
}
unsafe extern "C" fn vehicle(x: i16, y: i16, kind: u16, angle: i16, paint: u16) {
    let tile = (kind * 21 + (angle.clamp(-10, 10) + 10) as u16) * 21;
    draw(CARS + tile as u32, 8 + paint, x - 56, y - 48, 7, 3)
}
static mut NEAR: [i16; 10] = [0; 10];
unsafe fn render(id: u16, pos: u16) {
    let p = *car(id);
    let split = LOTUS.players == 2;
    let y = if id == 0 { 0 } else { 112 };
    let height = if split { 112 } else { 224 };
    let t = sample(p.z);
    let k = t & 31;
    let turn = curve(t);
    let grade = if k >= 14 {
        1
    } else if k < 7 {
        -1
    } else {
        0
    };
    let lane = ((p.x + 8) >> 4).clamp(-8, 8);
    let tile = ((k * 17 + (8 + lane) as u16) * 4 + ((p.z >> 4) & 3)) as u32;
    let sky = SKIES + LOTUS.course as u32 * 140;
    if split {
        // Use the bottom of the panorama in both halves.
        for i in 0..20i16 {
            draw(sky + i as u32 * 7 + 4, 52 + LOTUS.course, i * 16, y, 1, 3);
        }
        draw(SPLIT + tile * 100, 88 + LOTUS.course, 0, y + 32, 20, 5);
    } else {
        draw(sky, 52 + LOTUS.course, 0, y, 20, 7);
        draw(ASPHALT + tile * 180, 88 + LOTUS.course, 0, y + 80, 20, 9);
    }
    let horizon = if split {
        47 + 4 * grade
    } else {
        96 + 10 * grade
    };
    let depth = height - horizon - 4;
    let cockpit = p.view == 2 || p.view == 3;
    let kind = t >> 5;
    for j in 0..(if cockpit { 1 } else { 2 }) {
        let d = (ir68_traffic::gap(0, 0, p.z + j * 83, 0) & 255) as i16;
        let u = 6 + (((d as u16) * (d as u16)) >> 9) as i16;
        let side = if ((p.z + j * 83) >> 8 ^ j) & 1 == 0 {
            -1
        } else {
            1
        };
        let x = 160 - lane * (u + 4) / 8 + turn * (128 - u) * (128 - u) / 512 + side * (u * 2 + 14);
        let sz = ((u >> 4) as u16).min(if split { 3 } else { 7 });
        let foot = horizon + ((depth * u) >> 7);
        if x >= -28 && x < 348 && (!split || id == 0 || foot >= (sz as i16 + 1) * 16) {
            draw(
                TREES + ((kind * 8 + sz) * 30) as u32,
                48 + kind,
                x - 40,
                y + foot - 96,
                5,
                6,
            );
        }
    }
    let gap = core::ptr::addr_of_mut!(NEAR).cast::<i16>();
    let order = gap.add(5).cast::<u16>();
    for j in 0..5 {
        write(gap.add(j), 1024);
    }
    let mut index = 0u16;
    while index < 20 {
        let j = index;
        index += 1;
        if id == j {
            continue;
        }
        let q = &*car(j);
        let dz = ((q.z - p.z + 4096) & 8191) as i16 - 4096;
        if dz < -7 || dz > 720 || (dz < 22 && (p.x - q.x).abs() < 34) {
            continue;
        }
        let mut l = 4usize;
        if dz >= read(gap.add(4)) {
            continue;
        }
        while l > 0 && read(gap.add(l - 1)) > dz {
            write(gap.add(l), read(gap.add(l - 1)));
            write(order.add(l), read(order.add(l - 1)));
            l -= 1;
        }
        write(gap.add(l), dz);
        write(order.add(l), j);
    }
    let mut l = if cockpit { 3 } else { 5 };
    while l > 0 {
        l -= 1;
        let dz = read(gap.add(l));
        if dz > 720 {
            continue;
        }
        let j = read(order.add(l));
        let q = &*car(j);
        let d = *DIST.get_unchecked(((dz.max(0) as u16) >> 2) as usize) as i16;
        let x = 160 + ((q.x - lane * 16) * (d + 4) >> 7) + turn * (128 - d) * (128 - d) / 512;
        let foot = horizon + ((depth * d) >> 7);
        let mut step = (d >> 4) as u16;
        if p.view == 1 {
            step = (step * 3) >> 2;
        }
        let yaw = ((lane * 16 - q.x) >> 4) + (turn * (128 - d) >> 6) + q.steer / 4;
        if x > -40 && x < 360 {
            vehicle(x, y + foot, step, yaw, j + q.brake);
        }
    }
    let floor = y + height - 5;
    match p.view {
        0 | 1 => vehicle(
            160,
            floor,
            if p.view == 0 { 8 } else { 6 },
            p.steer,
            id + p.brake,
        ),
        4 => draw(OLD + ((p.steer + 4) * 18) as u32, 5, 112, floor - 48, 6, 3),
        _ => {
            let step = (p.speed >> 5).min(5);
            let index = if split { 12 } else { 0 };
            draw(
                NOSE + ((index + 6 * (p.view as i16 - 2) + step) * 80) as u32,
                5,
                0,
                y + height - 64,
                20,
                4,
            );
        }
    }
    let row = id * 14;
    text(0, row, 0, b" P1     KM/H   POS       LAP    CAM     ");
    text(2, row, 2, &[49 + id as u8]);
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
        let gear = if p.speed < 66 {
            1
        } else if p.speed < 104 {
            2
        } else if p.speed < 142 {
            3
        } else if p.speed < 180 {
            4
        } else {
            5
        };
        text(0, 1, 0, b" GEAR   RPM             FUEL           ");
        text(6, 1, 2, &[48 + gear as u8]);
        let rev = (p.speed - ((gear - 1) * 38)).max(0) as u16;
        stride(32);
        addr(0x7002 + (12 << 5));
        for n in 0..10u16 {
            put(if rev > n * 8 {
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
static mut FRACTION: u16 = 0;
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
        text(7, 24, 2, b"RUST / IR68     V 0.8.7");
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
        FRACTION += delta * 5;
        let mut button = edge;
        let mut button2 = next;
        while FRACTION >= 6 {
            FRACTION -= 6;
            LOTUS.time = LOTUS.time.saturating_add(1);
            drive(0, keys, button);
            drive(1, other, button2);
            button = 0;
            button2 = 0;
            for j in 2..20 {
                drive(j, 0, 0);
            }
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
        let place = contacts(0);
        if LOTUS.players == 2 {
            let second = contacts(1);
            render(0, place);
            render(1, second);
        } else {
            render(0, place);
        }
    }
    let mut i = (FIRST - 1) as usize;
    let list = core::ptr::addr_of_mut!(YLIST).cast::<u16>();
    while i < 188 {
        *list.add(i) = 0;
        i += 1;
    }
    READY = true;
}
