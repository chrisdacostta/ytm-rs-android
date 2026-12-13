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

use egui::{Align, Context, Event, Id, Key, LayerId, Order, Pos2, RawInput, Rect, Ui, WidgetRect};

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
    /// The highlight comes back at `last` with the next press, not before: what goes
    /// there is still loading.
    wait: bool,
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
    // No tooltips: the pointer rests on what's highlighted, which would show one each time
    // (a TV isn't run by a mouse, and "Refresh (F5)" means nothing there).
    let delay = if on { f32::INFINITY } else { 0.5 };
    if ctx.global_style().interaction.tooltip_delay != delay {
        ctx.all_styles_mut(|s| s.interaction.tooltip_delay = delay);
    }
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
    let memo = Memo { last: Some(Rect::from_center_size(at, egui::Vec2::splat(1.0))), pointer: None, wait: false };
    ctx.data_mut(|d| d.insert_temp(memo_id(), memo));
}

/// As [`start`], for a page still loading (search results): the highlight goes to what's
/// nearest `at` when the remote is next pressed.
pub(super) fn start_later(ctx: &Context, at: Pos2) {
    start(ctx, at);
    ctx.data_mut(|d| d.get_temp_mut_or_default::<Memo>(memo_id()).wait = true);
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
        None => held(ctx).or_else(|| in_front(&|l| sheets.contains(l))),
    };
    if let Some(layer) = trap {
        all.retain(|w| w.layer_id == layer);
    }
    stops(all, screen.width())
}

fn held_id() -> Id {
    Id::unique("dpad-held")
}

/// A sheet that leaves part of the screen uncovered (Settings, over the page but not the
/// player bar): the highlight stays on its layer while it's drawn, as on a dialog.
pub(super) fn hold(ui: &Ui) {
    let ctx = ui.ctx();
    if on(ctx) {
        let pass = ctx.cumulative_pass_nr();
        ctx.data_mut(|d| d.insert_temp(held_id(), (ui.layer_id(), pass)));
    }
}

/// The layer [`hold`] kept the highlight on, if it was drawn last frame.
fn held(ctx: &Context) -> Option<LayerId> {
    let pass = ctx.cumulative_pass_nr();
    ctx.data(|d| d.get_temp::<(LayerId, u64)>(held_id())).filter(|(_, at)| at + 1 >= pass).map(|(layer, _)| layer)
}

/// Where the highlight stops, among controls inside others. A card or a song's row is
/// one stop, as on a TV app: OK plays or opens it, and the remote's menu key opens its
/// menu (its ⋮). A bar across the whole screen (the player's) gives way to the buttons on
/// it, which would otherwise be out of reach.
fn stops(all: Vec<WidgetRect>, screen_width: f32) -> Vec<WidgetRect> {
    let inside = |outer: &WidgetRect, w: &WidgetRect| {
        w.id != outer.id && w.layer_id == outer.layer_id && outer.rect.contains_rect(w.rect) && w.rect.area() < outer.rect.area() * 0.8
    };
    let bar = |w: &WidgetRect| w.rect.width() >= screen_width * 0.9;
    all.iter()
        // A splitter or a scroll bar: dragged with a mouse, nothing to pick with a remote.
        .filter(|w| w.rect.width().min(w.rect.height()) >= 12.0)
        .filter(|w| {
            let holds = all.iter().any(|c| inside(w, c));
            // In a card or row: that's the stop, not this.
            let held = all.iter().any(|o| !bar(o) && inside(o, w));
            !(held || holds && bar(w))
        })
        .copied()
        .collect()
}

/// Going `dir` from `a`: the gap to `b`, how far off to the side `b` is, and how far apart
/// their middles are across the way: `None` when `b` isn't that way.
fn distance(a: Rect, b: Rect, dir: Dir) -> Option<(f32, f32, f32)> {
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
    Some((gap.max(0.0), off, (sa.center() - sb.center()).abs()))
}

/// The control to go to from `from`, going `dir`: in the nearest row (or column) that way
/// first, as TV apps go, and the one most in line with `from` in it. Down from the end of
/// a row of chips is the next row, even far to the left, not the player bar straight under
/// it; and down the end of a page that scrolls, the next part of it (just out of view), before the
/// player bar.
fn next(from: Rect, dir: Dir, among: &[WidgetRect], skip: Option<Id>) -> Option<WidgetRect> {
    let ways: Vec<((f32, f32, f32), WidgetRect)> =
        among.iter().filter(|w| Some(w.id) != skip).filter_map(|w| distance(from, w.rect, dir).map(|d| (d, *w))).collect();
    let nearest = ways.iter().map(|((gap, _, _), _)| *gap).min_by(f32::total_cmp)?;
    // A row: what starts within about this control's own size of the nearest.
    let along = if matches!(dir, Dir::Up | Dir::Down) { from.height() } else { from.width() };
    let band = nearest + (along * 0.75).clamp(16.0, 120.0);
    ways.into_iter()
        .filter(|((gap, _, _), _)| *gap <= band)
        .min_by(|((ga, oa, ca), _), ((gb, ob, cb), _)| (ga + 3.0 * oa + 0.05 * ca).total_cmp(&(gb + 3.0 * ob + 0.05 * cb)))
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
    if current.is_none() && (!dirs.is_empty() || enter || (memo.last.is_some() && !memo.wait)) {
        let from = memo.last.unwrap_or_else(|| Rect::from_center_size(ctx.content_rect().center(), egui::Vec2::splat(1.0)));
        // Kept for a page that's loaded since: the press shows what's at the spot.
        let first = if std::mem::take(&mut memo.wait) { None } else { dirs.first().and_then(|d| next(from, *d, &among, None)) };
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
        // The remote's menu key: what's highlighted opens its menu, as a right-click does.
        if menu_key() {
            for pressed in [true, false] {
                raw.events.push(Event::PointerButton { pos: at, button: egui::PointerButton::Secondary, pressed, modifiers: egui::Modifiers::NONE });
            }
        }
    }
    ctx.data_mut(|d| d.insert_temp(memo_id(), memo));
}

