#![cfg_attr(not(target_os = "android"), allow(dead_code))]

//! Getting around with a TV remote: the arrows move a highlight from control to control,
//! and OK presses the one highlighted (egui's own Enter on a focused control).
//!
//! The highlight is egui's keyboard focus, moved here rather than by egui's own arrow
//! keys, so that:
//! - an open menu or dialog keeps it inside it;
//! - it's never lost: when what had it goes away (a page changed, a menu closed), the
//!   control nearest to where it was takes it;
//! - the lists it's in scroll to keep it in view ([`reveal`]);
//! - the pointer rests on it, so each control shows the look it has under a mouse.

use egui::{Align, Context, Event, Id, Key, LayerId, Order, Pos2, RawInput, Rect, Stroke, Ui, WidgetRect};

#[derive(Clone, Copy, Debug, PartialEq)]
enum Dir {
    Up,
    Down,
    Left,
    Right,
}

#[derive(Clone, Copy, Default)]
struct Memo {
    /// Where the highlight was last seen.
    last: Option<Rect>,
    /// Where the pointer was put.
    pointer: Option<Pos2>,
}

fn on_id() -> Id {
    Id::unique("dpad-on")
}

fn memo_id() -> Id {
    Id::unique("dpad-memo")
}

/// The remote is how this app is used (on a TV): set every frame.
pub(super) fn set_on(ctx: &Context, on: bool) {
    ctx.data_mut(|d| d.insert_temp(on_id(), on));
}

pub(super) fn on(ctx: &Context) -> bool {
    ctx.data(|d| d.get_temp(on_id())).unwrap_or(false)
}

/// Highlight something as soon as the next frame shows: what's nearest `at`.
pub(super) fn start(ctx: &Context, at: Pos2) {
    ctx.memory_mut(|m| {
        if let Some(id) = m.focused() {
            m.surrender_focus(id);
        }
    });
    let memo = Memo { last: Some(Rect::from_center_size(at, egui::Vec2::splat(1.0))), pointer: None };
    ctx.data_mut(|d| d.insert_temp(memo_id(), memo));
}

/// The controls the highlight can go to, as last drawn: those that click, on the layer
/// in front when a menu or dialog is open, and none that cover most of the screen (the
/// backdrops that close a sheet when tapped).
fn candidates(ctx: &Context) -> Vec<WidgetRect> {
    let screen = ctx.viewport_rect();
    let order: Vec<LayerId> = ctx.memory(|m| m.layer_ids().collect());
    let modal = ctx.memory(|m| m.top_modal_layer());
    let popup = egui::Popup::is_any_open(ctx);
    let (mut all, sheets): (Vec<WidgetRect>, Vec<LayerId>) = ctx.viewport(|v| {
        let widgets = || v.prev_pass.widgets.layers().flat_map(|(_, w)| w.iter().copied());
        let all = widgets()
            .filter(|w| w.enabled && w.visible && w.sense.senses_click() && w.layer_id.order != Order::Tooltip)
            .filter(|w| w.rect.is_positive() && w.rect.area() < screen.area() * 0.5)
            .collect();
        // A sheet or a dialog: a layer with a backdrop over the whole screen that takes taps.
        let sheets = widgets().filter(|w| w.layer_id.order == Order::Foreground && w.sense.senses_click() && w.rect.area() >= screen.area() * 0.9).map(|w| w.layer_id).collect();
        (all, sheets)
    });
    let in_front = |pick: &dyn Fn(&LayerId) -> bool| order.iter().rev().copied().find(|l| pick(l) && all.iter().any(|w| w.layer_id == *l));
    let trap = match modal {
        Some(layer) => Some(layer),
        // A menu: the one in front.
        None if popup => in_front(&|l| l.order == Order::Foreground),
        None => in_front(&|l| sheets.contains(l)),
    };
    if let Some(layer) = trap {
        all.retain(|w| w.layer_id == layer);
    }
    leaves(all)
}

/// Only the controls with no others inside them: a bar that opens now playing when its
/// empty part is clicked would otherwise stand in front of the buttons on it.
fn leaves(all: Vec<WidgetRect>) -> Vec<WidgetRect> {
    let holds = |outer: &WidgetRect| all.iter().any(|w| w.id != outer.id && w.layer_id == outer.layer_id && outer.rect.contains_rect(w.rect) && w.rect.area() < outer.rect.area() * 0.8);
    all.iter().filter(|w| !holds(w)).copied().collect()
}

