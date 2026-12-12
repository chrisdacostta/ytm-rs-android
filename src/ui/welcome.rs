//! What the phone shows over everything else once: a welcome on the very first start
//! (sign in with Google, or go on without an account), and after an update what's new.

use egui::{Align2, Color32, Rect, Sense, Ui, pos2, vec2};

use super::{App, widgets};
use crate::theme;

/// What's new in this version, shown once after updating to it.
fn news() -> [&'static str; 6] {
    [
        crate::tr!("whatsnew-friends"),
        crate::tr!("whatsnew-update"),
        crate::tr!("whatsnew-home"),
        crate::tr!("whatsnew-ranking"),
        crate::tr!("whatsnew-sound"),
        crate::tr!("whatsnew-downloads"),
    ]
}

pub(super) fn overlays(app: &mut App, ctx: &egui::Context) {
    if !app.welcomed {
        welcome(app, ctx);
        return;
    }
    let Some(now) = crate::android::version_code() else { return };
    match app.seen_version {
        // Installed fresh, welcomed just now: nothing is new to them.
        None if app.welcomed_now => app.seen_version = Some(now),
        Some(seen) if seen >= now => {}
        _ => whats_new(app, ctx, now),
    }
}

/// A layer over the whole screen that takes every tap, painted with `fill`.
fn cover(ctx: &egui::Context, id: &str, fill: Color32, body: impl FnOnce(&mut Ui, Rect)) {
    let screen = ctx.viewport_rect();
    let safe = ctx.content_rect();
    egui::Area::new(egui::Id::unique(id)).order(egui::Order::Foreground).fixed_pos(screen.min).show(ctx, |ui| {
        let (_, _) = ui.allocate_exact_size(screen.size(), Sense::click_and_drag());
        ui.painter().rect_filled(screen, 0.0, fill);
        body(ui, safe);
    });
}

/// Seconds since `id` was first drawn, for an entrance; it keeps redrawing until `until`.
pub(super) fn since(ctx: &egui::Context, id: &str, until: f64) -> f64 {
    let key = egui::Id::unique(("since", id));
    let now = ctx.input(|i| i.time);
    let t0 = ctx.data_mut(|d| *d.get_temp_mut_or_insert_with(key, || now));
    let t = now - t0;
    if t < until {
        ctx.request_repaint();
    }
    t
}

/// 0 before `start`, then easing out to 1 over `len` seconds.
pub(super) fn ease(t: f64, start: f64, len: f64) -> f32 {
    let x = ((t - start) / len).clamp(0.0, 1.0) as f32;
    1.0 - (1.0 - x).powi(3)
}

/// The app's logo (the classic one, as on the launcher), drawn as shapes so it's sharp
/// at any size: `width` is the red shape's width, centred on `c`.
pub(super) fn logo(painter: &egui::Painter, c: egui::Pos2, width: f32, alpha: f32) {
    let k = width / 240.0;
    let at = |x: f32, y: f32| c + vec2((x - 128.0) * k, (y - 128.0) * k);
    let red = Color32::from_rgb(0xFF, 0x00, 0x00).gamma_multiply(alpha);
    let white = Color32::WHITE.gamma_multiply(alpha);
    painter.rect_filled(Rect::from_min_max(at(8.0, 43.0), at(248.0, 213.0)), 41.0 * k, red);
    for x in [94.5, 161.5] {
        painter.circle_filled(at(x, 97.5), 15.0 * k, white);
    }
    // The smile: an arc of the circle through its ends and its lowest point.
    let (centre, r) = ((128.0, 121.55), 48.95);
    let (a0, a1) = ((143.0_f32 - 121.55).atan2(172.0 - 128.0), (143.0_f32 - 121.55).atan2(84.0 - 128.0));
    let pts: Vec<_> = (0..=32).map(|i| {
        let a = a0 + (a1 - a0) * i as f32 / 32.0;
        at(centre.0 + r * a.cos(), centre.1 + r * a.sin())
    }).collect();
    let (first, last) = (pts[0], pts[pts.len() - 1]);
    painter.add(egui::Shape::line(pts, egui::Stroke::new(17.0 * k, white)));
    painter.circle_filled(first, 8.5 * k, white);
    painter.circle_filled(last, 8.5 * k, white);
}

