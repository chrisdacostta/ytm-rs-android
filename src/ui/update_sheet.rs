//! The phone's update, as a sheet that slides up over the app: what's out, then the
//! download with a ring that fills around the logo and the megabytes counting up, then
//! a check mark as Android's installer takes over. "Later" or "Hide" puts it away; the
//! banner on Home brings it back.

use egui::{Align2, Color32, Rect, Sense, Ui, pos2, vec2};

use super::welcome::{ease, logo, since};
use super::{App, widgets};
use crate::android::update::{self, Status};
use crate::theme;

const HEIGHT: f32 = 372.0;

fn hidden_id() -> egui::Id {
    egui::Id::unique("update-sheet-hidden")
}

/// Whether the sheet was put away (the banner on Home shows instead).
pub(super) fn hidden(ctx: &egui::Context) -> bool {
    ctx.data(|d| d.get_temp::<bool>(hidden_id())).unwrap_or(false)
}

/// Bring the sheet back up.
pub(super) fn show(ctx: &egui::Context) {
    ctx.data_mut(|d| d.insert_temp(hidden_id(), false));
}

fn hide(ctx: &egui::Context) {
    ctx.data_mut(|d| d.insert_temp(hidden_id(), true));
}

fn start(ctx: &egui::Context) {
    let c = ctx.clone();
    update::start(move || c.request_repaint());
}

