//! A whole interface turned in quarter turns. A program draws, plans and hit-tests in its
//! own upright coordinates (a `w` x `h` canvas, landscape when turned by 90 or 270 degrees);
//! the frame and the refresh rects are turned to the panel just before `present`, and touch
//! positions are turned to the interface just after the input is read.
//!
//! Conventions (the panel is the display as `Display::size` reports it: 825 x 1200 portrait):
//! - [`Rotation::R90`]: the UI is turned 90 degrees clockwise on the panel, its top along the
//!   panel's right edge. The reader holds the device turned 90 degrees counterclockwise (the
//!   bottom bezel with the page keys on the right).
//! - [`Rotation::R180`]: upside down.
//! - [`Rotation::R270`]: the UI's top along the panel's left edge (page keys on the left).
//!
//! Rosie turns itself this way. A store app draws on the panel in portrait, and Rosie goes
//! back to portrait while one runs; what the user chose is `rosie_app::prefs::orientation`.
use std::io;

use crate::canvas::Canvas;
use rosie_platform::{Display, Event, Frame, Key, Rect, Refresh};

/// A quarter-turn rotation of the UI on the panel (see the module doc for the conventions).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Rotation {
    #[default]
    R0,
    R90,
    R180,
    R270,
}

impl Rotation {
    pub const ALL: [Rotation; 4] = [Rotation::R0, Rotation::R90, Rotation::R180, Rotation::R270];

    pub fn quarter_turns(self) -> u8 {
        match self {
            Rotation::R0 => 0,
            Rotation::R90 => 1,
            Rotation::R180 => 2,
            Rotation::R270 => 3,
        }
    }

    pub fn from_quarter_turns(n: u8) -> Rotation {
        Rotation::ALL[(n % 4) as usize]
    }

    pub fn degrees(self) -> u32 {
        self.quarter_turns() as u32 * 90
    }

    pub fn is_landscape(self) -> bool {
        matches!(self, Rotation::R90 | Rotation::R270)
    }

    /// The next rotation clockwise (the Rotate tile).
    pub fn next(self) -> Rotation {
        Rotation::from_quarter_turns(self.quarter_turns() + 1)
    }

    /// The UI's size for a panel of `pw` x `ph`.
    pub fn ui_size(self, pw: u32, ph: u32) -> (u32, u32) {
        if self.is_landscape() { (ph, pw) } else { (pw, ph) }
    }
}

/// Auto-rotate or one fixed rotation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    Auto,
    Fixed(Rotation),
}

impl Mode {
    pub fn pref_value(self) -> &'static str {
        match self {
            Mode::Auto => "auto",
            Mode::Fixed(Rotation::R0) => "portrait",
            Mode::Fixed(Rotation::R90) => "landscape",
            Mode::Fixed(Rotation::R180) => "portrait-inverted",
            Mode::Fixed(Rotation::R270) => "landscape-inverted",
        }
    }

    pub fn parse(s: &str) -> Option<Mode> {
        Some(match s.trim() {
            "auto" => Mode::Auto,
            "portrait" => Mode::Fixed(Rotation::R0),
            "landscape" => Mode::Fixed(Rotation::R90),
            "portrait-inverted" => Mode::Fixed(Rotation::R180),
            "landscape-inverted" => Mode::Fixed(Rotation::R270),
            _ => return None,
        })
    }
}

/// UI point of a `w` x `h` UI turned by `rot` -> the panel point.
pub fn to_panel(rot: Rotation, w: u32, h: u32, x: i32, y: i32) -> (i32, i32) {
    let (w, h) = (w as i32, h as i32);
    match rot {
        Rotation::R0 => (x, y),
        Rotation::R90 => (h - 1 - y, x),
        Rotation::R180 => (w - 1 - x, h - 1 - y),
        Rotation::R270 => (y, w - 1 - x),
    }
}

/// Panel point -> the point of the `w` x `h` UI (inverse of [`to_panel`]).
pub fn to_ui(rot: Rotation, w: u32, h: u32, x: i32, y: i32) -> (i32, i32) {
    let (w, h) = (w as i32, h as i32);
    match rot {
        Rotation::R0 => (x, y),
        Rotation::R90 => (y, h - 1 - x),
        Rotation::R180 => (w - 1 - x, h - 1 - y),
        Rotation::R270 => (w - 1 - y, x),
    }
}

