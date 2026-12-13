//! Searching on a TV: a keyboard on screen, run by the remote's arrows and OK, as TV
//! apps have it. What's typed shows at the top, the account's suggestions for it on the
//! right, and Search (or a suggestion) opens the results. A keyboard plugged into the TV
//! types into it too.
//!
//! The system's own search box isn't used: some TVs (Fire TV among them) never show a
//! keyboard for it.

use egui::{Align2, Color32, Id, Key, Rect, Sense, Ui, pos2, vec2};

use super::brand::{LIME, backdrop};
use super::{Action, App, Page, dpad, widgets};
use crate::theme::{self, icon};

/// The letters and digits, six to a row.
const KEYS: [&str; 6] = ["abcdef", "ghijkl", "mnopqr", "stuvwx", "yz1234", "567890"];

/// What the keys below the letters do.
#[derive(Clone, Copy, PartialEq)]
enum Do {
    Type(char),
    Space,
    Erase,
    Clear,
    Search,
    Suggestion(usize),
}

fn open_id() -> Id {
    Id::unique("tv-search-open")
}

/// The first frame since it opened: the highlight goes to the first key.
fn fresh_id() -> Id {
    Id::unique("tv-search-fresh")
}

/// Open the keyboard, starting from what's in the search box.
pub(super) fn open(app: &mut App, ctx: &egui::Context) {
    ctx.data_mut(|d| {
        d.insert_temp(open_id(), true);
        d.insert_temp(fresh_id(), true);
    });
    app.suggest_sel = None;
    app.suggest_due = Some(ctx.input(|i| i.time));
}

/// Typed on a phone connected to the TV: the keyboard shows it as it's typed, and `go`
/// searches it. The TV's own remote goes on working alongside.
pub(super) fn typed(app: &mut App, ctx: &egui::Context, text: String, go: bool) {
    app.search_text = text;
    if go {
        let q = app.search_text.trim().to_owned();
        self::go(app, ctx, q);
        return;
    }
    if !is_open(ctx) {
        open(app, ctx);
    }
    changed(app, ctx);
    if app.search_text.trim().is_empty() {
        app.suggestions = Default::default();
    }
}

pub(super) fn is_open(ctx: &egui::Context) -> bool {
    ctx.data(|d| d.get_temp(open_id())).unwrap_or(false)
}

/// Close it (Back on the remote), the highlight back on the search box: whether it was open.
pub(super) fn close(app: &App, ctx: &egui::Context) -> bool {
    let was = is_open(ctx);
    ctx.data_mut(|d| d.insert_temp(open_id(), false));
    if was {
        match ctx.data(|d| d.get_temp::<Id>(Id::unique("search-field"))) {
            Some(id) => ctx.memory_mut(|m| m.request_focus(id)),
            None => {
                if let Some(r) = app.search_rect {
                    dpad::start(ctx, r.center());
                }
            }
        }
    }
    was
}

fn changed(app: &mut App, ctx: &egui::Context) {
    app.suggest_sel = None;
    // A moment after the last key, not one request a key.
    app.suggest_due = Some(ctx.input(|i| i.time) + 0.25);
}

/// The keyboard, over everything, while it's open.
pub(super) fn show(app: &mut App, ctx: &egui::Context) {
    if !is_open(ctx) {
        return;
    }
    egui::Area::new(Id::unique("tv-search"))
        .order(egui::Order::Foreground)
        .fixed_pos(ctx.viewport_rect().min)
        .show(ctx, |ui| keyboard(app, ui));
    ctx.move_to_top(egui::LayerId::new(egui::Order::Foreground, Id::unique("tv-search")));
}