pub(super) fn sheet(app: &App, ctx: &egui::Context) {
    let c = ctx.clone();
    update::check_once(move || c.request_repaint());
    let status = update::status();
    // Not over the welcome screen, nor before there's anything to say.
    let wanted = app.welcomed && !matches!(status, Status::None) && !hidden(ctx);
    let open = ctx.animate_bool_with_time_and_easing(egui::Id::unique("update-sheet-open"), wanted, 0.4, egui::emath::easing::cubic_out);
    if open <= 0.0 || matches!(status, Status::None) {
        return;
    }
    let accent = app.accent_color();
    let screen = ctx.viewport_rect();
    let safe = ctx.content_rect();
    egui::Area::new(egui::Id::unique("update-sheet")).order(egui::Order::Foreground).fixed_pos(screen.min).show(ctx, |ui| {
        let (_, back) = ui.allocate_exact_size(screen.size(), Sense::click());
        ui.painter().rect_filled(screen, 0.0, Color32::from_black_alpha((170.0 * open) as u8));
        let width = (safe.width() - 20.0).min(480.0);
        let top = safe.bottom() - HEIGHT - 10.0 + (1.0 - open) * (HEIGHT + 40.0);
        let card = Rect::from_min_size(pos2(safe.center().x - width / 2.0, top), vec2(width, HEIGHT));
        ui.painter().rect_filled(card, 26.0, theme::menu_fill_solid());
        // The grab handle.
        ui.painter().rect_filled(Rect::from_center_size(pos2(card.center().x, card.top() + 12.0), vec2(38.0, 4.0)), 2.0, theme::glass(0.25));
        let busy = matches!(status, Status::Downloading(..));
        if back.clicked() && !card.contains(back.interact_pointer_pos().unwrap_or_default()) && !busy {
            hide(ui.ctx());
        }
        let size_mb = |a: &update::Available| a.size as f64 / 1_048_576.0;
        let ring_at = pos2(card.center().x, card.top() + 94.0);
        match &status {
            Status::None => {}
            Status::Available(a) | Status::Failed(a, _) => {
                let failed = matches!(status, Status::Failed(..));
                let t = since(ui.ctx(), "update-offer", 1.2);
                // The logo breathes over a pulsing ring in the accent colour.
                let beat = ((ui.input(|i| i.time) * 2.2).sin() as f32 * 0.5 + 0.5) * ease(t, 0.3, 0.4);
                ui.painter().circle_filled(ring_at, 50.0 + 6.0 * beat, theme::with_alpha(accent, 0.10 + 0.08 * beat));
                ui.painter().circle_filled(ring_at, 44.0, theme::with_alpha(accent, 0.18));
                logo(ui.painter(), ring_at, 58.0 * (0.8 + 0.2 * ease(t, 0.0, 0.5)), 1.0);
                ui.ctx().request_repaint();
                let (title, sub) = if failed {
                    (crate::tr!("update-failed").to_owned(), crate::tr!("update-failed-note").to_owned())
                } else {
                    let size = format!("{:.1}", size_mb(a));
                    (crate::tr!("update-available").to_owned(), crate::tr!("update-version-size", version = a.version.as_str(), size = size.as_str()))
                };
                lines(ui, card, &title, &sub, crate::tr!("update-sheet-note"));
                let (go, later) = buttons(ui, card, if failed { crate::tr!("update-retry-short") } else { crate::tr!("update-now") }, crate::tr!("update-later"), accent);
                if go {
                    start(ui.ctx());
                }
                if later {
                    hide(ui.ctx());
                }
            }
            Status::Downloading(a, p) => {
                // The ring follows the download smoothly rather than in jumps.
                let shown = ui.ctx().animate_value_with_time(egui::Id::unique("update-progress"), *p, 0.45);
                ring(ui, ring_at, shown, accent);
                logo(ui.painter(), ring_at, 50.0, 1.0);
                let pct = (shown * 100.0).round() as i64;
                let done = format!("{:.1}", size_mb(a) * f64::from(shown));
                let total = format!("{:.1}", size_mb(a));
                let title = crate::tr!("update-downloading-pct", percent = pct);
                let sub = crate::tr!("update-progress-mb", done = done.as_str(), total = total.as_str());
                lines(ui, card, &title, &sub, crate::tr!("update-keep-open"));
                shimmer_bar(ui, card, shown, accent);
                ui.ctx().request_repaint();
                let (_, hide_hit) = buttons(ui, card, "", crate::tr!("update-hide"), accent);
                if hide_hit {
                    hide(ui.ctx());
                }
            }
            Status::Installing(..) => {
                let t = since(ui.ctx(), "update-installed", 1.0);
                ring(ui, ring_at, 1.0, accent);
                // The logo gives way to a check mark that draws itself.
                let swap = ease(t, 0.1, 0.35);
                logo(ui.painter(), ring_at, 50.0 * (1.0 - swap), 1.0 - swap);
                ui.painter().circle_filled(ring_at, 38.0 * swap, accent);
                check(ui, ring_at, ease(t, 0.35, 0.45), theme::on_fill(accent));
                lines(ui, card, crate::tr!("update-ready"), crate::tr!("update-install-note"), "");
                let (go, later) = buttons(ui, card, crate::tr!("update-install"), crate::tr!("update-later"), accent);
                if go {
                    start(ui.ctx());
                }
                if later {
                    hide(ui.ctx());
                }
            }
        }
    });
}

/// The title, the line under it and a small note, centred under the ring.
fn lines(ui: &Ui, card: Rect, title: &str, sub: &str, note: &str) {
    let x = card.center().x;
    let w = card.width() - 48.0;
    ui.painter().text(pos2(x, card.top() + 174.0), Align2::CENTER_CENTER, title, theme::bold(20.0), theme::text());
    let g = ui.painter().layout(sub.to_owned(), theme::regular(14.5), theme::text_dim(), w);
    ui.painter().galley(pos2(x - g.size().x / 2.0, card.top() + 194.0), g, theme::text_dim());
    if !note.is_empty() {
        let g = ui.painter().layout(note.to_owned(), theme::regular(12.5), theme::text_faint(), w);
        ui.painter().galley(pos2(x - g.size().x / 2.0, card.top() + 222.0), g, theme::text_faint());
    }
}

