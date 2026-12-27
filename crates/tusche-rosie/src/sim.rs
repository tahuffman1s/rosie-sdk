//! What Rosie sends to its display, on Tusche's simulated panel ([`tusche::sim`]): dots
//! that take time to turn, a quick mode that is blind to greys and leaves shadows. A test
//! of a refresh policy (`rosie_ui::refresh::Planner`, a game's sender) gives it every
//! frame and list of refreshes as the display would get them, with the time, and then
//! asks what an eye would see.
//!
//! ```
//! use rosie_app::rosie_platform::{Rect, Refresh, Waveform};
//! let mut panel = tusche_rosie::sim::Panel::new(64, 32);
//! let mut frame = vec![255u8; 64 * 32];
//! frame[..64 * 8].fill(0);
//! panel.show(&frame, &[Refresh { rect: Rect::new(0, 0, 64, 32), waveform: Waveform::Gl16, full: false }], 0);
//! assert_eq!(panel.wrong(&frame, 5000), 0);
//! ```

use rosie_app::rosie_platform::{Rect, Refresh};
use tusche::sim::SimPanel;
use tusche::{Frame, Panel as _, Profile, Update};

/// A simulated panel that takes Rosie's refreshes.
pub struct Panel {
    pub sim: SimPanel,
    width: usize,
}

impl Panel {
    /// A panel of `width` by `height` pixels, white and at rest, without a direct mode.
    pub fn new(width: u32, height: u32) -> Panel {
        Panel { sim: SimPanel::new(width as usize, height as usize, Profile::default()), width: width as usize }
    }

    /// The same with a direct mode (`Waveform::Direct` is then driven as such).
    pub fn with_direct(mut self) -> Panel {
        self.sim = self.sim.with_direct();
        self
    }

    /// `refreshes` of `frame` (the whole screen, a byte a pixel) go to the panel at
    /// `now_ms`. `false`: the panel was full and took none of them.
    pub fn show(&mut self, frame: &[u8], refreshes: &[Refresh], now_ms: u64) -> bool {
        let updates: Vec<Update> = refreshes.iter().map(|r| Update { rect: crate::to_tusche(r.rect), mode: crate::mode(r.waveform, r.full) }).collect();
        let frame = Frame { pixels: frame, width: self.width, height: frame.len() / self.width };
        self.sim.at(now_ms).present(&frame, &updates).is_ok()
    }

    /// What is on the panel at `now_ms`: a byte a pixel.
    pub fn view(&self, now_ms: u64) -> Vec<u8> {
        self.sim.view(now_ms)
    }

    /// How many pixels are not what `frame` says at `now_ms` (as the panel's sixteen greys
    /// show it), not counting the faint shadows the quick modes leave ([`shadows`](Self::shadows)).
    pub fn wrong(&self, frame: &[u8], now_ms: u64) -> usize {
        self.wrong_in(frame, Rect::new(0, 0, self.width as u32, (frame.len() / self.width) as u32), now_ms)
    }

    /// The same within `r`.
    pub fn wrong_in(&self, frame: &[u8], r: Rect, now_ms: u64) -> usize {
        let view = self.sim.view(now_ms);
        let mut n = 0;
        for y in r.y.max(0) as usize..(r.bottom().max(0) as usize).min(frame.len() / self.width) {
            for x in r.x.max(0) as usize..(r.right().max(0) as usize).min(self.width) {
                let i = y * self.width + x;
                // A shadow is at most a quarter of the way; a pixel left as it was is further.
                if (view[i] as i32 - (frame[i] / 17 * 17) as i32).abs() > 64 {
                    n += 1;
                }
            }
        }
        n
    }

    /// The shadows the quick modes have left, in pixels of full black.
    pub fn shadows(&self) -> u64 {
        self.sim.shadows()
    }
}