fn keyboard(app: &mut App, ui: &mut Ui) {
    let ctx = ui.ctx().clone();
    let full = ctx.viewport_rect();
    let safe = ctx.content_rect();
    // A backdrop over the whole screen that takes clicks: the remote stays on the keyboard.
    let _ = ui.interact(full, ui.scope_id().with("backdrop"), Sense::click());
    backdrop(ui, full, ui.input(|i| i.time) as f32);
    let p = ui.painter().clone();
    let k = (safe.height() / 540.0).min(safe.width() / 960.0).max(0.4);
    let (mx, my) = (58.0 * k, 34.0 * k);
    let area = Rect::from_min_max(safe.min + vec2(mx, my), safe.max - vec2(mx, my));

    // What's typed, across the top.
    let field = Rect::from_min_size(area.min, vec2(area.width(), 54.0 * k));
    p.rect_filled(field, field.height() / 2.0, Color32::from_white_alpha(18));
    widgets::icon_at(ui, pos2(field.left() + 30.0 * k, field.center().y), icon::SEARCH, 22.0 * k, LIME);
    let typed = app.search_text.clone();
    let text_left = field.left() + 56.0 * k;
    let end = if typed.is_empty() {
        p.text(pos2(text_left, field.center().y), Align2::LEFT_CENTER, crate::tr!("tv-search-hint"), theme::regular(22.0 * k), Color32::from_white_alpha(120));
        text_left
    } else {
        let g = p.layout_no_wrap(typed.clone(), theme::semibold(24.0 * k), Color32::WHITE);
        let w = g.size().x;
        p.galley(pos2(text_left, field.center().y - g.size().y / 2.0), g, Color32::WHITE);
        text_left + w + 3.0 * k
    };
    // The caret, blinking.
    if (ui.input(|i| i.time) * 2.0) as i64 % 2 == 0 {
        p.line_segment([pos2(end, field.center().y - 14.0 * k), pos2(end, field.center().y + 14.0 * k)], egui::Stroke::new(2.0 * k, LIME));
    }
    ctx.request_repaint_after(std::time::Duration::from_millis(500));

    let mut pressed = None;
    let gap = 8.0 * k;
    let pad_top = field.bottom() + 24.0 * k;
    // Eight rows (six of letters and digits, the space row, Search), as big as fit.
    let key_size = ((area.bottom() - pad_top - 7.0 * gap) / 8.0).clamp(30.0 * k, 52.0 * k);
    let pad_left = area.left();
    let mut first_key = None;
    // The letters and digits.
    for (row, letters) in KEYS.iter().enumerate() {
        for (col, c) in letters.chars().enumerate() {
            let rect = Rect::from_min_size(pos2(pad_left + col as f32 * (key_size + gap), pad_top + row as f32 * (key_size + gap)), vec2(key_size, key_size));
            first_key.get_or_insert(rect.center());
            if key(ui, rect, Id::unique(("tv-key", c)), &c.to_string(), None, false, k) {
                pressed = Some(Do::Type(c));
            }
        }
    }
    // Space, erase and clear under them; Search under those, across.
    let pad_w = 6.0 * key_size + 5.0 * gap;
    let y = pad_top + KEYS.len() as f32 * (key_size + gap);
    let wide = (pad_w - 2.0 * gap) / 3.0;
    let row = [
        (Do::Space, crate::tr!("tv-search-space"), None),
        (Do::Erase, crate::tr!("tv-search-erase"), Some(icon::CHEVRON_LEFT)),
        (Do::Clear, crate::tr!("tv-search-clear"), None),
    ];
    for (i, (what, label, glyph)) in row.into_iter().enumerate() {
        let rect = Rect::from_min_size(pos2(pad_left + i as f32 * (wide + gap), y), vec2(wide, key_size));
        if key(ui, rect, Id::unique(("tv-key-do", i)), label, glyph, false, k) {
            pressed = Some(what);
        }
    }
    let search = Rect::from_min_size(pos2(pad_left, y + key_size + gap), vec2(pad_w, key_size));
    if key(ui, search, Id::unique("tv-key-search"), crate::tr!("tv-search-go"), Some(icon::SEARCH), true, k) {
        pressed = Some(Do::Search);
    }

    // Suggestions for what's typed, on the right.
    let right = Rect::from_min_max(pos2(pad_left + pad_w + 44.0 * k, pad_top), pos2(area.right(), area.bottom()));
    let fresh = app.suggestions.0 == app.search_text.trim();
    let suggestions: Vec<String> = if fresh { app.suggestions.1.iter().map(|s| s.text.clone()).take(7).collect() } else { Vec::new() };
    if suggestions.is_empty() {
        let note = if typed.trim().is_empty() { crate::tr!("tv-search-start") } else { crate::tr!("tv-search-enter") };
        p.text(pos2(right.left(), right.top() + 18.0 * k), Align2::LEFT_CENTER, note, theme::regular(18.0 * k), Color32::from_white_alpha(140));
    } else {
        p.text(pos2(right.left(), right.top() + 12.0 * k), Align2::LEFT_CENTER, crate::tr!("tv-search-suggestions"), theme::semibold(15.0 * k), Color32::from_white_alpha(150));
        let row_h = 46.0 * k;
        for (i, s) in suggestions.iter().enumerate() {
            let rect = Rect::from_min_size(pos2(right.left(), right.top() + 34.0 * k + i as f32 * (row_h + 6.0 * k)), vec2(right.width(), row_h));
            if suggestion(ui, rect, i, s, k) {
                pressed = Some(Do::Suggestion(i));
            }
        }
    }

    // A keyboard on the TV types too; Back closes.
    let (text, erase) = ui.input(|i| {
        let text: String = i.events.iter().filter_map(|e| if let egui::Event::Text(t) = e { Some(t.as_str()) } else { None }).collect();
        (text, i.key_pressed(Key::Backspace))
    });
    if !text.is_empty() {
        app.search_text.push_str(&text);
        changed(app, &ctx);
    }
    if erase {
        pressed = Some(Do::Erase);
    }
    let back = ui.input_mut(|i| i.consume_key(egui::Modifiers::NONE, Key::Escape));
    // The highlight starts on the first key.
    if ctx.data_mut(|d| d.remove_temp::<bool>(fresh_id())).unwrap_or(false)
        && let Some(at) = first_key
    {
        dpad::start(&ctx, at);
    }
    match pressed {
        Some(Do::Type(c)) => {
            app.search_text.push(c);
            changed(app, &ctx);
        }
        Some(Do::Space) => {
            if !app.search_text.is_empty() && !app.search_text.ends_with(' ') {
                app.search_text.push(' ');
                changed(app, &ctx);
            }
        }
        Some(Do::Erase) => {
            app.search_text.pop();
            changed(app, &ctx);
        }
        Some(Do::Clear) => {
            app.search_text.clear();
            changed(app, &ctx);
        }
        Some(Do::Search) => go(app, &ctx, app.search_text.trim().to_owned()),
        Some(Do::Suggestion(i)) => {
            if let Some(q) = suggestions.get(i).cloned() {
                app.search_text.clone_from(&q);
                go(app, &ctx, q);
            }
        }
        None => {}
    }
    if back {
        close(app, &ctx);
    }
}

