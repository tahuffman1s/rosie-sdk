//! Parts that pages are made of, above the plain controls: the rows of a settings page,
//! sheets that come up over a page (a notice, a question), a filter chip, signal bars.
//! Rosie's own screens are made of these; they are not in the glob of [`crate::widget`]
//! (their names are short), so name the module: `use rosie_ui::widget::parts::{self, sheet}`.
use super::*;
use crate::canvas::Canvas;
use crate::icons::Icon;
use crate::text::Align;
use crate::theme::*;
use crate::Rect;
use std::rc::Rc;

const ZERO: Rect = Rect::new(0, 0, 0, 0);

fn draw_line(cx: &mut Ctx, c: &mut Canvas, s: &str, st: &TextStyle, r: Rect, al: Align) {
    let (_, h) = cx.text.measure(s, st, Some(r.w.max(1)), Some(1));
    let y = r.y + (r.h as i32 - h as i32) / 2;
    cx.text.draw(c, s, st, Rect::new(r.x, y, r.w, h + h / 4), al, Some(1));
}

// ---------------------------------------------------------------- rows of a page

/// Empty vertical space.
pub fn gap<M: 'static>(px: u32) -> El<M> {
    sized(None, Some(px), spacer_el()).el()
}

/// A section heading.
pub fn section<M: 'static>(title: &str) -> El<M> {
    padding((XL + 12, MARGIN, S, MARGIN), label(title, TITLE).el()).el()
}

/// The header that leads a page continuing a section: "Reading (continued)".
pub fn section_cont<M: 'static>(title: &str) -> El<M> {
    padding((M, MARGIN, S, MARGIN), label(format!("{title} (continued)"), TITLE.color(INK_2)).el()).el()
}

/// A drill-down row: title, optional value text and a chevron. `last`: no divider under it.
pub fn nav_row<M: Clone + 'static>(title: &str, value: Option<String>, on_tap: M, last: bool) -> El<M> {
    let mut items: Vec<El<M>> = vec![];
    if let Some(v) = value {
        items.push(label(v, BODY.color(INK_2)).lines(1).el());
    }
    items.push(icon(Icon::ChevronRight).size(32).grey(INK_2).el());
    let mut r = list_row(title).trailing(Trailing::El(row(items).gap(S).el())).on_tap(on_tap);
    if last {
        r = r.no_divider();
    }
    r.el()
}

/// A row with a switch at its end.
pub fn toggle_row<M: Clone + 'static>(name: &str, on: bool, on_tap: M) -> El<M> {
    list_row(name).trailing(Trailing::Toggle(on)).on_tap(on_tap).el()
}

/// "Name  [-] value [+]" in one row.
pub fn stepper<M: Clone + 'static>(name: &str, value: String, minus: M, plus: M, can_minus: bool, can_plus: bool) -> El<M> {
    let r = row(vec![sized(Some(200), None, label(name, BODY).el()).el()])
        .spacer()
        .push(icon_button(Icon::Minus, minus).enabled(can_minus).el())
        .push(sized(Some(150), None, label(value, BODY).center().el()).el())
        .push(icon_button(Icon::Plus, plus).enabled(can_plus).el())
        .cross(Cross::Center);
    sized(None, Some(ROW_H), padding((0, MARGIN, 0, MARGIN), r.el()).el()).el()
}

/// "Name  [segmented]" in one row.
pub fn seg_row<M: Clone + 'static>(name: &str, labels: &[&str], selected: usize, f: impl Fn(usize) -> M + 'static) -> El<M> {
    let seg = segmented(labels.iter().map(|s| s.to_string()).collect(), selected, f);
    let r = row(vec![sized(Some(170), None, label(name, BODY).el()).el()]).flex(1, seg.el()).cross(Cross::Center);
    sized(None, Some(ROW_H), padding((0, MARGIN, 0, MARGIN), r.el()).el()).el()
}

/// A paragraph inside the screen margins.
pub fn note<M: 'static>(text: impl Into<String>, style: TextStyle) -> El<M> {
    padding((S, MARGIN, S, MARGIN), label(text, style).el()).el()
}

