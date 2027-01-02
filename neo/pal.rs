//! Amiga benchmark, 50 Hz. Positions are in 1/65536 of a segment.
//! Only observed scalar calibration data are needed at build time.
pub const FINAL: [u16; 5] = [15701, 25685, 38528, 51200, 63488];
const POWER: [i16; 63] = [
    25, 25, 30, 30, 35, 35, 40, 40, 44, 48, 52, 56, 60, 64, 68, 72, 75, 78, 81, 84, 86, 88, 90, 92,
    94, 95, 96, 96, 96, 96, 95, 94, 92, 90, 88, 86, 84, 81, 78, 75, 72, 68, 64, 60, 56, 52, 48, 44,
    40, 36, 32, 28, 24, 20, 16, 12, 8, 4, 0, -5, -10, -15, -20,
];
const fn drag(i: usize) -> i16 {
    -(match i {
        0..=31 => 5 + 5 * (i as i16 / 8),
        32..=35 => 25,
        36..=39 => 30,
        40..=43 => 40,
        44..=47 => 45,
        48..=55 => 50 + 5 * ((i as i16 - 48) / 2),
        _ => 70 + 5 * (i as i16 - 56),
    })
}
const fn forces() -> [i16; 640] {
    let mut tab = [0; 640];
    let mut j = 0;
    while j < 640 {
        let i = j & 63;
        if i < 63 {
            let tq = if j & 64 != 0 { POWER[i] } else { drag(i) };
            tab[j] = (tq as i32 * 3072 / (FINAL[j >> 7] as i32 / 2)) as i16;
        }
        j += 1;
    }
    tab
}
static FORCE: [i16; 640] = forces();

// Avoid division helpers on the 68000. Each entry is valid even while
// changing gear or after a contact. No original executable is embedded.
const fn scale(g: usize) -> [u16; 8192] {
    let mut a = [0; 8192];
    let mut i = 0;
    while i < 8192 {
        a[i] = (((i as u32) << 16) / FINAL[g] as u32) as u16;
        i += 1;
    }
    a
}
// Each individual index fits the signed word displacement of the 68000.
static GEARS: [&[u16; 8192]; 5] = [&scale(0), &scale(1), &scale(2), &scale(3), &scale(4)];
#[inline(always)]
fn revs(v: u16, gear: u16) -> u16 {
    unsafe { *GEARS.get_unchecked(gear as usize).get_unchecked(v as usize) }
}
#[inline(always)]
fn speed(r: u16, g: u16) -> u16 {
    ((r as u32 * unsafe { *FINAL.get_unchecked(g as usize) } as u32) >> 16) as u16
}
#[derive(Clone, Copy)]
pub struct Player {
    pub gear: u16,
    pub rpm: u16,
    pub lock: i16,
    pub x: i32,
    pub ground: i16,
    pub sample: i16,
    pub kick: i16,
    pub feedback: i16,
}
pub const START: Player = Player {
    gear: 0,
    rpm: 0,
    lock: 0,
    x: 0,
    ground: 0,
    sample: 0,
    kick: 0,
    feedback: 0,
};
#[inline(always)]
fn relax(v: i16) -> i16 {
    if v > 0 {
        v - 1
    } else if v < 0 {
        v + 1
    } else {
        0
    }
}
pub fn kph(v: u16) -> i16 {
    ((v as u32 * 2575) >> 16) as i16
}
impl Player {
    #[inline(never)]
    pub fn tick(&mut self, old: u16, key: u16, slope: i16) -> u16 {
        let mut v = old as i16;
        let mut angle = self.lock + self.feedback;
        if self.kick == 0 {
            if key & 4 != 0 {
                angle -= 2;
            }
            if key & 8 != 0 {
                angle += 2;
            }
            let bin = revs(old, self.gear).min(7999) >> 7;
            let block = self.gear * 128 + ((key & !(key >> 1) & 16) << 2);
            v += unsafe { *FORCE.get_unchecked((block + bin) as usize) };
        }
        self.lock = relax(angle).clamp(-32, 32);
        self.feedback = relax(self.feedback);
        self.kick = relax(self.kick);
        let x = self.ground;
        if !(-224..224).contains(&x) {
            v -= v >> 7;
        } else if !(-208..208).contains(&x) {
            v -= v >> 8;
        }
        v += slope;
        if key & 32 != 0 {
            v -= 48;
        }
        let mut g = self.gear;
        let mut r = revs(v.clamp(426, 8191) as u16, g).clamp(1000, 7999);
        let mut out = speed(r, g);
        let candidate = if r > self.rpm && r >= 4000 && g < 4 {
            g + 1
        } else if r <= self.rpm && r < 2500 && g > 0 {
            g - 1
        } else {
            g
        };
        if candidate != g {
            let next = revs(out, candidate);
            if (1000..7999).contains(&next) {
                r = next;
                g = candidate;
                out = speed(r, g);
            }
        }
        self.rpm = r;
        self.gear = g;
        out
    }
    #[inline(always)]
    pub fn travel(&mut self, out: u16, gas: bool, curve: i16) {
        let radius = if gas || out < 2560 {
            (out + 2560) >> 1
        } else {
            out
        };
        let sideways = if self.kick != 0 {
            (self.kick as i32) << 15
        } else {
            self.lock as i32 * radius as i32 * 5
        };
        let next = self.x + sideways + curve as i32 * 24 * out as i32;
        // The negative stop retains the high fractional end of its cell.
        self.x = if next < -(384 << 16) {
            -(383 << 16) - 1
        } else {
            next.min(384 << 16)
        };
    }
}
