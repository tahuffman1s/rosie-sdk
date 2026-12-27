//! Rosie's display as a [Tusche](tusche) panel: the kinds of update Tusche knows, as
//! the display's waveforms; and Tusche's canvas over Rosie's. And the other way round
//! ([`sim`]): what Rosie sends to its display, shown on Tusche's simulated panel, for tests
//! that ask what would be seen and not only what was sent.

pub mod sim;

use rosie_app::rosie_platform::{Frame, Rect, Refresh, Waveform};
use rosie_app::Ctx;
use tusche::{Full, Mode, Panel, Update};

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
        Waveform::Du4 => Mode::Quick4,
        Waveform::Du => Mode::Mono,
        Waveform::Gl16 if !full => Mode::Grey,
        Waveform::Gl16 | Waveform::Gc16 | Waveform::Init => Mode::Flash,
    }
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
}

impl<'a> Display<'a> {
    /// The display as it is now: whether it has its direct mode is asked here, so make
    /// one for every flush (the answer is the display's own, kept for a few seconds).
    /// Tusche's presenter then sends what moves direct while it has, and in `quick` when
    /// it has not.
    pub fn new(cx: &'a mut Ctx, quick: Waveform) -> Display<'a> {
        let direct = cx.platform_mut().display.caps().direct;
        Display { cx, quick, direct }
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
            // A kind the display does not have (a top-up, so far): it says so
            // (`supports`), so a presenter does not send it. Shown as the quick mode,
            // which drives no dot that is on its side already.
            _ => (self.quick, false),
        }
    }
}

impl Panel for Display<'_> {
    fn present(&mut self, frame: &tusche::Frame, updates: &[Update]) -> Result<(), Full> {
        let list: Vec<Refresh> = updates
            .iter()
            .map(|u| {
                let (waveform, full) = self.waveform(u.mode);
                Refresh {
                    rect: rect(u.rect),
                    waveform,
                    full,
                }
            })
            .collect();
        let frame = Frame {
            width: frame.width as u32,
            height: frame.height as u32,
            pixels: frame.pixels,
        };
        self.cx
            .platform_mut()
            .display
            .present(&frame, &list)
            .map_err(|_| Full)
    }

    fn supports(&self, mode: Mode) -> bool {
        match mode {
            Mode::Quick | Mode::Quick4 | Mode::Mono | Mode::Grey | Mode::Flash => true,
            Mode::Direct => self.direct,
            // The driver has no top-up (tusche, docs/top-up.md), nor any kind to come.
            _ => false,
        }
    }
}
