//! The flowplay tour: "we have a new look", then the new social side, a step at a time,
//! each with a phone screen of the app and a tap shown on it. Shown once after the app
//! became flowplay, on phone, TV and PC, and again from Settings › About.

use egui::{Align2, Color32, Key, Pos2, Rect, Sense, Ui, Vec2, pos2, vec2};

use super::{App, brand, widgets};
use crate::theme;

/// The brand's own colours: the tour looks the same in every theme.
const NAVY: Color32 = Color32::from_rgb(0x08, 0x11, 0x1F);
const LIME: Color32 = Color32::from_rgb(0xC6, 0xFF, 0x3D);
const CYAN: Color32 = Color32::from_rgb(0x16, 0xC6, 0xD0);
const DIM: Color32 = Color32::from_rgb(0x9A, 0xA8, 0xBC);

/// The screens are 400 × 860 points.
const SHOT: Vec2 = vec2(400.0, 860.0);

struct Step {
    /// The phone screen, and where on it the tap goes, in its points; none for the opening.
    shot: Option<(&'static str, &'static [u8], Option<Pos2>)>,
    title: fn() -> &'static str,
    body: fn() -> &'static str,
}

fn steps() -> [Step; 7] {
    [
        Step { shot: None, title: || crate::tr!("intro-hero-title"), body: || crate::tr!("intro-hero-body") },
        Step {
            shot: Some(("intro-look", include_bytes!("../../assets/intro/look.jpg"), None)),
            title: || crate::tr!("intro-look-title"),
            body: || crate::tr!("intro-look-body"),
        },
        Step {
            shot: Some(("intro-feed", include_bytes!("../../assets/intro/feed.jpg"), Some(pos2(116.0, 640.0)))),
            title: || crate::tr!("intro-feed-title"),
            body: || crate::tr!("intro-feed-body"),
        },
        Step {
            shot: Some(("intro-moments", include_bytes!("../../assets/intro/moments.jpg"), Some(pos2(85.0, 305.0)))),
            title: || crate::tr!("intro-moments-title"),
            body: || crate::tr!("intro-moments-body"),
        },
        Step {
            shot: Some(("intro-react", include_bytes!("../../assets/intro/react.jpg"), Some(pos2(200.0, 780.0)))),
            title: || crate::tr!("intro-react-title"),
            body: || crate::tr!("intro-react-body"),
        },
        Step {
            shot: Some(("intro-chat", include_bytes!("../../assets/intro/chat.jpg"), Some(pos2(313.0, 495.0)))),
            title: || crate::tr!("intro-chat-title"),
            body: || crate::tr!("intro-chat-body"),
        },
        Step {
            shot: Some(("intro-ranking", include_bytes!("../../assets/intro/ranking.jpg"), Some(pos2(119.0, 171.0)))),
            title: || crate::tr!("intro-ranking-title"),
            body: || crate::tr!("intro-ranking-body"),
        },
    ]
}

/// Where the tour is: its step, when that step came, and from which side.
#[derive(Clone, Copy, Default)]
pub(super) struct Tour {
    step: usize,
    since: Option<f64>,
    from: f32,
    /// When it opened: a press that was already on its way (OK on a TV's wall) doesn't count.
    opened: Option<f64>,
}

/// Opens it once, for whoever used the app before it became flowplay. A phone's fresh
/// install has just been welcomed: it has nothing new to see.
fn due(app: &mut App) -> bool {
    if app.intro_seen || app.intro.is_some() {
        return false;
    }
    #[cfg(target_os = "android")]
    {
        if !app.welcomed {
            return false;
        }
        if app.welcomed_now {
            app.intro_seen = true;
            return false;
        }
    }
    true
}

pub(super) fn open(app: &mut App) {
    app.intro = Some(Tour::default());
}