/// Album and song covers from Home, for the welcome's wall: what the app already loads
/// (for a first start, Home's guest picks), never pictures shipped with it.
fn covers(app: &App) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for shelf in app.home.iter().flat_map(|h| h.shelves.iter()) {
        match &shelf.kind {
            crate::model::ShelfKind::Cards(cards) => {
                out.extend(cards.iter().filter(|c| !c.round).filter_map(|c| crate::model::pick(&c.thumbs, 300)).map(str::to_owned));
            }
            crate::model::ShelfKind::Songs { tracks, .. } => {
                out.extend(tracks.iter().filter_map(|t| crate::model::pick(&t.thumbs, 300)).map(str::to_owned));
            }
        }
    }
    let mut seen = std::collections::HashSet::new();
    out.retain(|u| seen.insert(u.clone()));
    out.truncate(36);
    out
}

/// A colour for a tile still without a cover: deep reds, purples and blues, so the wall
/// is never empty while covers load.
fn tile_colour(i: usize) -> Color32 {
    const COLOURS: [(u8, u8, u8); 6] = [(0x8E, 0x1B, 0x2A), (0x4B, 0x23, 0x7A), (0x1E, 0x3A, 0x6E), (0x7A, 0x2E, 0x5C), (0x2C, 0x55, 0x6B), (0x6B, 0x1F, 0x1F)];
    let (r, g, b) = COLOURS[i % COLOURS.len()];
    Color32::from_rgb(r, g, b)
}

/// A vertical gradient over `rect`, from `top` to `bottom`.
fn gradient(painter: &egui::Painter, rect: Rect, top: Color32, bottom: Color32) {
    let mut mesh = egui::Mesh::default();
    mesh.colored_vertex(rect.left_top(), top);
    mesh.colored_vertex(rect.right_top(), top);
    mesh.colored_vertex(rect.left_bottom(), bottom);
    mesh.colored_vertex(rect.right_bottom(), bottom);
    mesh.add_triangle(0, 1, 2);
    mesh.add_triangle(1, 3, 2);
    painter.add(egui::Shape::mesh(mesh));
}

/// The wall behind the welcome: columns of tall, oval-ended covers drifting up and down
/// in turn, over the whole screen (under the status bar and the notch too).
fn wall(ui: &Ui, screen: Rect, urls: &[String], appear: f32) {
    let cols = if screen.width() > 700.0 { 5 } else { 3 };
    let gap = 10.0;
    let w = (screen.width() + gap * 2.0 - gap * (cols as f32 - 1.0)) / cols as f32;
    let h = w * 1.42;
    let step = h + gap;
    let rows = (screen.height() / step).ceil() as usize + 2;
    let now = ui.input(|i| i.time);
    // Covers are square: the middle of each, as wide as the tile is.
    let crop = (w / h).min(1.0);
    let uv = Rect::from_min_max(pos2(0.5 - crop / 2.0, 0.0), pos2(0.5 + crop / 2.0, 1.0));
    for c in 0..cols {
        let x = screen.left() - gap + c as f32 * (w + gap);
        // Alternate columns drift opposite ways, each at its own pace and starting point.
        let dir = if c % 2 == 0 { 1.0 } else { -1.0 };
        let speed = 14.0 + 4.0 * (c % 3) as f32;
        let shift = ((now as f32 * speed * dir + c as f32 * h * 0.45) % step + step) % step;
        // They also rise into place as the screen appears.
        let enter = (1.0 - appear) * (60.0 + 30.0 * c as f32);
        for r in 0..rows {
            let y = screen.top() - step + r as f32 * step + shift + enter;
            let tile = Rect::from_min_size(pos2(x, y), vec2(w, h));
            if !tile.intersects(screen) {
                continue;
            }
            let i = c * 7 + r * 3;
            let radius = w / 2.0;
            ui.painter().rect_filled(tile, radius, tile_colour(i).gamma_multiply(appear));
            if !urls.is_empty() {
                widgets::paint_remote(ui, &urls[i % urls.len()], tile, radius, uv, Color32::WHITE.gamma_multiply(appear));
            }
        }
    }
}