/// The gap from `a` to `b` going `dir`, and how far off to the side `b` is: `None` when
/// `b` isn't that way.
fn distance(a: Rect, b: Rect, dir: Dir) -> Option<f32> {
    let (ac, bc) = (a.center(), b.center());
    let (ahead, gap, side) = match dir {
        Dir::Down => (bc.y - ac.y, b.top() - a.bottom(), (a.x_range(), b.x_range())),
        Dir::Up => (ac.y - bc.y, a.top() - b.bottom(), (a.x_range(), b.x_range())),
        Dir::Right => (bc.x - ac.x, b.left() - a.right(), (a.y_range(), b.y_range())),
        Dir::Left => (ac.x - bc.x, a.left() - b.right(), (a.y_range(), b.y_range())),
    };
    // Past the middle of this one, and not mostly overlapping it.
    if ahead < 1.0 || gap < -0.5 * ahead {
        return None;
    }
    let (sa, sb) = side;
    let off = if sa.max < sb.min {
        sb.min - sa.max
    } else if sb.max < sa.min {
        sa.min - sb.max
    } else {
        0.0
    };
    // Straight across counts for more than near: a row's next card before the shelf below.
    let centers = (sa.center() - sb.center()).abs();
    Some(gap.max(0.0) + 3.0 * off + 0.05 * centers)
}

/// The control to go to from `from`, going `dir`.
fn next(from: Rect, dir: Dir, among: &[WidgetRect], skip: Option<Id>) -> Option<WidgetRect> {
    among
        .iter()
        .filter(|w| Some(w.id) != skip)
        .filter_map(|w| distance(from, w.rect, dir).map(|d| (d, *w)))
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .map(|(_, w)| w)
}

/// The control nearest `to`, the visible ones first.
fn nearest(to: Rect, among: &[WidgetRect]) -> Option<WidgetRect> {
    among
        .iter()
        .min_by(|a, b| {
            let score = |w: &WidgetRect| {
                let hidden = if w.interact_rect.is_positive() { 0.0 } else { 1e6 };
                hidden + w.rect.center().distance(to.center())
            };
            score(a).total_cmp(&score(b))
        })
        .copied()
}

/// Before each frame, from the raw input: the arrows move the highlight, which never goes
/// missing, and the pointer goes where it is.
pub(super) fn input(ctx: &Context, raw: &mut RawInput) {
    if !on(ctx) {
        return;
    }
    let mut dirs = Vec::new();
    let mut enter = false;
    raw.events.retain(|e| {
        let Event::Key { key, pressed, modifiers, .. } = e else { return true };
        if !modifiers.is_none() {
            return true;
        }
        let dir = match key {
            Key::ArrowUp => Dir::Up,
            Key::ArrowDown => Dir::Down,
            Key::ArrowLeft => Dir::Left,
            Key::ArrowRight => Dir::Right,
            Key::Enter => {
                enter |= *pressed;
                return true;
            }
            _ => return true,
        };
        if *pressed {
            dirs.push(dir);
        }
        false
    });
    let mut memo: Memo = ctx.data(|d| d.get_temp(memo_id())).unwrap_or_default();
    let among = candidates(ctx);
    let focused = ctx.memory(|m| m.focused());
    let mut current = focused.and_then(|id| among.iter().find(|w| w.id == id).copied());
    // Nothing highlighted (it went, or it's behind a menu now): the nearest to where it
    // was, or to the middle of the screen. A first press only shows where it is.
    if current.is_none() && (!dirs.is_empty() || enter || memo.last.is_some()) {
        let from = memo.last.unwrap_or_else(|| Rect::from_center_size(ctx.content_rect().center(), egui::Vec2::splat(1.0)));
        let first = dirs.first().and_then(|d| next(from, *d, &among, None));
        current = first.or_else(|| nearest(from, &among));
        if let Some(w) = current {
            ctx.memory_mut(|m| m.request_focus(w.id));
        }
        if focused.is_none() || first.is_some() {
            dirs.clear();
        }
    }
    for dir in dirs {
        let Some(from) = current else { break };
        if let Some(to) = next(from.rect, dir, &among, Some(from.id)) {
            ctx.memory_mut(|m| m.request_focus(to.id));
            current = Some(to);
        }
    }
    if let Some(w) = current {
        memo.last = Some(w.rect);
        // Where the pointer rests: on the part shown.
        let shown = if w.interact_rect.is_positive() { w.interact_rect } else { w.rect };
        let at = shown.center();
        if memo.pointer.is_none_or(|p| p.distance(at) > 0.5) {
            raw.events.push(Event::PointerMoved(at));
            memo.pointer = Some(at);
        }
    }
    ctx.data_mut(|d| d.insert_temp(memo_id(), memo));
}