pub(super) fn show(app: &mut App, ctx: &egui::Context) {
    if due(app) {
        open(app);
    }
    let Some(mut tour) = app.intro else { return };
    let now = ctx.input(|i| i.time);
    let since = *tour.since.get_or_insert(now);
    let settled = now - *tour.opened.get_or_insert(now) > 0.6;
    let age = (now - since) as f32;
    ctx.request_repaint();
    let steps = steps();
    let last = steps.len() - 1;
    let step = &steps[tour.step.min(last)];
    let mut go: Option<isize> = None;
    let mut close = false;

    // Keys, where the arrows aren't the remote's highlight (a TV moves it between the buttons).
    if !super::dpad::on(ctx) {
        ctx.input_mut(|i| {
            if i.consume_key(egui::Modifiers::NONE, Key::ArrowRight) || i.consume_key(egui::Modifiers::NONE, Key::Enter) || i.consume_key(egui::Modifiers::NONE, Key::Space) {
                go = Some(1);
            } else if i.consume_key(egui::Modifiers::NONE, Key::ArrowLeft) {
                go = Some(-1);
            } else if i.consume_key(egui::Modifiers::NONE, Key::Escape) {
                close = true;
            }
        });
    }

    let screen = ctx.viewport_rect();
    let safe = ctx.content_rect();
    let layer = egui::Id::unique("flowplay-intro");
    let appear = theme::anim_bool(ctx, layer.with("in"), true, 0.3);
    egui::Area::new(layer).order(egui::Order::Foreground).fixed_pos(screen.min).show(ctx, |ui| {
        ui.multiply_opacity(appear);
        // The whole screen takes taps, and a sideways swipe turns the page.
        let back = ui.allocate_rect(screen, Sense::click_and_drag());
        if back.drag_stopped() {
            let dx = back.total_drag_delta().map_or(0.0, |d| d.x);
            if dx.abs() > 50.0 {
                go = Some(if dx < 0.0 { 1 } else { -1 });
            }
        }
        backdrop(ui, screen, now as f32);

        // Wide (a TV, a computer): words on the left, the phone on the right. Tall: the phone above.
        let wide = safe.width() > safe.height() * 1.05;
        let bar_h = 64.0;
        let body = Rect::from_min_max(safe.min + vec2(0.0, 56.0), safe.max - vec2(0.0, bar_h + 24.0));
        let pad = (safe.width() * 0.07).clamp(24.0, 96.0);
        let rise = |delay: f32| {
            let e = brand::ease(age as f64, delay as f64, 0.5);
            (e, 18.0 * (1.0 - e))
        };
        let text_w;
        let text_top;
        match step.shot {
            None => {
                // The opening: the symbol, glowing, then the name.
                let size = (body.height() * if wide { 0.3 } else { 0.22 }).min(body.width() * 0.4);
                let c = pos2(body.center().x, body.top() + body.height() * if wide { 0.3 } else { 0.28 });
                let (e, dy) = rise(0.0);
                let pulse = 1.0 + 0.04 * (now as f32 * 1.6).sin();
                glow(ui, c, size * 1.4 * pulse, theme::with_alpha(LIME, 0.22 * e));
                brand::logo(ui.painter(), c + vec2(0.0, dy), size * (0.85 + 0.15 * e), e);
                let (e, dy) = rise(0.2);
                let word_h = size * 0.3;
                let tex = brand::brand_texture(ui.ctx(), "flowplay-wordmark", include_bytes!("../../assets/brand/wordmark.png"));
                let ww = word_h * tex.size()[0] as f32 / tex.size()[1] as f32;
                brand::wordmark(ui.painter(), pos2(c.x - ww / 2.0, c.y + size * 0.72 + dy), word_h, Color32::WHITE.gamma_multiply(e));
                text_w = (body.width() - 2.0 * pad).min(560.0);
                text_top = c.y + size * 0.72 + word_h + 36.0;
            }
            Some((name, jpg, tap)) => {
                let tex = brand::brand_texture(ui.ctx(), name, jpg);
                let phone_h = if wide { body.height() * 0.96 } else { body.height() * 0.6 };
                let phone_w = phone_h * SHOT.x / SHOT.y;
                let centre = if wide {
                    pos2(body.right() - pad - phone_w / 2.0 - body.width() * 0.04, body.center().y)
                } else {
                    pos2(body.center().x, body.top() + phone_h / 2.0)
                };
                let (e, _) = rise(0.0);
                let slide = tour.from * 60.0 * (1.0 - e);
                let phone = Rect::from_center_size(centre + vec2(slide, 0.0), vec2(phone_w, phone_h));
                glow(ui, phone.center(), phone_h * 0.62, theme::with_alpha(CYAN, 0.16 * e));
                phone_frame(ui, phone, &tex, e);
                if let Some(at) = tap {
                    let screen_r = phone.shrink(phone_w * 0.025);
                    let p = screen_r.min + vec2(at.x / SHOT.x * screen_r.width(), at.y / SHOT.y * screen_r.height());
                    finger(ui, p, age - 0.9, e);
                }
                if wide {
                    text_w = (phone.left() - safe.left() - 2.0 * pad).clamp(220.0, 520.0);
                    text_top = body.center().y - 90.0;
                } else {
                    text_w = body.width() - 2.0 * pad;
                    text_top = phone.bottom() + 28.0;
                }
            }
        }

        // The words: centred for the opening and on a phone, from the left beside the phone.
        let centred = step.shot.is_none() || !wide;
        let left = if centred { body.center().x } else { safe.left() + pad };
        let align = if centred { egui::Align::Center } else { egui::Align::LEFT };
        let big = if wide { 38.0 } else { 27.0 };
        let (e, dy) = rise(0.12);
        let title = galley(ui, (step.title)(), theme::bold(big), Color32::WHITE.gamma_multiply(e), text_w, align);
        let title_h = title.size().y;
        ui.painter().galley(pos2(left, text_top + dy), title, Color32::WHITE);
        let (e, dy) = rise(0.22);
        let words = galley(ui, (step.body)(), theme::regular(if wide { 19.0 } else { 16.0 }), DIM.gamma_multiply(e), text_w, align);
        ui.painter().galley(pos2(left, text_top + title_h + 12.0 + dy), words, Color32::WHITE);

        // Along the bottom: back, where we are, next (or the way in, at the end).
        let bar = Rect::from_min_max(pos2(safe.left() + pad.min(40.0), safe.bottom() - bar_h - 16.0), pos2(safe.right() - pad.min(40.0), safe.bottom() - 16.0));
        let n = steps.len();
        // The current one is a longer lime bar; they slide apart to make room for it.
        let on: Vec<f32> = (0..n).map(|i| theme::anim_bool(ui.ctx(), layer.with(("dot", i)), i == tour.step, 0.25)).collect();
        let widths: Vec<f32> = on.iter().map(|o| 8.0 + 16.0 * o).collect();
        let mut x = bar.center().x - (widths.iter().sum::<f32>() + 8.0 * (n - 1) as f32) / 2.0;
        // On a phone the buttons fill the row: the dots go above them.
        let dots_y = if wide { bar.center().y } else { bar.top() - 14.0 };
        for (w, o) in widths.iter().zip(&on) {
            let r = Rect::from_min_size(pos2(x, dots_y - 4.0), vec2(*w, 8.0));
            ui.painter().rect_filled(r, 4.0, theme::lerp_color(Color32::from_white_alpha(60), LIME, *o));
            x += w + 8.0;
        }
        let button_h = 50.0;
        let next_label = if tour.step == last { crate::tr!("intro-start") } else { crate::tr!("intro-next") };
        let next_w = text_width(ui, next_label, 16.0) + 64.0;
        let next = Rect::from_min_size(pos2(bar.right() - next_w, bar.center().y - button_h / 2.0), vec2(next_w, button_h));
        // The remote starts on the way forward, not on Skip.
        if age < 0.05 && super::dpad::on(ui.ctx()) {
            ui.memory_mut(|m| m.request_focus(layer.with("next")));
        }
        if pill(ui, next, layer.with("next"), next_label, true) {
            go = Some(1);
        }
        if tour.step > 0 {
            let label = crate::tr!("intro-back");
            let w = text_width(ui, label, 16.0) + 56.0;
            let r = Rect::from_min_size(pos2(bar.left(), bar.center().y - button_h / 2.0), vec2(w, button_h));
            if pill(ui, r, layer.with("back"), label, false) {
                go = Some(-1);
            }
        }
        if tour.step < last {
            let label = crate::tr!("intro-skip");
            let w = text_width(ui, label, 15.0) + 36.0;
            let r = Rect::from_min_size(pos2(safe.right() - pad.min(40.0) - w, safe.top() + 12.0), vec2(w, 40.0));
            if text_button(ui, r, layer.with("skip"), label) {
                close = true;
            }
        }
    });
    ctx.move_to_top(egui::LayerId::new(egui::Order::Foreground, layer));

    if !settled {
        (go, close) = (None, false);
    }
    match go {
        Some(1) if tour.step == last => close = true,
        Some(d) => {
            let to = (tour.step as isize + d).clamp(0, last as isize) as usize;
            if to != tour.step {
                tour = Tour { step: to, since: None, from: d.signum() as f32, opened: tour.opened };
            }
        }
        None => {}
    }
    if close {
        app.intro = None;
        app.intro_seen = true;
        // A phone's "what's new" list is about the same update: this was it.
        #[cfg(target_os = "android")]
        if let Some(v) = crate::android::version_code() {
            app.seen_version = Some(v);
        }
    } else {
        app.intro = Some(tour);
    }
}

