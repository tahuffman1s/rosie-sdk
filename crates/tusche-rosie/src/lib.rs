//! Rosie's display as a [Tusche](tusche) panel: the kinds of update Tusche knows, as
//! the display's waveforms; and Tusche's canvas over Rosie's. And the other way round
//! ([`sim`]): what Rosie sends to its display, shown on Tusche's simulated panel, for tests
//! that ask what would be seen and not only what was sent.

pub mod sim;

use rosie_app::rosie_platform::{DisplayCaps, Frame, Rect, Refresh, Waveform};
use rosie_app::Ctx;
use tusche::{Mode, Panel, Refused, Update};

/// The display's quickest mode of two levels: the fast one where the panel has it.
pub fn quickest(cx: &mut Ctx) -> Waveform {
    if cx.platform_mut().display.caps().fast {
        Waveform::Fast
    } else {
        Waveform::A2
    }
}

/// The mode for a tile's first change after it was shown in greys, on a display that has no
/// direct mode now: the quick modes drive a dot only from black or white, so that change
/// goes in the two-level mode that drives from greys too. (The direct one does as well.)
pub fn leaving(quick: Waveform) -> Waveform {
    if matches!(quick, Waveform::A2 | Waveform::Fast) {
        Waveform::Du
    } else {
        quick
    }
}

/// Draw on Rosie's canvas with Tusche's: its shapes and letters, on the same dots.
pub fn on<R>(
    canvas: &mut rosie_app::rosie_ui::canvas::Canvas,
    draw: impl FnOnce(&mut tusche::Canvas) -> R,
) -> R {
    let mut c =
        tusche::Canvas::with_pixels(core::mem::take(&mut canvas.pixels), canvas.width as usize);
    let done = draw(&mut c);
    canvas.pixels = c.into_pixels();
    done
}

/// The kind of update a waveform of Rosie's display is, to Tusche: the other way from
/// [`Display::waveform`]. (`A2`, `Fast` and `Direct` where the panel has no direct mode
/// are all the quick mode; `Init` flashes.)
pub fn mode(waveform: Waveform, full: bool) -> Mode {
    match waveform {
        Waveform::A2 | Waveform::Fast => Mode::Quick,
        Waveform::Direct => Mode::Direct,
        Waveform::TopUp => Mode::TopUp,
        Waveform::Du4 => Mode::Quick4,
        Waveform::Du => Mode::Mono,
        Waveform::Gl16 if !full => Mode::Grey,
        Waveform::Gl16 | Waveform::Gc16 | Waveform::Init => Mode::Flash,
    }
}

/// The display's limits and times as Tusche's, where the display knows them
/// ([`DisplayCaps::times`]: eros's driver says; they grow as the panel cools, so ask again
/// now and then). For [`tusche::Pace::of`] and `Options::with_profile`. A mode the
/// display has not got now is given Tusche's usual guess, which nothing then uses.
pub fn profile(caps: &DisplayCaps) -> Option<tusche::Profile> {
    let t = caps.times?;
    let mut p = tusche::Profile::new(t.max_updates as usize, t.quick_ms as u64, t.grey_ms as u64);
    if t.direct_ms > 0 {
        p = p.with_direct_ms(t.direct_ms as u64);
    }
    if t.top_up_ms > 0 {
        p = p.with_top_up_ms(t.top_up_ms as u64);
    }
    Some(p)
}

/// A top-up for a presenter's options (`Options::top_up`) where the display has one now,
/// with the display's own times: a tile is topped up when its dots have had the time
/// the panel's quick mode really takes, which is longer than a game paces its tiles by.
/// `None` where the display has none (as eros's driver comes: its `top_up` setting), and
/// a presenter then keeps no count for it. Ask at every flush, or now and then: the
/// answer is the display's own, kept for a few seconds.
///
/// ```ignore
/// show.set_options(Options { top_up: tusche_rosie::top_up(cx), ..opts });
/// ```
pub fn top_up(cx: &mut Ctx) -> Option<tusche::present::TopUp> {
    let caps = cx.platform_mut().display.caps();
    if !caps.top_up {
        return None;
    }
    let own = tusche::present::TopUp::default();
    Some(match profile(&caps) {
        Some(p) => tusche::present::TopUp {
            turn_ms: p.quick_ms,
            takes_ms: p.top_up_ms,
            ..own
        },
        None => own,
    })
}

/// Rosie's rectangle as Tusche's.
pub fn to_tusche(r: Rect) -> tusche::Rect {
    tusche::Rect::new(r.x, r.y, r.w, r.h)
}

/// A Tusche rectangle as Rosie's.
pub fn rect(r: tusche::Rect) -> Rect {
    Rect::new(r.x, r.y, r.w, r.h)
}

/// Rosie's display, for a picture sent in `quick` while it moves.
pub struct Display<'a> {
    pub cx: &'a mut Ctx,
    pub quick: Waveform,
    /// The display has its direct mode now ([`Display::new`] asks it).
    pub direct: bool,
    /// The display has a top-up now (the same; eros's driver has one only where its
    /// `top_up` setting allows it, which it does not as it comes).
    pub top_up: bool,
}