/// Inside a list that scrolls, once what's in it is laid out: scroll the highlighted
/// control into view, if it's in this list. `align` centres it (a page's rows), or `None`
/// just brings it in (a shelf's cards).
pub(super) fn reveal(ui: &Ui, align: Option<Align>) {
    let ctx = ui.ctx();
    if !on(ctx) {
        return;
    }
    let Some(id) = ctx.memory(|m| m.focused()) else { return };
    let Some(w) = ctx.viewport(|v| v.this_pass.widgets.get(id).copied()) else { return };
    if w.layer_id == ui.layer_id() && ui.min_rect().contains(w.rect.center()) {
        ui.scroll_to_rect(w.rect.expand(12.0), align);
    }
}

/// After the frame's widgets: a ring around what's highlighted, over everything.
pub(super) fn ring(ctx: &Context, color: egui::Color32) {
    if !on(ctx) {
        return;
    }
    let Some(id) = ctx.memory(|m| m.focused()) else { return };
    let Some(w) = ctx.viewport(|v| v.this_pass.widgets.get(id).copied()) else { return };
    let r = w.interact_rect;
    if !r.is_positive() {
        return;
    }
    let painter = ctx.layer_painter(LayerId::new(Order::Tooltip, Id::unique("dpad-ring")));
    let radius = (r.height().min(r.width()) * 0.5).min(12.0) + 3.0;
    painter.rect_stroke(r.expand(3.0), radius, Stroke::new(3.0, color), egui::StrokeKind::Outside);
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::{pos2, vec2};

    fn w(n: u64, x: f32, y: f32, width: f32, height: f32) -> WidgetRect {
        let rect = Rect::from_min_size(pos2(x, y), vec2(width, height));
        WidgetRect { id: Id::unique(n), parent_id: Id::NULL, layer_id: LayerId::background(), rect, interact_rect: rect, sense: egui::Sense::click(), enabled: true, visible: true }
    }

    /// A shelf of cards, and a row of buttons above it.
    fn page() -> Vec<WidgetRect> {
        vec![w(1, 0.0, 0.0, 80.0, 30.0), w(2, 100.0, 0.0, 80.0, 30.0), w(10, 0.0, 60.0, 150.0, 150.0), w(11, 160.0, 60.0, 150.0, 150.0), w(12, 320.0, 60.0, 150.0, 150.0)]
    }

    #[test]
    fn the_arrows_go_to_the_nearest_control_that_way() {
        let p = page();
        let at = |n: u64| p.iter().find(|w| w.id == Id::unique(n)).unwrap().rect;
        let id = |w: Option<WidgetRect>| w.map(|w| w.id);
        assert_eq!(id(next(at(10), Dir::Right, &p, Some(Id::unique(10)))), Some(Id::unique(11)));
        assert_eq!(id(next(at(11), Dir::Left, &p, Some(Id::unique(11)))), Some(Id::unique(10)));
        // Up from the second card: the button over it, not the first.
        assert_eq!(id(next(at(11), Dir::Up, &p, Some(Id::unique(11)))), Some(Id::unique(2)));
        assert_eq!(id(next(at(1), Dir::Down, &p, Some(Id::unique(1)))), Some(Id::unique(10)));
        // Nothing past the end.
        assert_eq!(id(next(at(12), Dir::Right, &p, Some(Id::unique(12)))), None);
    }

    #[test]
    fn a_bar_with_buttons_on_it_steps_aside_for_them() {
        let mut p = page();
        p.push(w(20, 0.0, 300.0, 600.0, 60.0));
        p.push(w(21, 280.0, 310.0, 40.0, 40.0));
        let ids: Vec<Id> = leaves(p).iter().map(|w| w.id).collect();
        assert!(ids.contains(&Id::unique(21u64)) && !ids.contains(&Id::unique(20u64)));
    }

    #[test]
    fn the_nearest_shown_control_takes_a_lost_highlight() {
        let mut p = page();
        p[3].interact_rect = Rect::NOTHING;
        let from = Rect::from_center_size(pos2(235.0, 135.0), vec2(1.0, 1.0));
        assert_ne!(nearest(from, &p).map(|w| w.id), Some(Id::unique(11)));
    }
}