/// "label ... value" row for pages of facts; the value wraps to two lines.
pub fn kv<M: 'static>(name: &str, value: &str) -> El<M> {
    let r = row(vec![]).gap(M).push(sized(Some(210), None, label(name, BODY.color(INK_2)).el()).el()).flex(1, label(value, BODY).lines(2).el());
    column(vec![padding((M, MARGIN, M, MARGIN), r.el()).el(), divider().inset(MARGIN).el()]).el()
}

// ---------------------------------------------------------------- sheets

/// A white sheet with an INK top edge that swallows taps inside it: `swallow` is the
/// message for a tap that hits none of its controls (one that does nothing). Put it at the
/// bottom of the screen over a page with [`over`].
pub struct Sheet<M> {
    child: El<M>,
    swallow: M,
    bottom: bool,
    r: Rect,
}
pub fn sheet<M>(child: El<M>, swallow: M) -> Sheet<M> {
    Sheet { child, swallow, bottom: false, r: ZERO }
}
impl<M> Sheet<M> {
    /// The 2 px edge on the bottom instead (a bar along the top of the screen).
    pub fn bottom_edge(mut self) -> Self {
        self.bottom = true;
        self
    }
}
impl<M: Clone> Widget<M> for Sheet<M> {
    fn measure(&mut self, cx: &mut Ctx, max_w: u32, max_h: u32) -> (u32, u32) {
        let (w, h) = self.child.measure(cx, max_w, max_h);
        (w, h + 3)
    }
    fn layout(&mut self, cx: &mut Ctx, r: Rect) {
        self.r = r;
        let top = if self.bottom { 0 } else { 3 };
        self.child.layout(cx, Rect::new(r.x, r.y + top, r.w, r.h.saturating_sub(3)));
    }
    fn draw(&self, cx: &mut Ctx, c: &mut Canvas) {
        if self.bottom {
            c.fill_rect(self.r, PAPER);
            c.fill_rect(Rect::new(self.r.x, self.r.bottom() - 3, self.r.w, 3), INK);
        } else {
            // A paper strip above the border keeps cut-off content out of the edge.
            c.fill_rect(Rect::new(self.r.x, self.r.y - 16, self.r.w, 16), PAPER);
            c.fill_rect(self.r, PAPER);
            c.fill_rect(Rect::new(self.r.x, self.r.y, self.r.w, 3), INK);
        }
        self.child.draw(cx, c);
    }
    fn rect(&self) -> Rect {
        self.r
    }
    fn tap(&self, x: i32, y: i32) -> Option<(M, Rect)> {
        self.child.tap(x, y).or_else(|| self.r.contains(x, y).then(|| (self.swallow.clone(), self.r)))
    }
}

/// `sheet` at the bottom of the screen over `page`. A tap on the page above it gives
/// `dismiss`.
pub fn over<M: Clone + 'static>(page: El<M>, sheet: El<M>, dismiss: M) -> El<M> {
    let backdrop = column(vec![]).flex(1, tappable(spacer_el(), dismiss).el()).push(sheet).el();
    overlay(vec![page, backdrop]).el()
}

/// A sheet that says something: a title, the text and one button (`ok`). `swallow` as for
/// [`sheet`].
pub fn notice_sheet<M: Clone + 'static>(title: &str, text: &str, button: &str, ok: M, swallow: M) -> El<M> {
    let col = column(vec![
        padding((L, MARGIN, S, MARGIN), label(title, TITLE).el()).el(),
        note(text, BODY),
        padding((L, MARGIN, L, MARGIN), row(vec![primary(button, ok).el()]).justify(Justify::End).el()).el(),
    ]);
    sheet(col.el(), swallow).el()
}