impl<'a> Display<'a> {
    /// The display as it is now: whether it has its direct mode is asked here, so make
    /// one for every flush (the answer is the display's own, kept for a few seconds).
    /// So is whether it has a top-up.
    /// Tusche's presenter then sends what moves direct while it has, and in `quick` when
    /// it has not.
    pub fn new(cx: &'a mut Ctx, quick: Waveform) -> Display<'a> {
        let caps = cx.platform_mut().display.caps();
        Display {
            cx,
            quick,
            direct: caps.direct,
            top_up: caps.top_up,
        }
    }
}

impl Display<'_> {
    /// The waveform an update of a kind goes out in, and whether it is a full one.
    pub fn waveform(&self, mode: Mode) -> (Waveform, bool) {
        match mode {
            Mode::Quick => (self.quick, false),
            // Shown as the fast mode by the display itself where it has no direct one.
            Mode::Direct => (Waveform::Direct, false),
            Mode::Quick4 => (Waveform::Du4, false),
            Mode::Mono => (leaving(self.quick), false),
            Mode::Grey => (Waveform::Gl16, false),
            Mode::Flash => (Waveform::Gc16, true),
            // Driven only where the display has it; elsewhere it drives nothing.
            Mode::TopUp => (Waveform::TopUp, false),
            // A kind the display does not know: it says so (`supports`), so a presenter
            // does not send it. Shown as the quick mode, which drives no dot that is on
            // its side already.
            _ => (self.quick, false),
        }
    }
}

/// How Tusche is told that the display did not take a call. With the mode for moving
/// pictures on, a display that has no room says `WouldBlock` (`Display::game_mode`): the
/// same again a moment later. Anything else (no power, too cold, a fault of the device)
/// is not for want of room, and a presenter says so to its program (`Flush::Failed`).
pub fn refused(e: &std::io::Error) -> Refused {
    match e.kind() {
        std::io::ErrorKind::WouldBlock => Refused::Full,
        _ => Refused::Failed,
    }
}

/// As many rectangles as a call is taken to have without asking for memory: a presenter
/// sends a handful (`Pace::max_rects`, and those of a clean-up or a top-up).
const AT_ONCE: usize = 24;

impl Panel for Display<'_> {
    fn present(&mut self, frame: &tusche::Frame, updates: &[Update]) -> Result<(), Refused> {
        let refresh = |u: &Update| {
            let (waveform, full) = self.waveform(u.mode);
            Refresh {
                rect: rect(u.rect),
                waveform,
                full,
            }
        };
        // On the stack where they fit, so that a flush asks for no memory here either.
        let none = Refresh {
            rect: Rect::new(0, 0, 0, 0),
            waveform: self.quick,
            full: false,
        };
        let mut few = [none; AT_ONCE];
        let many: Vec<Refresh>;
        let list: &[Refresh] = if updates.len() <= AT_ONCE {
            for (slot, u) in few.iter_mut().zip(updates) {
                *slot = refresh(u);
            }
            &few[..updates.len()]
        } else {
            many = updates.iter().map(refresh).collect();
            &many
        };
        let frame = Frame {
            width: frame.width as u32,
            height: frame.height as u32,
            pixels: frame.pixels,
        };
        self.cx
            .platform_mut()
            .display
            .present(&frame, list)
            .map_err(|e| refused(&e))
    }

    fn supports(&self, mode: Mode) -> bool {
        match mode {
            Mode::Quick | Mode::Quick4 | Mode::Mono | Mode::Grey | Mode::Flash => true,
            Mode::Direct => self.direct,
            Mode::TopUp => self.top_up,
            // Nor any kind to come.
            _ => false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{Error, ErrorKind};

    #[test]
    fn the_displays_times_are_a_profile() {
        use rosie_app::rosie_platform::ModeTimes;
        assert_eq!(profile(&DisplayCaps::default()), None);
        let times = ModeTimes { quick_ms: 423, direct_ms: 211, top_up_ms: 141, grey_ms: 1411, max_updates: 64 };
        let p = profile(&DisplayCaps { times: Some(times), ..DisplayCaps::default() }).unwrap();
        assert_eq!((p.quick_ms, p.direct_ms, p.top_up_ms, p.grey_ms, p.max_updates), (423, 211, 141, 1411, 64));
        // Modes the display has not got: Tusche's guess of them.
        let p = profile(&DisplayCaps { times: Some(ModeTimes { direct_ms: 0, top_up_ms: 0, ..times }), ..DisplayCaps::default() }).unwrap();
        assert_eq!((p.direct_ms, p.top_up_ms), (211, 105));
    }

    #[test]
    fn a_display_without_room_is_full_and_any_other_error_a_failure() {
        let no_room = Error::new(ErrorKind::WouldBlock, "too many updates in flight");
        assert_eq!(refused(&no_room), Refused::Full);
        for kind in [
            ErrorKind::Other,
            ErrorKind::NotFound,
            ErrorKind::InvalidInput,
        ] {
            assert_eq!(refused(&Error::new(kind, "the panel")), Refused::Failed);
        }
    }
}