/// Wrapped to `width`; a centred one is laid out around its middle, so it's drawn at the middle of the column.
fn galley(ui: &Ui, text: &str, font: egui::FontId, color: Color32, width: f32, align: egui::Align) -> std::sync::Arc<egui::Galley> {
    let mut job = egui::text::LayoutJob::simple(text.to_owned(), font, color, width);
    job.halign = align;
    ui.painter().layout_job(job)
}

fn text_width(ui: &Ui, text: &str, px: f32) -> f32 {
    ui.painter().layout_no_wrap(text.to_owned(), theme::semibold(px), Color32::WHITE).size().x
}

/// Navy, with soft light and slow waves across the bottom: the brand's sheet.
fn backdrop(ui: &Ui, screen: Rect, t: f32) {
    let p = ui.painter();
    p.rect_filled(screen, 0.0, NAVY);
    glow(ui, screen.right_top() + vec2(-screen.width() * 0.1, screen.height() * 0.05), screen.width().max(screen.height()) * 0.55, theme::with_alpha(CYAN, 0.14));
    glow(ui, screen.left_bottom() + vec2(screen.width() * 0.15, -screen.height() * 0.1), screen.width().max(screen.height()) * 0.5, theme::with_alpha(LIME, 0.07));
    for (k, (color, alpha)) in [(LIME, 0.16), (CYAN, 0.12), (Color32::WHITE, 0.05)].into_iter().enumerate() {
        let k = k as f32;
        let base = screen.bottom() - screen.height() * (0.16 + 0.05 * k);
        let pts: Vec<Pos2> = (0..=64)
            .map(|i| {
                let x = screen.left() + screen.width() * i as f32 / 64.0;
                let a = x / screen.width() * std::f32::consts::TAU * (1.2 + 0.3 * k) + t * (0.35 + 0.1 * k) + k;
                pos2(x, base + a.sin() * screen.height() * 0.025)
            })
            .collect();
        p.add(egui::Shape::line(pts, egui::Stroke::new(1.5, theme::with_alpha(color, alpha))));
    }
}