/// A rect of the `w` x `h` UI as the panel rect that covers the same pixels.
pub fn rect(rot: Rotation, r: Rect, w: u32, h: u32) -> Rect {
    let (w, h) = (w as i32, h as i32);
    let (rw, rh) = (r.w as i32, r.h as i32);
    match rot {
        Rotation::R0 => r,
        Rotation::R90 => Rect::new(h - r.y - rh, r.x, r.h, r.w),
        Rotation::R180 => Rect::new(w - r.x - rw, h - r.y - rh, r.w, r.h),
        Rotation::R270 => Rect::new(r.y, w - r.x - rw, r.h, r.w),
    }
}

/// A touch event as the UI sees it (`w` x `h` is the UI's size).
pub fn event(rot: Rotation, w: u32, h: u32, ev: Event) -> Event {
    match ev {
        Event::Touch { id, phase, x, y, time_ms } if rot != Rotation::R0 => {
            let (x, y) = to_ui(rot, w, h, x, y);
            Event::Touch { id, phase, x, y, time_ms }
        }
        e => e,
    }
}

/// The page key the reader means. The built-in page keys sit on the bottom bezel, Back on
/// the left in portrait (to be confirmed on the device). A key keeps its meaning by where
/// it is as the reader sees it: left or upper is Back, right or lower is Forward. Turned
/// to R180 or R90 (the key that was on the left is then on the right / lower) the two
/// swap; R270 keeps them. Only `Event::Key` goes through here: USB keyboards are
/// `Event::Typed` and mean the same in any rotation. Page-turn pedals and presenters also
/// arrive as `Event::Key`, indistinguishable from the bezel keys, so they swap with them.
pub fn page_key(rot: Rotation, key: Key) -> Key {
    let swap = matches!(rot, Rotation::R90 | Rotation::R180);
    match key {
        Key::PageBack if swap => Key::PageForward,
        Key::PageForward if swap => Key::PageBack,
        k => k,
    }
}

/// The UI frame as the panel's portrait frame, `pw` x `ph` (a new buffer).
pub fn turn_pixels(rot: Rotation, c: &Canvas) -> Vec<u8> {
    turn(rot, &c.pixels, c.width, c.height)
}

/// The same for pixels that are not a canvas's own: `src` is `w` x `h`.
pub fn turn(rot: Rotation, src: &[u8], w: u32, h: u32) -> Vec<u8> {
    let (w, h) = (w as usize, h as usize);
    let mut dst = vec![255u8; w * h];
    match rot {
        Rotation::R0 => dst.copy_from_slice(src),
        Rotation::R180 => {
            for (d, s) in dst.iter_mut().zip(src.iter().rev()) {
                *d = *s;
            }
        }
        // Panel is h wide, w tall. UI (x, y) -> (h-1-y, x).
        Rotation::R90 => {
            for y in 0..h {
                let col = h - 1 - y;
                for x in 0..w {
                    dst[x * h + col] = src[y * w + x];
                }
            }
        }
        // UI (x, y) -> (y, w-1-x).
        Rotation::R270 => {
            for y in 0..h {
                for x in 0..w {
                    dst[(w - 1 - x) * h + y] = src[y * w + x];
                }
            }
        }
    }
    dst
}

/// `display.present`, turned to the panel. What goes out in a mode of two levels is sent
/// with its greys as dots ([`crate::refresh::dots`]).
pub fn present(display: &mut dyn Display, rot: Rotation, c: &Canvas, plan: &[Refresh]) -> io::Result<()> {
    let dotted = crate::refresh::dots(&c.pixels, c.width, c.height, plan);
    let pixels = dotted.as_deref().unwrap_or(&c.pixels);
    if rot == Rotation::R0 {
        return display.present(&Frame { width: c.width, height: c.height, pixels }, plan);
    }
    let px = turn(rot, pixels, c.width, c.height);
    let (pw, ph) = if rot.is_landscape() { (c.height, c.width) } else { (c.width, c.height) };
    let frame = Frame { width: pw, height: ph, pixels: &px };
    let plan: Vec<Refresh> = plan.iter().map(|r| Refresh { rect: rect(rot, r.rect, c.width, c.height), ..*r }).collect();
    display.present(&frame, &plan)
}

#[cfg(test)]
mod tests {
    use super::*;
    use rosie_platform::TouchPhase;