fn welcome(app: &mut App, ctx: &egui::Context) {
    let mut choice = None;
    let t = since(ctx, "welcome", 1.6);
    let urls = covers(app);
    cover(ctx, "welcome", theme::bg(), |ui, safe| {
        let screen = ui.ctx().viewport_rect();
        // It moves for as long as the screen is up.
        ui.ctx().request_repaint();
        wall(ui, screen, &urls, ease(t, 0.0, 0.9));
        // Darker at the top, for the status bar's icons, and into the background at the
        // bottom, where the words and buttons sit.
        let bg = theme::bg();
        gradient(ui.painter(), Rect::from_min_max(screen.min, pos2(screen.right(), safe.top() + 70.0)), Color32::from_black_alpha(200), Color32::TRANSPARENT);
        let fade_top = screen.bottom() - screen.height() * 0.62;
        gradient(ui.painter(), Rect::from_min_max(pos2(screen.left(), fade_top), screen.max), Color32::TRANSPARENT, bg);
        ui.painter().rect_filled(Rect::from_min_max(pos2(screen.left(), screen.bottom() - screen.height() * 0.34), screen.max), 0.0, bg.gamma_multiply(0.85));

        // Everything to read or tap stays in the safe area: clear of the notch and bars.
        let inner = safe.shrink2(vec2(24.0, 20.0));
        let rise = |start: f64| {
            let e = ease(t, start, 0.55);
            (e, 18.0 * (1.0 - e))
        };
        let width = inner.width();
        let google = Rect::from_min_size(pos2(inner.left(), inner.bottom() - 150.0), vec2(width, 54.0));
        let guest = Rect::from_min_size(pos2(inner.left(), google.bottom() + 12.0), vec2(width, 54.0));

        // A small logo and the app's name, then the welcome.
        let (a, dy) = rise(0.35);
        let head_y = google.top() - 150.0 + dy;
        logo(ui.painter(), pos2(inner.left() + 22.0, head_y), 44.0, a);
        ui.painter().text(pos2(inner.left() + 54.0, head_y), Align2::LEFT_CENTER, "ytm-rs", theme::bold(18.0), theme::text().gamma_multiply(a));
        let (a, dy) = rise(0.45);
        ui.painter().text(pos2(inner.left(), head_y + 46.0 + dy), Align2::LEFT_CENTER, crate::tr!("welcome-title"), theme::bold(32.0), theme::text().gamma_multiply(a));
        let (a, dy) = rise(0.55);
        let sub = ui.painter().layout(crate::tr!("welcome-sub").to_owned(), theme::regular(15.0), theme::text_dim().gamma_multiply(a), width);
        ui.painter().galley(pos2(inner.left(), head_y + 70.0 + dy), sub, theme::text_dim());

        // The two buttons rise in after the words; Google's has a light sweeping across it.
        let (a, dy) = rise(0.7);
        ui.scope(|ui| {
            ui.multiply_opacity(a);
            let r = google.translate(vec2(0.0, dy));
            if button(ui, r, "welcome-google", crate::tr!("welcome-google"), Color32::WHITE, Color32::from_rgb(0x1F, 0x1F, 0x1F), Some(google_mark)) && a > 0.5 {
                choice = Some(true);
            }
            sheen(ui, r, t);
        });
        let (a, dy) = rise(0.82);
        ui.scope(|ui| {
            ui.multiply_opacity(a);
            let r = guest.translate(vec2(0.0, dy));
            if button(ui, r, "welcome-guest", crate::tr!("welcome-guest"), theme::glass(0.14), theme::text(), None) && a > 0.5 {
                choice = Some(false);
            }
            let note = ui.painter().layout(crate::tr!("welcome-note").to_owned(), theme::regular(12.5), theme::text_dim(), width);
            ui.painter().galley(pos2(inner.center().x - note.size().x / 2.0, r.bottom() + 12.0), note, theme::text_dim());
        });
    });
    if let Some(google) = choice {
        app.welcomed = true;
        app.welcomed_now = true;
        if google {
            app.start_sign_in(ctx);
        }
    }
}

/// A soft band of shade that sweeps across `rect` every few seconds, asking for a tap.
fn sheen(ui: &Ui, rect: Rect, t: f64) {
    let cycle = 3.2;
    let x = ((t - 1.4).max(0.0) % cycle / 0.9) as f32;
    if x >= 1.0 || t < 1.4 {
        return;
    }
    let cx = rect.left() - 40.0 + (rect.width() + 80.0) * x;
    let band = Rect::from_min_max(pos2((cx - 28.0).max(rect.left() + 10.0), rect.top()), pos2((cx + 28.0).min(rect.right() - 10.0), rect.bottom()));
    if band.width() <= 0.0 {
        return;
    }
    let p = ui.painter().with_clip_rect(rect.shrink2(vec2(rect.height() / 2.0 - 6.0, 0.0)));
    let mut mesh = egui::Mesh::default();
    let clear = Color32::from_black_alpha(0);
    let glow = Color32::from_black_alpha(22);
    let mid = band.center().x;
    for (xx, c) in [(band.left(), clear), (mid, glow), (band.right(), clear)] {
        mesh.colored_vertex(pos2(xx, band.top()), c);
        mesh.colored_vertex(pos2(xx, band.bottom()), c);
    }
    for k in 0..2_u32 {
        let i = k * 2;
        mesh.add_triangle(i, i + 1, i + 2);
        mesh.add_triangle(i + 1, i + 3, i + 2);
    }
    p.add(egui::Shape::mesh(mesh));
}