/// A soft round light: `color` in the middle, fading out to nothing at `radius`.
fn glow(ui: &Ui, c: Pos2, radius: f32, color: Color32) {
    let mut mesh = egui::Mesh::default();
    mesh.colored_vertex(c, color);
    let n = 48;
    for ring in 1..=3 {
        let f = ring as f32 / 3.0;
        // Falls off smoothly: most of the light near the middle.
        let a = (1.0 - f).powi(2);
        for i in 0..n {
            let ang = i as f32 / n as f32 * std::f32::consts::TAU;
            mesh.colored_vertex(c + vec2(ang.cos(), ang.sin()) * radius * f, color.gamma_multiply(a));
        }
    }
    for i in 0..n as u32 {
        let j = (i + 1) % n as u32;
        mesh.add_triangle(0, 1 + i, 1 + j);
        for ring in 0..2u32 {
            let (a, b) = (1 + ring * n as u32, 1 + (ring + 1) * n as u32);
            mesh.add_triangle(a + i, a + j, b + i);
            mesh.add_triangle(a + j, b + j, b + i);
        }
    }
    ui.painter().add(egui::Shape::mesh(mesh));
}

/// The phone: a dark body with rounded corners, the screen inside it.
fn phone_frame(ui: &Ui, phone: Rect, tex: &egui::TextureHandle, alpha: f32) {
    let r = phone.width() * 0.11;
    widgets::soft_shadow(ui, phone.translate(vec2(0.0, 14.0)), r, 40.0, 0.5 * alpha);
    ui.painter().rect_filled(phone, r, Color32::from_rgb(0x02, 0x06, 0x0D).gamma_multiply(alpha));
    ui.painter().rect_stroke(phone, r, egui::Stroke::new(1.5, Color32::from_white_alpha(40).gamma_multiply(alpha)), egui::StrokeKind::Inside);
    let inner = phone.shrink(phone.width() * 0.025);
    egui::Image::from_texture(egui::load::SizedTexture::from_handle(tex))
        .corner_radius(r * 0.8)
        .tint(Color32::WHITE.gamma_multiply(alpha))
        .paint_at(ui, inner);
}