    #[test]
    fn points_round_trip_and_land_on_the_panel_corners() {
        // A 1200 x 825 landscape UI on the 825 x 1200 panel, and the portrait ones.
        for rot in Rotation::ALL {
            let (w, h) = rot.ui_size(825, 1200);
            for &(x, y) in &[(0, 0), (w as i32 - 1, 0), (0, h as i32 - 1), (w as i32 - 1, h as i32 - 1), (123, 77), (w as i32 / 2, h as i32 - 5)] {
                let (px, py) = to_panel(rot, w, h, x, y);
                assert!((0..825).contains(&px) && (0..1200).contains(&py), "{rot:?} ({x},{y}) -> ({px},{py})");
                assert_eq!(to_ui(rot, w, h, px, py), (x, y), "{rot:?}");
            }
        }
        // The UI's top-left corner: R90 at the panel's top-right (the top along the right edge),
        // R270 at the bottom-left.
        assert_eq!(to_panel(Rotation::R0, 825, 1200, 0, 0), (0, 0));
        assert_eq!(to_panel(Rotation::R90, 1200, 825, 0, 0), (824, 0));
        assert_eq!(to_panel(Rotation::R180, 825, 1200, 0, 0), (824, 1199));
        assert_eq!(to_panel(Rotation::R270, 1200, 825, 0, 0), (0, 1199));
        // The UI's top-right corner: down the panel's right edge for R90, up the left for R270.
        assert_eq!(to_panel(Rotation::R90, 1200, 825, 1199, 0), (824, 1199));
        assert_eq!(to_panel(Rotation::R270, 1200, 825, 1199, 0), (0, 0));
    }

    #[test]
    fn frame_and_rects_cover_the_same_pixels() {
        for rot in Rotation::ALL {
            let (w, h) = rot.ui_size(825, 1200);
            let mut c = Canvas::new(w, h);
            let marks = [(0, 0), (w as i32 - 1, 0), (0, h as i32 - 1), (w as i32 - 1, h as i32 - 1), (301, 207)];
            for &(x, y) in &marks {
                c.pixels[(y as u32 * w + x as u32) as usize] = 0;
            }
            let turned = turn_pixels(rot, &c);
            assert_eq!(turned.len(), 825 * 1200);
            assert_eq!(turned.iter().filter(|&&v| v == 0).count(), marks.len(), "{rot:?}");
            for &(x, y) in &marks {
                let (px, py) = to_panel(rot, w, h, x, y);
                assert_eq!(turned[(py * 825 + px) as usize], 0, "{rot:?} ({x},{y})");
            }
            // A rect: its pixels and the panel rect's pixels are the same set.
            let r = Rect::new(37, 11, 140, 59);
            let pr = rect(rot, r, w, h);
            assert_eq!(pr.w * pr.h, r.w * r.h);
            let mut inside = 0;
            for y in r.y..r.bottom() {
                for x in r.x..r.right() {
                    let (px, py) = to_panel(rot, w, h, x, y);
                    assert!(pr.contains(px, py), "{rot:?} ({x},{y}) -> ({px},{py}) outside {pr:?}");
                    inside += 1;
                }
            }
            assert_eq!(inside, pr.w * pr.h);
            // Touches come back the same way.
            let ev = Event::Touch { id: 1, phase: TouchPhase::Down, x: to_panel(rot, w, h, 301, 207).0, y: to_panel(rot, w, h, 301, 207).1, time_ms: 5 };
            assert_eq!(event(rot, w, h, ev), Event::Touch { id: 1, phase: TouchPhase::Down, x: 301, y: 207, time_ms: 5 });
        }
    }

    #[test]
    fn page_keys_keep_their_meaning_by_position() {
        use Key::*;
        for (rot, swapped) in [(Rotation::R0, false), (Rotation::R90, true), (Rotation::R180, true), (Rotation::R270, false)] {
            let (b, f) = if swapped { (PageForward, PageBack) } else { (PageBack, PageForward) };
            assert_eq!(page_key(rot, PageBack), b, "{rot:?}");
            assert_eq!(page_key(rot, PageForward), f, "{rot:?}");
            assert_eq!(page_key(rot, Home), Home);
        }
    }

    #[test]
    fn the_mode_is_written_as_it_is_read() {
        for m in [Mode::Auto, Mode::Fixed(Rotation::R0), Mode::Fixed(Rotation::R90), Mode::Fixed(Rotation::R180), Mode::Fixed(Rotation::R270)] {
            assert_eq!(Mode::parse(m.pref_value()), Some(m));
        }
        assert_eq!(Mode::parse("sideways"), None);
    }
}
