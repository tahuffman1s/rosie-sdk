//! Rosie's refresh planner on Tusche's simulated panel: not which waveforms it chose
//! (its own tests say that) but what the panel then shows.

use rosie_app::rosie_platform::Rect;
use rosie_app::rosie_ui::refresh::{Change, Foresee, Planner};
use tusche_rosie::sim::Panel;

const W: u32 = 400;
const H: u32 = 600;

/// The planner and the panel it sends to, with the time.
struct Rig {
    planner: Planner,
    panel: Panel,
    shown: Vec<u8>,
    now: u64,
}

impl Rig {
    fn new(direct: bool) -> Rig {
        let mut planner = Planner::new(W, H);
        planner.set_panel(true, Some(22));
        planner.set_direct(direct);
        let panel = if direct { Panel::new(W, H).with_direct() } else { Panel::new(W, H) };
        Rig { planner, panel, shown: vec![255; (W * H) as usize], now: 0 }
    }

    /// The screen becomes `next`; `ms` pass first.
    fn draw(&mut self, next: &[u8], change: Change, ms: u64) {
        self.now += ms;
        let plan = self.planner.plan_at(&self.shown, next, change, self.now);
        assert!(self.panel.show(next, &plan, self.now), "the panel was full");
        self.shown.copy_from_slice(next);
    }

    /// Nothing is asked for until every deferred refresh has gone out and landed.
    fn rest(&mut self) {
        while let Some(wait) = self.planner.next_deadline_ms(self.now) {
            self.now += wait.max(1);
            let plan = self.planner.tick(self.now, &self.shown);
            assert!(self.panel.show(&self.shown, &plan, self.now));
        }
        self.now += 3000;
    }

    fn wrong(&self) -> usize {
        self.panel.wrong(&self.shown, self.now)
    }
}

fn fill(px: &mut [u8], r: Rect, v: u8) {
    for y in r.y..r.bottom() {
        for x in r.x..r.right() {
            px[(y as u32 * W + x as u32) as usize] = v;
        }
    }
}

/// A screen with a grid of "covers" in greys (multiples of 17, as the canvas dithers them)
/// under a line of black text, different for every `n`.
fn screen(n: u32) -> Vec<u8> {
    let mut px = vec![255u8; (W * H) as usize];
    fill(&mut px, Rect::new(20, 20, 40 + 30 * (n % 7), 12), 0);
    for i in 0..6u32 {
        let r = Rect::new(20 + (i % 3) as i32 * 125, 80 + (i / 3) as i32 * 240, 105, 200);
        fill(&mut px, r, 17 * ((i * 5 + n * 6) % 14 + 1) as u8);
        fill(&mut px, Rect::new(r.x + 10, r.y + 10, 40, 8), if (i + n) % 2 == 0 { 0 } else { 255 });
    }
    px
}

#[test]
fn a_new_screen_is_right_once_its_clean_up_has_landed() {
    for direct in [false, true] {
        let mut r = Rig::new(direct);
        r.draw(&screen(0), Change::Screen, 0);
        r.rest();
        assert_eq!(r.wrong(), 0, "the first screen, direct {direct}");
        // The next screens go out in two levels: the covers are not there in greys yet.
        r.draw(&screen(1), Change::Screen, 500);
        assert!(r.planner.cleanup_pending());
        let early = r.panel.wrong(&r.shown, r.now + 400);
        assert!(early > 1000, "two levels show no greys: {early} pixels are off, direct {direct}");
        r.rest();
        assert_eq!(r.wrong(), 0, "direct {direct}");
    }
}

#[test]
fn pages_of_a_list_turned_quickly_end_right() {
    for direct in [false, true] {
        let mut r = Rig::new(direct);
        r.draw(&screen(0), Change::Screen, 0);
        r.rest();
        // Six pages, each asked for before the last one's clean-up is due.
        for n in 1..=6 {
            r.draw(&screen(n), Change::Scroll, 250);
        }
        r.rest();
        assert_eq!(r.wrong(), 0, "direct {direct}");
        assert!(!r.planner.cleanup_pending());
    }
}