/// A finger tapping at `at`, over and over: it comes down, presses, and a ring spreads.
fn finger(ui: &Ui, at: Pos2, t: f32, alpha: f32) {
    if t < 0.0 {
        return;
    }
    let t = t % 2.4;
    let p = ui.painter();
    let down = (t / 0.3).clamp(0.0, 1.0);
    let lift = 1.0 - ((t - 1.3) / 0.4).clamp(0.0, 1.0);
    let a = down * lift * alpha;
    let press = if t > 0.3 && t < 0.55 { 1.0 - (t - 0.3) / 0.25 * 0.15 } else { 1.0 };
    p.circle_filled(at, 17.0 * (1.25 - 0.25 * down) * press, Color32::from_white_alpha((80.0 * a) as u8));
    p.circle_stroke(at, 17.0 * (1.25 - 0.25 * down) * press, egui::Stroke::new(2.0, Color32::from_white_alpha((200.0 * a) as u8)));
    p.circle_filled(at, 6.0, Color32::from_white_alpha((230.0 * a) as u8));
    if t > 0.35 {
        let s = ((t - 0.35) / 0.8).clamp(0.0, 1.0);
        p.circle_stroke(at, 17.0 + 26.0 * s, egui::Stroke::new(2.5, theme::with_alpha(LIME, (1.0 - s) * 0.8 * alpha)));
    }
}

/// A big rounded button: the main one in the brand's gradient, the other a quiet glass one.
fn pill(ui: &mut Ui, rect: Rect, id: egui::Id, label: &str, main: bool) -> bool {
    let r = widgets::named(ui.interact(rect, id, Sense::click()), label).on_hover_cursor(egui::CursorIcon::PointingHand);
    let lit = widgets::tv_focus(ui, r.id).max(theme::anim_bool(ui.ctx(), id.with("h"), r.hovered(), 0.15));
    let rect = rect.expand(3.0 * lit);
    let ink = if main {
        widgets::accent_fill(ui.painter(), rect, rect.height() / 2.0, LIME, 0.1 * lit)
    } else {
        ui.painter().rect_filled(rect, rect.height() / 2.0, Color32::from_white_alpha((22.0 + 30.0 * lit) as u8));
        Color32::WHITE
    };
    if lit > 0.0 && super::dpad::on(ui.ctx()) {
        ui.painter().rect_stroke(rect.expand(4.0), rect.height() / 2.0 + 4.0, egui::Stroke::new(2.5, Color32::WHITE.gamma_multiply(lit)), egui::StrokeKind::Outside);
    }
    ui.painter().text(rect.center(), Align2::CENTER_CENTER, label, theme::semibold(16.0), ink);
    r.clicked()
}

fn text_button(ui: &mut Ui, rect: Rect, id: egui::Id, label: &str) -> bool {
    let r = widgets::named(ui.interact(rect, id, Sense::click()), label).on_hover_cursor(egui::CursorIcon::PointingHand);
    let lit = widgets::tv_focus(ui, r.id).max(theme::anim_bool(ui.ctx(), id.with("h"), r.hovered(), 0.15));
    if lit > 0.0 {
        ui.painter().rect_filled(rect, rect.height() / 2.0, Color32::from_white_alpha((30.0 * lit) as u8));
    }
    ui.painter().text(rect.center(), Align2::CENTER_CENTER, label, theme::semibold(15.0), DIM);
    r.clicked()
}