/// The results for `q`, and the keyboard closes.
fn go(app: &mut App, ctx: &egui::Context, q: String) {
    if q.is_empty() {
        return;
    }
    app.suggestions = Default::default();
    app.actions.push(Action::Go(Page::Search(q)));
    ctx.data_mut(|d| d.insert_temp(open_id(), false));
    // The first result, at the top of the page under the search box, once they're in.
    let at = app.search_rect.map_or(ctx.content_rect().center(), |r| egui::pos2(r.left() + 40.0, r.bottom() + 120.0));
    dpad::start_later(ctx, at);
}

/// A key: lime with dark text when highlighted, as the brand's buttons are.
fn key(ui: &mut Ui, rect: Rect, id: Id, label: &str, glyph: Option<char>, main: bool, k: f32) -> bool {
    let r = widgets::named(ui.interact(rect, id, Sense::click()), label);
    let lit = r.has_focus() || r.hovered();
    if r.has_focus() {
        dpad::draws_own(ui.ctx(), r.id);
    }
    let p = ui.painter();
    let radius = 12.0 * k;
    let (fill, ink) = match (lit, main) {
        (true, _) => (LIME, theme::on_fill(LIME)),
        (false, true) => (Color32::from_rgba_unmultiplied(0xC6, 0xFF, 0x3D, 60), Color32::WHITE),
        (false, false) => (Color32::from_white_alpha(16), Color32::from_white_alpha(230)),
    };
    let face = if lit { rect.expand(2.0 * k) } else { rect };
    p.rect_filled(face, radius, fill);
    let font = if label.chars().count() == 1 { theme::semibold(24.0 * k) } else { theme::semibold(16.0 * k) };
    match glyph {
        Some(g) => {
            let gl = p.layout_no_wrap(label.to_owned(), font.clone(), ink);
            let w = gl.size().x + 26.0 * k;
            let left = face.center().x - w / 2.0;
            widgets::icon_at(ui, pos2(left + 9.0 * k, face.center().y), g, 18.0 * k, ink);
            p.galley(pos2(left + 26.0 * k, face.center().y - gl.size().y / 2.0), gl, ink);
        }
        None => {
            p.text(face.center(), Align2::CENTER_CENTER, label, font, ink);
        }
    }
    r.clicked()
}

/// A suggestion's row: a search for it.
fn suggestion(ui: &mut Ui, rect: Rect, i: usize, text: &str, k: f32) -> bool {
    let r = widgets::named(ui.interact(rect, Id::unique(("tv-suggest", i)), Sense::click()), text);
    let lit = r.has_focus() || r.hovered();
    if r.has_focus() {
        dpad::draws_own(ui.ctx(), r.id);
    }
    let p = ui.painter();
    if lit {
        p.rect_filled(rect, 12.0 * k, LIME);
    }
    let ink = if lit { theme::on_fill(LIME) } else { Color32::from_white_alpha(230) };
    widgets::icon_at(ui, pos2(rect.left() + 22.0 * k, rect.center().y), icon::SEARCH, 17.0 * k, ink);
    p.text(pos2(rect.left() + 46.0 * k, rect.center().y), Align2::LEFT_CENTER, text, theme::semibold(19.0 * k), ink);
    r.clicked()
}