/// A sheet that asks: a title, what will happen, and two buttons; `go` is the one that
/// does it (give it its label and an icon with [`primary`]).
pub fn confirm_sheet<M: Clone + 'static>(title: &str, text: &str, cancel: M, go: Button<M>, swallow: M) -> El<M> {
    let buttons = row(vec![secondary("Cancel", cancel).el(), go.el()]).gap(M).justify(Justify::End);
    let col = column(vec![
        padding((L, MARGIN, S, MARGIN), label(title, TITLE).lines(2).el()).el(),
        note(text, BODY.color(INK_2)),
        padding((L, MARGIN, L, MARGIN), buttons.el()).el(),
    ]);
    sheet(col.el(), swallow).el()
}

// ---------------------------------------------------------------- small things

/// A filter chip: selected = black pill with white text, else text only. The target is
/// `TARGET` tall; the pill is a little shorter.
pub struct Chip<M> {
    label: String,
    selected: bool,
    on_tap: M,
    r: Rect,
}
pub fn chip<M>(label: impl Into<String>, selected: bool, on_tap: M) -> Chip<M> {
    Chip { label: label.into(), selected, on_tap, r: ZERO }
}
impl<M: Clone> Widget<M> for Chip<M> {
    fn measure(&mut self, cx: &mut Ctx, max_w: u32, _: u32) -> (u32, u32) {
        let w = cx.text.width(&self.label, &LABEL) + 2 * L as u32;
        (w.min(max_w), TARGET)
    }
    fn layout(&mut self, _: &mut Ctx, r: Rect) {
        self.r = r;
    }
    fn draw(&self, cx: &mut Ctx, c: &mut Canvas) {
        let r = self.r;
        let pill = Rect::new(r.x, r.y + 6, r.w, r.h.saturating_sub(12));
        if self.selected {
            c.fill_rounded(pill, pill.h as f32 / 2.0, INK);
        }
        let st = LABEL.color(if self.selected { PAPER } else { INK });
        draw_line(cx, c, &self.label, &st, r, Align::Center);
    }
    fn rect(&self) -> Rect {
        self.r
    }
    fn tap(&self, x: i32, y: i32) -> Option<(M, Rect)> {
        self.r.contains(x, y).then(|| (self.on_tap.clone(), self.r))
    }
}

/// A full-width 2 px LINE rule.
pub struct Rule(Rect);
pub fn rule() -> Rule {
    Rule(ZERO)
}
impl<M> Widget<M> for Rule {
    fn measure(&mut self, _: &mut Ctx, max_w: u32, _: u32) -> (u32, u32) {
        (max_w, 2)
    }
    fn layout(&mut self, _: &mut Ctx, r: Rect) {
        self.0 = r;
    }
    fn draw(&self, _: &mut Ctx, c: &mut Canvas) {
        c.fill_rect(self.0, LINE);
    }
    fn rect(&self) -> Rect {
        self.0
    }
}

/// Four bars of growing height; filled up to the signal level.
pub struct Bars {
    level: u8,
    r: Rect,
}
pub fn bars(signal: u8) -> Bars {
    Bars {
        level: (signal as u32).div_ceil(25).min(4) as u8,
        r: ZERO,
    }
}
impl<M> Widget<M> for Bars {
    fn measure(&mut self, _: &mut Ctx, _: u32, _: u32) -> (u32, u32) {
        (34, 28)
    }
    fn layout(&mut self, _: &mut Ctx, r: Rect) {
        self.r = r;
    }
    fn draw(&self, _: &mut Ctx, c: &mut Canvas) {
        let r = self.r;
        for i in 0..4u32 {
            let h = 8 + 6 * i;
            let on = i < self.level as u32;
            c.fill_rounded(
                Rect::new(r.x + 2 + 8 * i as i32, r.bottom() - h as i32, 6, h),
                2.0,
                if on { INK } else { LINE },
            );
        }
    }
    fn rect(&self) -> Rect {
        self.r
    }
}