#[test]
fn typing_is_seen_at_once_and_the_field_is_clean_afterwards() {
    let mut r = Rig::new(false);
    let mut px = vec![255u8; (W * H) as usize];
    r.draw(&px, Change::Screen, 0);
    r.rest();
    let field = Rect::new(20, 300, 360, 40);
    for i in 0..20 {
        fill(&mut px, Rect::new(24 + i * 14, 308, 10, 24), 0);
        r.draw(&px, Change::Typing, 120);
        // Each letter is there within the quick mode's time.
        assert_eq!(r.panel.wrong_in(&px, field, r.now + 130), 0, "letter {i}");
    }
    r.rest();
    assert_eq!(r.wrong(), 0);
}

#[test]
fn a_full_refresh_takes_the_shadows_of_the_quick_modes_away() {
    let mut r = Rig::new(false);
    r.draw(&screen(0), Change::Screen, 0);
    r.rest();
    // A button pressed and let go, again and again: quick turns of the same pixels.
    let button = Rect::new(150, 520, 100, 50);
    let (mut up, mut down) = (screen(0), screen(0));
    fill(&mut up, button, 255);
    fill(&mut down, button, 0);
    r.draw(&up, Change::Content, 300);
    r.rest();
    for _ in 0..30 {
        r.draw(&down, Change::Pressed, 200);
        r.draw(&up, Change::Pressed, 200);
    }
    // (A turn there and a turn back cancel; it ends pressed.)
    r.draw(&down, Change::Pressed, 200);
    let left = r.panel.shadows();
    assert!(left > 0, "quick turns leave shadows on this panel");
    r.rest();
    assert_eq!(r.wrong(), 0);
    assert!(r.panel.shadows() <= left, "the clean-up adds none");
    // Leaving a book flashes the whole screen.
    r.draw(&screen(3), Change::LeaveBook, 500);
    r.rest();
    assert_eq!((r.wrong(), r.panel.shadows()), (0, 0), "{left} before");
}

#[test]
fn leafing_through_a_book_ends_with_the_page_right() {
    for direct in [false, true] {
        let mut r = Rig::new(direct);
        r.draw(&screen(0), Change::Book, 0);
        r.rest();
        // Pages with pictures, each turned before the last one's grey update would be done.
        for n in 1..=8 {
            r.draw(&screen(n), Change::Book, 250);
        }
        assert!(r.planner.cleanup_pending(), "the pages went by in two levels");
        r.rest();
        assert_eq!(r.wrong(), 0, "direct {direct}");
    }
}

#[test]
fn foreseen_the_clean_up_flashes_where_the_panel_has_shadows_and_they_go() {
    // A dark panel comes up and stays: every pixel of it turned once, one way, quick.
    let sheet = Rect::new(64, 320, 256, 192);
    let left_after = |foresee: bool| -> (u64, u64) {
        let mut r = Rig::new(false);
        if foresee {
            r.planner.set_foresee(Some(Foresee::default()));
        }
        r.draw(&screen(0), Change::Screen, 0);
        r.rest();
        let mut next = screen(0);
        fill(&mut next, sheet, 0);
        r.draw(&next, Change::Menu, 2000);
        r.rest();
        assert_eq!(r.wrong(), 0);
        (r.panel.shadows(), r.planner.foreseen().first().map_or(0, |f| f.1 as u64))
    };
    // By count the clean-up is a grey update, which on this panel leaves what the quick
    // mode left; foreseen, the area is flashed and the shadows are gone.
    let (by_count, _) = left_after(false);
    let (foreseen, seen) = left_after(true);
    assert!(by_count > 0, "the simulated quick mode leaves shadows");
    assert!(seen >= Foresee::default().flash as u64, "{seen} foreseen");
    assert_eq!(foreseen, 0, "{by_count} left by count");
}