fn menu_key() -> bool {
    #[cfg(target_os = "android")]
    return crate::android::take_menu_key();
    #[cfg(not(target_os = "android"))]
    false
}

/// At the top of a list that scrolls, before what's in it: where its controls start, for
/// [`reveal`].
pub(super) fn mark(ui: &Ui) -> usize {
    ui.ctx().viewport(|v| v.this_pass.widgets.get_layer(ui.layer_id()).count())
}

/// Inside a list that scrolls, once what's in it is laid out: scroll the highlighted
/// control into view, if it's in this list: drawn since `mark`. (Where it is says nothing:
/// scrolled down, the list's content reaches up past the search box over it, and scrolling
/// to that box would scroll on and on.) `align` centres it (a page's rows), or `None` just
/// brings it in (a shelf's cards).
pub(super) fn reveal(ui: &Ui, mark: usize, align: Option<Align>) {
    let ctx = ui.ctx();
    if !on(ctx) {
        return;
    }
    let Some(id) = ctx.memory(|m| m.focused()) else { return };
    let found = ctx.viewport(|v| {
        let w = v.this_pass.widgets.get(id).copied()?;
        let (layer, at) = v.this_pass.widgets.order(id)?;
        let end = v.this_pass.widgets.get_layer(layer).count();
        (layer == ui.layer_id() && (mark..end).contains(&at)).then_some(w)
    });
    if let Some(w) = found {
        ui.scroll_to_rect(w.rect.expand(12.0), align);
    }
}

fn own_id() -> Id {
    Id::unique("dpad-own")
}

/// A control that shows its own highlight (a card grows, as on streaming apps), so
/// [`ring`] leaves it alone. Called by it each frame it has the highlight.
pub(super) fn draws_own(ctx: &Context, id: Id) {
    ctx.data_mut(|d| d.insert_temp(own_id(), id));
}

/// Whether `id` has the remote's highlight (on a TV, run by the remote).
pub(super) fn highlighted(ctx: &Context, id: Id) -> bool {
    on(ctx) && ctx.memory(|m| m.has_focus(id))
}

/// After the frame's widgets: what's highlighted stands out the way TV apps show it, with
/// no outline: a row, button or menu item gets a lit fill like the sidebar's current page,
/// an icon button a lit disc, and a card grows and lifts by itself ([`draws_own`]).
pub(super) fn ring(ctx: &Context) {
    if !on(ctx) {
        return;
    }
    let own = ctx.data_mut(|d| {
        let own = d.get_temp::<Id>(own_id());
        d.remove::<Id>(own_id());
        own
    });
    let Some(id) = ctx.memory(|m| m.focused()) else { return };
    if own == Some(id) {
        return;
    }
    let Some(w) = ctx.viewport(|v| v.this_pass.widgets.get(id).copied()) else { return };
    let r = w.interact_rect;
    if !r.is_positive() {
        return;
    }
    // Eased in as it moves from control to control.
    let t = ctx.animate_bool_with_time(Id::unique(("dpad-lit", id)), true, 0.12);
    let painter = ctx.layer_painter(LayerId::new(Order::Tooltip, Id::unique("dpad-ring")));
    let ink = crate::theme::text();
    // An icon button, about as wide as tall: a lit disc round it.
    let icon = r.width().max(r.height()) <= 64.0 && r.width() <= r.height() * 1.4;
    if icon {
        // A glow that fades out from it, so even a filled round button gets no edge.
        let base = r.width().max(r.height()) * 0.5;
        for (grow, alpha) in [(10.0, 0.05), (7.0, 0.07), (4.0, 0.10), (1.0, 0.10)] {
            painter.circle_filled(r.center(), base + grow, crate::theme::with_alpha(ink, alpha * t));
        }
        return;
    }
    // A pill for a short control, a rounded card for a tall one.
    // Lit inside its own edges: no rim round it.
    let frame = r;
    let radius = if frame.height() <= 56.0 { frame.height() * 0.5 } else { 12.0 };
    painter.rect_filled(frame, radius, crate::theme::with_alpha(ink, 0.13 * t));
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
        let ids: Vec<Id> = stops(p, 600.0).iter().map(|w| w.id).collect();
        assert!(ids.contains(&Id::unique(21u64)) && !ids.contains(&Id::unique(20u64)));
    }

    #[test]
    fn a_card_is_one_stop_not_its_buttons() {
        let mut p = page();
        // A ⋮ and a ▶ on the second card.
        p.push(w(30, 280.0, 180.0, 24.0, 24.0));
        p.push(w(31, 200.0, 100.0, 40.0, 40.0));
        let ids: Vec<Id> = stops(p, 600.0).iter().map(|w| w.id).collect();
        assert!(ids.contains(&Id::unique(11u64)));
        assert!(!ids.contains(&Id::unique(30u64)) && !ids.contains(&Id::unique(31u64)));
    }

    #[test]
    fn the_nearest_shown_control_takes_a_lost_highlight() {
        let mut p = page();
        p[3].interact_rect = Rect::NOTHING;
        let from = Rect::from_center_size(pos2(235.0, 135.0), vec2(1.0, 1.0));
        assert_ne!(nearest(from, &p).map(|w| w.id), Some(Id::unique(11)));
    }
}