/// The main button (when `go` isn't empty) and the quiet one under it.
fn buttons(ui: &mut Ui, card: Rect, go: &str, quiet: &str, accent: Color32) -> (bool, bool) {
    let main = Rect::from_min_size(pos2(card.left() + 20.0, card.bottom() - 112.0), vec2(card.width() - 40.0, 52.0));
    let mut hit = false;
    if !go.is_empty() {
        let r = widgets::named(ui.interact(main, ui.scope_id().with("update-go"), Sense::click()), go);
        let fill = if r.is_pointer_button_down_on() { theme::with_alpha(accent, 0.8) } else { accent };
        ui.painter().rect_filled(main, 26.0, fill);
        ui.painter().text(main.center(), Align2::CENTER_CENTER, go, theme::semibold(16.0), theme::on_fill(accent));
        hit = r.clicked();
    }
    let low = Rect::from_min_size(pos2(main.left(), main.bottom() + 6.0), vec2(main.width(), 44.0));
    let r = widgets::named(ui.interact(low, ui.scope_id().with("update-quiet"), Sense::click()), quiet);
    ui.painter().text(low.center(), Align2::CENTER_CENTER, quiet, theme::semibold(14.5), theme::text_dim());
    (hit, r.clicked())
}

/// A ring around the logo, filled clockwise from the top to `p`, with a bright head.
fn ring(ui: &Ui, c: egui::Pos2, p: f32, accent: Color32) {
    let r = 46.0;
    ui.painter().circle_stroke(c, r, egui::Stroke::new(6.0, theme::glass(0.12)));
    if p <= 0.0 {
        return;
    }
    let start = -std::f32::consts::FRAC_PI_2;
    let end = start + std::f32::consts::TAU * p.min(1.0);
    let n = (64.0 * p).ceil().max(2.0) as usize;
    let pts: Vec<_> = (0..=n).map(|i| {
        let a = start + (end - start) * i as f32 / n as f32;
        c + vec2(a.cos(), a.sin()) * r
    }).collect();
    let head = pts[pts.len() - 1];
    ui.painter().add(egui::Shape::line(pts, egui::Stroke::new(6.0, accent)));
    ui.painter().circle_filled(c + vec2(start.cos(), start.sin()) * r, 3.0, accent);
    ui.painter().circle_filled(head, 3.0, accent);
    if p < 1.0 {
        let glow = ((ui.input(|i| i.time) * 4.0).sin() as f32 * 0.5 + 0.5) * 0.35 + 0.25;
        ui.painter().circle_filled(head, 7.0, theme::with_alpha(accent, glow));
    }
}

/// A thin bar under the text, with a light sweeping across the filled part.
fn shimmer_bar(ui: &Ui, card: Rect, p: f32, accent: Color32) {
    let track = Rect::from_min_size(pos2(card.left() + 36.0, card.top() + 250.0), vec2(card.width() - 72.0, 5.0));
    ui.painter().rect_filled(track, 2.5, theme::glass(0.12));
    let fill = Rect::from_min_size(track.min, vec2(track.width() * p.clamp(0.0, 1.0), track.height()));
    ui.painter().rect_filled(fill, 2.5, accent);
    if fill.width() > 12.0 {
        let phase = (ui.input(|i| i.time) * 0.8).fract() as f32;
        let x = fill.left() + (fill.width() + 40.0) * phase - 20.0;
        let sweep = Rect::from_min_max(pos2((x - 20.0).max(fill.left()), fill.top()), pos2((x + 20.0).min(fill.right()), fill.bottom()));
        if sweep.width() > 0.0 {
            ui.painter().rect_filled(sweep, 2.5, Color32::from_white_alpha(70));
        }
    }
}

/// A check mark drawn from its left end, `p` of the way.
fn check(ui: &Ui, c: egui::Pos2, p: f32, color: Color32) {
    if p <= 0.0 {
        return;
    }
    let (a, b, d) = (c + vec2(-14.0, 1.0), c + vec2(-4.0, 11.0), c + vec2(15.0, -10.0));
    let first = a.distance(b);
    let len = first + b.distance(d);
    let at = len * p;
    let mut pts = vec![a];
    if at <= first {
        pts.push(a + (b - a) * (at / first));
    } else {
        pts.push(b);
        pts.push(b + (d - b) * ((at - first) / (len - first)));
    }
    ui.painter().add(egui::Shape::line(pts, egui::Stroke::new(5.0, color)));
}
