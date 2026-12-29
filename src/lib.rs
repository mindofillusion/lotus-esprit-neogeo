#![no_std]
pub const MENU: [&str; 4] = ["PLAY GAME", "SETTINGS", "GAME INFORMATION", "ABOUT"];
pub const CREDITS: [&str; 3] = [
    "BY SHAUN SOUTHERN",
    "AND ANDREW MORRIS",
    "NEOGEO VERSION: CHATGPT AND PIERRE C.",
];
pub const LEVELS: [&str; 4] = [
    "EASY 7 RACES",
    "MEDIUM 10 RACES",
    "HARD 15 RACES",
    "PRACTICE",
];
pub const TRACKS: [&str; 5] = ["FX", "01", "02", "03", "04"];
pub const CONTROLS: [&str; 3] = ["NEOGEO CTRL", "NORMAL CTRL", "ALTERNATE CTRL"];
pub const ROWS: [u16; 8] = [
    0x7107, 0x71aa, 0x71ad, 0x714e, 0x7150, 0x71b3, 0x7154, 0x7155,
];
const LETTERS: &[u8] = b" ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789";
#[no_mangle]
pub extern "C" fn cursor_fix(row: u16) -> u16 {
    0x70f2u16.wrapping_add(row.wrapping_mul(3))
}
#[no_mangle]
pub extern "C" fn label_fix(row: u16) -> u16 {
    0x7132u16.wrapping_add(row.wrapping_mul(3))
}
#[no_mangle]
pub extern "C" fn next_column(addr: u16) -> u16 {
    addr.wrapping_add(32)
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Page {
    Home,
    Track,
    Settings,
    Info,
    About,
}
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Key {
    Up,
    Down,
    Left,
    Right,
    A,
    B,
    Start,
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Setup {
    pub level: usize,
    pub two: bool,
    pub manual: [bool; 2],
    pub track: usize,
    pub names: [[u8; 8]; 2],
    pub controls: [usize; 2],
}
impl Setup {
    pub fn courses(&self) -> core::ops::Range<u8> {
        [0..7, 7..17, 17..32, 32..33][self.level].clone()
    }
    pub fn championship(&self) -> bool {
        self.level != 3
    }
}
#[derive(Clone, Copy)]
pub struct Panel {
    page: Page,
    row: usize,
    option: usize,
    setup: Setup,
    edit: Option<usize>,
    held: u16,
}
fn step(x: usize, n: usize, back: bool) -> usize {
    if back {
        (x + n - 1) % n
    } else {
        (x + 1) % n
    }
}
impl Default for Panel {
    fn default() -> Self {
        Self {
            page: Page::Home,
            row: 0,
            option: 0,
            edit: None,
            held: 0,
            setup: Setup {
                level: 0,
                two: false,
                manual: [false; 2],
                track: 1,
                names: [*b"PLAYER 1", *b"PLAYER 2"],
                controls: [0; 2],
            },
        }
    }
}
impl Panel {
    pub fn page(&self) -> Page {
        self.page
    }
    pub fn setup(&self) -> Setup {
        self.setup
    }
    pub fn editing(&self) -> Option<usize> {
        self.edit
    }
    pub fn selection(&self) -> usize {
        if self.page == Page::Settings {
            self.option
        } else {
            self.row
        }
    }
    pub fn home_cursor(&self) -> Option<u16> {
        (self.page == Page::Home).then(|| cursor_fix(self.row as u16))
    }
    /// Active-low P1 and start registers. Sample once per frame.
    pub fn sample(&mut self, joy: u8, starts: u8) -> Option<Setup> {
        use Key::*;
        let now = (!joy as u16 & 63) | ((!starts as u16 & 5) << 8);
        let edge = now & !self.held;
        self.held = now;
        for (mask, key) in [
            (0x500, Start),
            (32, B),
            (1, Up),
            (2, Down),
            (4, Left),
            (8, Right),
            (16, A),
        ] {
            if edge & mask != 0 {
                return self.press(key);
            }
        }
        None
    }
    pub fn press(&mut self, k: Key) -> Option<Setup> {
        use Key::*;
        if k == Start && matches!(self.page, Page::Track | Page::Settings | Page::Info) {
            self.edit = None;
            return Some(self.setup);
        }
        if let Some(i) = self.edit {
            let c = &mut self.setup.names[(self.option - 2) / 3][i];
            match k {
                A | B => self.edit = None,
                Left => self.edit = Some(i.saturating_sub(1)),
                Right => self.edit = Some((i + 1).min(7)),
                Up | Down => {
                    let pos = LETTERS.iter().position(|v| *v == *c).unwrap_or(0);
                    *c = LETTERS[step(pos, LETTERS.len(), k == Down)]
                }
                _ => {}
            }
            return None;
        }
        if k == B {
            self.page = Page::Home;
            return None;
        }
        let vertical = matches!(k, Up | Down);
        let s = &mut self.setup;
        match self.page {
            Page::Home if vertical => self.row = step(self.row, 4, k == Up),
            Page::Home if matches!(k, A | Start) => {
                self.page = [Page::Track, Page::Settings, Page::Info, Page::About][self.row];
                self.option = 0
            }
            Page::Settings if vertical => self.option = step(self.option, 8, k == Up),
            Page::Settings if matches!(k, A | Left | Right) => match self.option {
                0 => s.level = step(s.level, 4, k == Left),
                1 => s.two = !s.two,
                2 | 5 => self.edit = Some(0),
                3 | 6 => {
                    let i = (self.option - 3) / 3;
                    s.manual[i] = !s.manual[i]
                }
                _ => {
                    let i = (self.option - 4) / 3;
                    s.controls[i] = step(s.controls[i], 3, false)
                }
            },
            Page::Track if k == A => return Some(*s),
            Page::Track if matches!(k, Left | Right) => s.track = step(s.track, 5, k == Left),
            Page::About if k == A => self.page = Page::Home,
            _ => {}
        }
        None
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use Key::*;
    #[test]
    fn addresses() {
        for i in 0..4 {
            assert_eq!(cursor_fix(i), 0x7012 + 7 * 32 + i * 3);
            assert_eq!(label_fix(i), next_column(next_column(cursor_fix(i))))
        }
    }
    #[test]
    fn pages() {
        let mut p = Panel::default();
        for page in [Page::Track, Page::Settings, Page::Info, Page::About] {
            p.press(A);
            assert_eq!(p.page(), page);
            assert_eq!(p.home_cursor(), None);
            p.press(B);
            p.press(Down);
        }
        assert_eq!(p.selection(), 0);
        p.press(Up);
        assert_eq!(p.selection(), 3);
    }
    #[test]
    fn settings() {
        let mut p = Panel::default();
        for k in [
            Down, A, Left, Down, A, Up, Up, A, Up, A, B, Up, Start, Left, Left,
        ] {
            assert_eq!(p.press(k), None)
        }
        let s = p.press(A).unwrap();
        assert_eq!(s.courses(), 32..33);
        assert!(!s.championship());
        assert!(s.two);
        assert_eq!(s.controls, [0, 1]);
        assert_eq!(s.manual, [false, true]);
        assert_eq!(s.track, 4);
    }
    #[test]
    fn names() {
        let mut p = Panel::default();
        for k in [Down, A, Down, Down, A, Left, Up, Right, Down, B] {
            p.press(k);
        }
        assert_eq!(&p.setup().names[0], b"QKAYER 1");
        assert_eq!(p.editing(), None);
        assert_eq!(p.page(), Page::Settings);
    }
    #[test]
    fn held() {
        let mut p = Panel::default();
        p.sample(253, 255);
        p.sample(253, 255);
        assert_eq!(p.selection(), 1);
        p.sample(255, 255);
        p.sample(253, 255);
        assert_eq!(p.selection(), 2);
    }
    #[test]
    fn seasons() {
        let mut p = Panel::default();
        p.press(Down);
        p.press(A);
        let mut next = 0;
        for n in [7, 10, 15, 1] {
            let r = p.setup().courses();
            assert_eq!(r.start, next);
            next += n;
            assert_eq!(r.end, next);
            p.press(A);
        }
        assert_eq!(p.setup().level, 0);
    }
}

/// Neo Geo visible raster. duo is 0 for solo and 1 for split screen.
#[no_mangle]
pub extern "C" fn view_height(duo: u16) -> u16 {
    224u16.wrapping_sub(duo.wrapping_mul(112))
}
#[no_mangle]
pub extern "C" fn view_top(player: u16) -> u16 {
    player.wrapping_mul(112)
}
#[derive(Debug, PartialEq, Eq)]
pub struct View {
    pub y: u16,
    pub width: u16,
    pub height: u16,
}
impl Setup {
    pub fn view(&self, player: u16) -> Option<View> {
        if player > self.two as u16 {
            return None;
        }
        Some(View {
            y: view_top(player),
            width: 320,
            height: view_height(self.two as u16),
        })
    }
}
#[test]
fn solo_full_screen() {
    let mut p = Panel::default();
    for two in [false, true, false] {
        let s = p.setup();
        assert_eq!(s.two, two);
        assert_eq!(
            s.view(0),
            Some(View {
                y: 0,
                width: 320,
                height: if two { 112 } else { 224 }
            })
        );
        assert_eq!(
            s.view(1),
            two.then_some(View {
                y: 112,
                width: 320,
                height: 112
            })
        );
        assert!(s.view(2).is_none());
        if p.page() == Page::Home {
            p.press(Key::Down);
            p.press(Key::A);
            p.press(Key::Down);
        }
        p.press(Key::A);
    }
}
pub mod projection;
pub mod race;