/// A small padlock.
pub struct Lock {
    r: Rect,
}
pub fn lock() -> Lock {
    Lock { r: ZERO }
}
impl<M> Widget<M> for Lock {
    fn measure(&mut self, _: &mut Ctx, _: u32, _: u32) -> (u32, u32) {
        (26, 28)
    }
    fn layout(&mut self, _: &mut Ctx, r: Rect) {
        self.r = r;
    }
    fn draw(&self, _: &mut Ctx, c: &mut Canvas) {
        let r = self.r;
        c.stroke_rounded(Rect::new(r.x + 6, r.y + 1, 14, 18), 7.0, 3.0, INK_2);
        c.fill_rounded(Rect::new(r.x + 1, r.y + 11, 24, 16), 3.0, INK_2);
    }
    fn rect(&self) -> Rect {
        self.r
    }
}

/// A square-ish toggle tile: an icon over a caption, inverted when on. As wide as it is
/// given (put several in a row with `flex`), [`Tile::HEIGHT`] high.
pub struct Tile<M> {
    icon: Icon,
    label: String,
    on: bool,
    msg: M,
    r: Rect,
}
pub fn tile<M>(icon: Icon, label: impl Into<String>, on: bool, on_tap: M) -> Tile<M> {
    Tile { icon, label: label.into(), on, msg: on_tap, r: ZERO }
}
impl<M> Tile<M> {
    pub const HEIGHT: u32 = 112;
}
impl<M: Clone> Widget<M> for Tile<M> {
    fn measure(&mut self, _: &mut Ctx, max_w: u32, _: u32) -> (u32, u32) {
        (max_w, Tile::<M>::HEIGHT)
    }
    fn layout(&mut self, _: &mut Ctx, r: Rect) {
        self.r = r;
    }
    fn draw(&self, cx: &mut Ctx, c: &mut Canvas) {
        let r = self.r;
        let fg = if self.on {
            c.fill_rounded(r, RADIUS, INK);
            PAPER
        } else {
            c.stroke_rounded(Rect::new(r.x + 1, r.y + 1, r.w.saturating_sub(2), r.h.saturating_sub(2)), RADIUS - 1.0, 2.0, INK);
            INK
        };
        let style = if self.on { crate::icons::Style::Solid } else { crate::icons::Style::Outline };
        crate::icons::draw_style(c, self.icon, style, Rect::new(r.x + (r.w as i32 - ICON as i32) / 2, r.y + 16, ICON, ICON), fg);
        let st = LABEL.color(fg);
        cx.text.draw(c, &self.label, &st, Rect::new(r.x, r.y + 16 + ICON as i32 + 10, r.w, 36), Align::Center, Some(1));
    }
    fn rect(&self) -> Rect {
        self.r
    }
    fn tap(&self, x: i32, y: i32) -> Option<(M, Rect)> {
        self.r.contains(x, y).then(|| (self.msg.clone(), self.r))
    }
}

// ---------------------------------------------------------------- raw pixels

