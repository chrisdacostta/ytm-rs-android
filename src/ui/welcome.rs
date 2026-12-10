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

fn welcome(app: &mut App, ctx: &egui::Context) {
    let mut choice = None;
    cover(ctx, "welcome", theme::bg(), |ui, safe| {
        let inner = safe.shrink2(vec2(28.0, 24.0));
        let mid = inner.center().y - 80.0;
        let logo = Rect::from_center_size(pos2(inner.center().x, mid - 70.0), vec2(104.0, 104.0));
        let png = crate::appicon::get("official").png(256);
        egui::Image::from_bytes("bytes://welcome-logo.png", png).corner_radius(24.0).paint_at(ui, logo);
        ui.painter().text(pos2(inner.center().x, mid + 18.0), Align2::CENTER_CENTER, crate::tr!("welcome-title"), theme::bold(28.0), theme::text());
        let sub = ui.painter().layout(crate::tr!("welcome-sub").to_owned(), theme::regular(15.0), theme::text_dim(), inner.width() - 20.0);
        let sub_pos = pos2(inner.center().x - sub.size().x / 2.0, mid + 44.0);
        ui.painter().galley(sub_pos, sub, theme::text_dim());

        let width = inner.width();
        let google = Rect::from_min_size(pos2(inner.left(), inner.bottom() - 150.0), vec2(width, 54.0));
        let guest = Rect::from_min_size(pos2(inner.left(), google.bottom() + 12.0), vec2(width, 54.0));
        if button(ui, google, "welcome-google", crate::tr!("welcome-google"), Color32::WHITE, Color32::from_rgb(0x1F, 0x1F, 0x1F), Some(google_mark)) {
            choice = Some(true);
        }
        if button(ui, guest, "welcome-guest", crate::tr!("welcome-guest"), theme::glass(0.10), theme::text(), None) {
            choice = Some(false);
        }
        let note = ui.painter().layout(crate::tr!("welcome-note").to_owned(), theme::regular(12.5), theme::text_dim(), width);
        ui.painter().galley(pos2(inner.center().x - note.size().x / 2.0, guest.bottom() + 14.0), note, theme::text_dim());
    });
    if let Some(google) = choice {
        app.welcomed = true;
        app.welcomed_now = true;
        if google {
            app.start_sign_in(ctx);
        }
    }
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
    let fill = if response.is_pointer_button_down_on() { theme::with_alpha(fill, 0.8) } else { fill };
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