fn whats_new(app: &mut App, ctx: &egui::Context, now: u64) {
    let accent = app.accent_color();
    let mut done = false;
    cover(ctx, "whats-new", Color32::from_black_alpha(170), |ui, safe| {
        let width = (safe.width() - 32.0).min(460.0);
        let font = theme::regular(14.5);
        let lines: Vec<_> = news().iter().map(|t| ui.painter().layout((*t).to_owned(), font.clone(), theme::text(), width - 64.0)).collect();
        let height = 74.0 + lines.iter().map(|g| g.size().y + 14.0).sum::<f32>() + 86.0;
        let card = Rect::from_min_size(pos2(safe.center().x - width / 2.0, safe.bottom() - height - 16.0), vec2(width, height));
        ui.painter().rect_filled(card, 22.0, theme::menu_fill_solid());
        ui.painter().text(pos2(card.left() + 22.0, card.top() + 34.0), Align2::LEFT_CENTER, crate::tr!("whatsnew-title"), theme::bold(21.0), theme::text());
        let mut y = card.top() + 70.0;
        for g in lines {
            ui.painter().circle_filled(pos2(card.left() + 30.0, y + 9.0), 4.0, accent);
            let h = g.size().y;
            ui.painter().galley(pos2(card.left() + 46.0, y), g, theme::text());
            y += h + 14.0;
        }
        let ok = Rect::from_min_size(pos2(card.left() + 18.0, card.bottom() - 70.0), vec2(width - 36.0, 52.0));
        done = button(ui, ok, "whats-new-ok", crate::tr!("whatsnew-ok"), accent, theme::on_fill(accent), None);
    });
    if done {
        app.seen_version = Some(now);
    }
}

fn button(ui: &mut Ui, rect: Rect, id: &str, label: &str, fill: Color32, ink: Color32, mark: Option<fn(&Ui, egui::Pos2)>) -> bool {
    let response = widgets::named(ui.interact(rect, ui.scope_id().with(id), Sense::click()), label);
    // It gives a little under the finger, and springs back.
    let press = ui.ctx().animate_bool_with_time(ui.scope_id().with((id, "press")), response.is_pointer_button_down_on(), 0.12);
    let rect = Rect::from_center_size(rect.center(), rect.size() * (1.0 - 0.04 * press));
    let fill = if response.is_pointer_button_down_on() { theme::with_alpha(fill, 0.85) } else { fill };
    ui.painter().rect_filled(rect, rect.height() / 2.0, fill);
    let text = ui.painter().layout_no_wrap(label.to_owned(), theme::semibold(16.0), ink);
    let mark_w = if mark.is_some() { 30.0 } else { 0.0 };
    let start = rect.center().x - (text.size().x + mark_w) / 2.0;
    if let Some(mark) = mark {
        mark(ui, pos2(start + 10.0, rect.center().y));
    }
    ui.painter().galley(pos2(start + mark_w, rect.center().y - text.size().y / 2.0), text, ink);
    response.clicked()
}

/// A small four-colour "G" ring, drawn: it says the sign-in is Google's.
fn google_mark(ui: &Ui, c: egui::Pos2) {
    let colors = [
        Color32::from_rgb(0xEA, 0x43, 0x35),
        Color32::from_rgb(0xFB, 0xBC, 0x05),
        Color32::from_rgb(0x34, 0xA8, 0x53),
        Color32::from_rgb(0x42, 0x85, 0xF4),
    ];
    let r = 8.0;
    for (i, color) in colors.iter().enumerate() {
        let a0 = std::f32::consts::FRAC_PI_2 * i as f32 - 2.4;
        let pts: Vec<_> = (0..=8).map(|k| {
            let a = a0 + std::f32::consts::FRAC_PI_2 * k as f32 / 8.0;
            c + vec2(a.cos(), a.sin()) * r
        }).collect();
        ui.painter().add(egui::Shape::line(pts, egui::Stroke::new(3.0, *color)));
    }
    ui.painter().line_segment([c, c + vec2(r, 0.0)], egui::Stroke::new(3.0, colors[3]));
}