/// Pixels shown as they are (already at the panel's levels), top-left aligned in the
/// widget's rect. Used for the logo preview and the sleep image.
pub struct Raw {
    pix: Rc<Vec<u8>>,
    w: u32,
    h: u32,
    r: Rect,
}
pub fn raw(pix: Rc<Vec<u8>>, w: u32, h: u32) -> Raw {
    Raw { pix, w, h, r: ZERO }
}
impl<M> Widget<M> for Raw {
    fn measure(&mut self, _: &mut Ctx, max_w: u32, max_h: u32) -> (u32, u32) {
        (self.w.min(max_w), self.h.min(max_h))
    }
    fn layout(&mut self, _: &mut Ctx, r: Rect) {
        self.r = r;
    }
    fn draw(&self, _: &mut Ctx, c: &mut Canvas) {
        let w = self.w.min(c.width) as usize;
        for y in 0..self.h.min(self.r.h) as i32 {
            let cy = self.r.y + y;
            if cy < 0 || cy >= c.height as i32 || self.r.x < 0 {
                continue;
            }
            let n = w.min(c.width as usize - (self.r.x as usize).min(c.width as usize));
            let d = cy as usize * c.width as usize + self.r.x as usize;
            let s = y as usize * self.w as usize;
            if s + n <= self.pix.len() {
                c.pixels[d..d + n].copy_from_slice(&self.pix[s..s + n]);
            }
        }
    }
    fn rect(&self) -> Rect {
        self.r
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::text::Text;

    #[derive(Clone, Copy, Debug, PartialEq)]
    enum Msg {
        Dismiss,
        Ok,
        Go,
        Cancel,
        Swallow,
        Tap,
        Pick(usize),
    }

    fn shown(mut tree: El<Msg>) -> (El<Msg>, Canvas) {
        let mut text = Text::new();
        let mut c = Canvas::new(825, 1200);
        render(&mut tree, &mut text, &mut c);
        (tree, c)
    }

    #[test]
    fn a_sheet_sits_at_the_bottom_and_the_page_above_it_dismisses() {
        let page: El<Msg> = column(vec![toggle_row("Wi-Fi", true, Msg::Tap)]).el();
        let (tree, c) = shown(over(page, notice_sheet("Heads up", "The card was taken out.", "OK", Msg::Ok, Msg::Swallow), Msg::Dismiss));
        // Above the sheet: the page is not reached, the tap dismisses.
        assert_eq!(tree.tap(400, 40).map(|t| t.0), Some(Msg::Dismiss));
        // In the sheet, off its button: swallowed. Its top edge is ink over the whole width.
        let (m, r) = tree.tap(20, 1190).unwrap();
        assert_eq!(m, Msg::Swallow);
        assert!(r.y > 600 && r.bottom() == 1200 && r.w == 825, "{r:?}");
        assert!((0..825).all(|x| c.pixels[(r.y as u32 * 825 + x) as usize] == INK));
        // The button is at the right, in the sheet.
        let hit = (r.y..1200).step_by(8).find_map(|y| tree.tap(700, y).filter(|t| t.0 == Msg::Ok));
        assert!(hit.is_some());
    }

    #[test]
    fn a_question_has_both_answers() {
        let page: El<Msg> = gap(10);
        let sheet = confirm_sheet("Delete \u{201c}Emma\u{201d}?", "This cannot be undone.", Msg::Cancel, primary("Delete", Msg::Go).icon(Icon::Trash), Msg::Swallow);
        let (tree, _) = shown(over(page, sheet, Msg::Dismiss));
        let mut seen = Vec::new();
        for y in (600..1200).step_by(8) {
            for x in (0..825).step_by(8) {
                if let Some((m, _)) = tree.tap(x, y) {
                    if !seen.contains(&m) {
                        seen.push(m);
                    }
                }
            }
        }
        assert!(seen.contains(&Msg::Cancel) && seen.contains(&Msg::Go) && seen.contains(&Msg::Swallow), "{seen:?}");
    }

    #[test]
    fn rows_are_as_high_as_a_list_row_and_their_controls_answer() {
        let col: El<Msg> = column(vec![
            section("Reading"),
            nav_row("Font", Some("Literata".into()), Msg::Tap, false),
            stepper("Size", "11 pt".into(), Msg::Cancel, Msg::Go, true, true),
            seg_row("Align", &["Left", "Justified"], 0, Msg::Pick),
            kv("Version", "0.3"),
            chip("All", true, Msg::Ok).el(),
            rule().el(),
            bars(60).el(),
            lock().el(),
        ])
        .el();
        let (tree, c) = shown(col);
        let mut seen = Vec::new();
        for y in (0..700).step_by(6) {
            for x in (0..825).step_by(6) {
                if let Some((m, _)) = tree.tap(x, y) {
                    if !seen.contains(&m) {
                        seen.push(m);
                    }
                }
            }
        }
        for m in [Msg::Tap, Msg::Cancel, Msg::Go, Msg::Pick(1), Msg::Ok] {
            assert!(seen.contains(&m), "{m:?} in {seen:?}");
        }
        assert!(c.pixels.iter().any(|v| *v == INK));
    }

    #[test]
    fn signal_bars_fill_by_quarters() {
        assert_eq!([0u8, 1, 25, 26, 60, 100].map(|s| bars(s).level), [0, 1, 1, 2, 3, 4]);
    }
}
