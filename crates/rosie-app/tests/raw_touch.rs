//! An app that takes touches itself gets every down, move and up, and no gestures.
use rosie_app::rosie_platform::sim::headless_in;
use rosie_app::rosie_platform::TouchPhase;
use rosie_app::rosie_ui::gesture::Dir;
use rosie_app::rosie_ui::widget::*;
use rosie_app::{parse_script, run_with, AppEnv, Ctx, Flow, RosieApp, Touch};
use std::cell::RefCell;
use std::rc::Rc;

#[derive(Default)]
struct Seen {
    touches: Vec<Touch>,
    taps: u32,
    swipes: u32,
}

struct Draws {
    raw: bool,
    seen: Rc<RefCell<Seen>>,
}

impl RosieApp for Draws {
    type Msg = ();
    fn view(&mut self, _: &Ctx) -> El<()> {
        primary("Tap", ()).el()
    }
    fn update(&mut self, _: (), _: &mut Ctx) -> Flow {
        self.seen.borrow_mut().taps += 1;
        Flow::Stay
    }
    fn swipe(&mut self, _: Dir, _: &mut Ctx) -> Option<()> {
        self.seen.borrow_mut().swipes += 1;
        None
    }
    fn raw_touch(&self) -> bool {
        self.raw
    }
    fn touch(&mut self, t: Touch, _: &mut Ctx) -> Option<()> {
        self.seen.borrow_mut().touches.push(t);
        None
    }
}

fn play(raw: bool, script: &str) -> Seen {
    let root = tempfile::tempdir().unwrap();
    let (p, h) = headless_in(root.path());
    h.borrow_mut().script = parse_script(script).unwrap();
    let seen = Rc::new(RefCell::new(Seen::default()));
    run_with(Draws { raw, seen: seen.clone() }, p, AppEnv::from_lookup(|_| None)).unwrap();
    drop(h);
    Rc::try_unwrap(seen).ok().unwrap().into_inner()
}

#[test]
fn a_stroke_arrives_point_by_point() {
    let s = play(true, "stroke 100 100 200 100 200 300\ntap 400 30\n");
    let phases: Vec<TouchPhase> = s.touches.iter().map(|t| t.phase).collect();
    use TouchPhase::*;
    assert_eq!(phases, [Down, Move, Move, Move, Move, Up, Down, Up]);
    assert_eq!((s.touches[0].x, s.touches[0].y), (100, 100));
    assert_eq!((s.touches[5].x, s.touches[5].y), (200, 300));
    assert!(s.touches.windows(2).all(|w| w[0].time_ms <= w[1].time_ms));
    // Nothing else saw them.
    assert_eq!((s.taps, s.swipes), (0, 0));
}

#[test]
fn without_it_touches_are_gestures_as_before() {
    let s = play(false, "tap 400 30\nswipe 100 600 500 600\n");
    assert!(s.touches.is_empty());
    assert_eq!((s.taps, s.swipes), (1, 1));
}

#[test]
fn a_stroke_needs_two_points() {
    assert!(parse_script("stroke 1 2").is_err());
    assert!(parse_script("stroke 1 2 3").is_err());
}
