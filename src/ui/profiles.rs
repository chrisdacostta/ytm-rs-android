//! On the TV: "Who's listening?" A profile is a Google account the TV keeps (see
//! `tv::Saved`): signed in from a phone ("Use my account on the TV") or on the TV itself.
//! Picking one signs the TV in with it, so its likes, playlists and history come along.
//! A guest listens signed out.

use egui::{Align2, Color32, Key, Rect, Sense, Stroke, StrokeKind, Ui, pos2, vec2};

use super::brand::{ease, gradient, logo, since, tile_colour};
use super::tv::{self, Saved};
use super::{App, dpad, widgets};
use crate::theme::{self, icon};

/// A profile made on the TV, until its account's name comes.
const TV_PROFILE: &str = "tv-";

/// Back to the picker, from the app ("Switch profile").
pub(super) fn open(app: &mut App, ctx: &egui::Context) {
    app.tv.browsing = false;
    app.tv.picking = true;
    app.tv.removing = false;
    dpad::start(ctx, ctx.content_rect().center());
}

/// The profiles, in a steady order: by name.
fn sorted(app: &App) -> Vec<(String, Saved)> {
    let mut all: Vec<(String, Saved)> = tv::load_accounts(app.backend.data_dir()).into_iter().collect();
    all.sort_by(|a, b| a.1.name.to_lowercase().cmp(&b.1.name.to_lowercase()).then(a.0.cmp(&b.0)));
    all
}

/// Whether there's anyone to pick: else the TV goes straight in.
pub(super) fn any(app: &App) -> bool {
    !tv::load_accounts(app.backend.data_dir()).is_empty()
}

/// A sign-in made on the TV for a new profile: it becomes one, and is in use.
pub(super) fn signed_in(app: &mut App, ctx: &egui::Context, cookie: String) {
    let id = format!("{TV_PROFILE}{}", uuid::Uuid::new_v4());
    let name = crate::tr!("tv-profile-new").to_owned();
    tv::use_account(app, &id, &name, Some(cookie));
    app.tv.picking = false;
    tv::enter(app, ctx);
}

/// The signed-in account's name and picture came: its profile shows them.
pub(super) fn account_seen(app: &mut App) {
    let Some(owner) = app.tv.owner.clone() else { return };
    let dir = app.backend.data_dir().to_owned();
    let mut saved = tv::load_accounts(&dir);
    let Some(s) = saved.get_mut(&owner) else { return };
    let name = app.account_name.clone().filter(|n| !n.trim().is_empty());
    let changed = name.as_ref().is_some_and(|n| *n != s.name) || (app.account_avatar.is_some() && app.account_avatar != s.photo);
    if changed {
        if let Some(n) = name {
            s.name = n;
        }
        if app.account_avatar.is_some() {
            s.photo.clone_from(&app.account_avatar);
        }
        tv::save_accounts(&dir, &saved);
    }
}

/// Signed out: a guest. The account in use keeps its newest sign-in, for when it's picked again.
fn guest(app: &mut App) {
    tv::keep_current(app);
    app.tv.owner = None;
    if app.logged_in {
        app.settle_now();
        app.backend.request(crate::backend::Req::Logout);
    }
}

fn remove(app: &mut App, id: &str) {
    let dir = app.backend.data_dir().to_owned();
    let mut saved = tv::load_accounts(&dir);
    saved.remove(id);
    tv::save_accounts(&dir, &saved);
    if app.tv.owner.as_deref() == Some(id) {
        guest(app);
    }
    if saved.is_empty() {
        app.tv.removing = false;
    }
}

enum Pick {
    Profile(String, String),
    Guest,
    Add,
    Manage,
}

/// The picker, full screen, run by the remote: a row of profiles, a guest and a new one.
pub(super) fn picker(app: &mut App, ui: &mut Ui) {
    let ctx = ui.ctx().clone();
    let full = ctx.viewport_rect();
    let safe = ctx.content_rect();
    let accent = app.accent_color();
    let p = ui.painter().clone();
    p.rect_filled(full, 0.0, Color32::from_rgb(10, 9, 12));
    gradient(&p, full, Color32::from_rgb(24, 18, 30), Color32::from_rgb(8, 7, 10));
    // As on the opening screen: one unit is a point on a 960×540 screen.
    let k = (safe.height() / 540.0).min(safe.width() / 960.0).max(0.4);
    let t = since(&ctx, "tv-profiles", 1.0);
    let a = ease(t, 0.0, 0.5);
    let white = |alpha: f32| Color32::from_white_alpha((alpha * 255.0 * a) as u8);
    logo(&p, pos2(safe.left() + 58.0 * k + 16.0 * k, safe.top() + 44.0 * k), 28.0 * k, a);
    let title = if app.tv.removing { crate::tr!("tv-profiles-remove") } else { crate::tr!("tv-profiles-title") };
    p.text(pos2(safe.center().x, safe.top() + safe.height() * 0.24), Align2::CENTER_CENTER, title, theme::bold(36.0 * k), white(1.0));

    let profiles = sorted(app);
    let mut tiles: Vec<Pick> = profiles.iter().map(|(id, s)| Pick::Profile(id.clone(), s.name.clone())).collect();
    if !app.tv.removing {
        tiles.push(Pick::Guest);
        tiles.push(Pick::Add);
    }
    let size = 112.0 * k;
    let gap = 36.0 * k;
    let label_h = 40.0 * k;
    // As many to a row as fit; the rest below.
    let per_row = (((safe.width() - 116.0 * k + gap) / (size + gap)).floor() as usize).clamp(1, 6);
    let rows = tiles.len().div_ceil(per_row);
    let block_h = rows as f32 * (size + label_h) + (rows.saturating_sub(1)) as f32 * gap * 0.5;
    let top = safe.center().y - block_h / 2.0 + 10.0 * k;
    let mut picked = None;
    for (i, tile) in tiles.iter().enumerate() {
        let (row, col) = (i / per_row, i % per_row);
        let in_row = (tiles.len() - row * per_row).min(per_row);
        let row_w = in_row as f32 * size + (in_row - 1) as f32 * gap;
        let x = safe.center().x - row_w / 2.0 + col as f32 * (size + gap);
        let y = top + row as f32 * (size + label_h + gap * 0.5);
        let rect = Rect::from_min_size(pos2(x, y + 16.0 * k * (1.0 - a)), vec2(size, size));
        let (key, label) = match tile {
            Pick::Profile(id, name) => (id.as_str(), name.clone()),
            Pick::Guest => ("guest", crate::tr!("tv-profile-guest").to_owned()),
            Pick::Add => ("add", crate::tr!("tv-profile-add").to_owned()),
            Pick::Manage => unreachable!(),
        };
        let r = widgets::named(ui.interact(rect, ui.scope_id().with(("tv-profile", key)), Sense::click()), &label);
        let lit = r.has_focus() || r.hovered();
        let grow = if lit { 1.08 } else { 1.0 };
        let face = Rect::from_center_size(rect.center(), rect.size() * grow);
        let radius = 18.0 * k;
        match tile {
            Pick::Profile(id, name) => {
                let photo = profiles.iter().find(|(i, _)| i == id).and_then(|(_, s)| s.photo.clone());
                let photo_less = photo.is_none();
                if let Some(url) = photo {
                    p.rect_filled(face, radius, tile_colour(i));
                    widgets::paint_remote(ui, &url, face, radius, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), Color32::WHITE.gamma_multiply(a));
                } else {
                    p.rect_filled(face, radius, tile_colour(i).gamma_multiply(a));
                }
                if photo_less && !app.tv.removing {
                    let initial: String = name.chars().next().map(|c| c.to_uppercase().collect()).unwrap_or_default();
                    p.text(face.center(), Align2::CENTER_CENTER, initial, theme::bold(52.0 * k), white(0.95));
                }
                if app.tv.removing {
                    p.rect_filled(face, radius, Color32::from_black_alpha(140));
                    widgets::icon_at(ui, face.center(), icon::TRASH_2, 40.0 * k, white(1.0));
                } else if app.tv.owner.as_deref() == Some(id.as_str()) && app.logged_in {
                    // The one in use: a dot in the corner.
                    p.circle_filled(face.right_top() + vec2(-14.0 * k, 14.0 * k), 6.0 * k, accent);
                }
            }
            Pick::Guest => {
                p.rect_filled(face, radius, white(0.10));
                widgets::icon_at(ui, face.center(), icon::USER, 46.0 * k, white(0.85));
            }
            Pick::Add => {
                p.rect_stroke(face, radius, Stroke::new(2.0 * k, white(0.35)), StrokeKind::Inside);
                let c = face.center();
                let arm = 22.0 * k;
                let stroke = Stroke::new(4.0 * k, white(0.85));
                p.line_segment([c - vec2(arm, 0.0), c + vec2(arm, 0.0)], stroke);
                p.line_segment([c - vec2(0.0, arm), c + vec2(0.0, arm)], stroke);
            }
            Pick::Manage => {}
        }
        if lit {
            p.rect_stroke(face.expand(4.0 * k), radius + 4.0 * k, Stroke::new(3.0 * k, Color32::WHITE), StrokeKind::Outside);
        }
        p.text(pos2(rect.center().x, rect.bottom() + 24.0 * k), Align2::CENTER_CENTER, &label,
            if lit { theme::semibold(17.0 * k) } else { theme::regular(17.0 * k) }, white(if lit { 1.0 } else { 0.7 }));
        if r.clicked() {
            picked = Some(match tile {
                Pick::Profile(id, name) => Pick::Profile(id.clone(), name.clone()),
                Pick::Guest => Pick::Guest,
                Pick::Add => Pick::Add,
                Pick::Manage => Pick::Manage,
            });
        }
    }
    // Under the row: manage (remove) profiles, or done removing.
    if !profiles.is_empty() {
        let text = if app.tv.removing { crate::tr!("tv-profiles-done") } else { crate::tr!("tv-profiles-manage") };
        let g = p.layout_no_wrap(text.to_owned(), theme::semibold(15.0 * k), Color32::WHITE);
        let y = top + block_h + 46.0 * k;
        let pill = Rect::from_center_size(pos2(safe.center().x, y), vec2(g.size().x + 48.0 * k, 38.0 * k));
        let r = widgets::named(ui.interact(pill, ui.scope_id().with("tv-profiles-manage"), Sense::click()), text);
        let lit = r.has_focus() || r.hovered();
        p.rect_filled(pill, pill.height() / 2.0, if lit { Color32::WHITE } else { white(0.12) });
        p.galley(pill.center() - g.size() / 2.0, g, if lit { Color32::BLACK } else { white(0.85) });
        if r.clicked() {
            picked = Some(Pick::Manage);
        }
    }
    // How to bring a phone's account, under everything.
    p.text(pos2(safe.center().x, safe.bottom() - 48.0 * k), Align2::CENTER_CENTER, crate::tr!("tv-profile-hint"),
        theme::regular(14.0 * k), white(0.55));
    if app.tv.signing_in() {
        p.text(pos2(safe.center().x, safe.bottom() - 76.0 * k), Align2::CENTER_CENTER, crate::tr!("tv-profile-signing-in"),
            theme::semibold(15.0 * k), white(0.9));
    }
    if t < 1.0 {
        ctx.request_repaint();
    }
    // Back: done removing; else, from the app, back into it as it was.
    if ctx.input(|i| i.key_pressed(Key::Escape)) && app.tv.removing {
        app.tv.removing = false;
    }
    match picked {
        Some(Pick::Profile(id, name)) if app.tv.removing => {
            remove(app, &id);
            app.toast(crate::tr!("tv-profile-removed", name = name.as_str()));
        }
        Some(Pick::Profile(id, name)) => {
            if app.tv.owner.as_deref() != Some(id.as_str()) || !app.logged_in {
                tv::use_account(app, &id, &name, None);
            }
            app.tv.picking = false;
            tv::enter(app, &ctx);
        }
        Some(Pick::Guest) => {
            guest(app);
            app.tv.picking = false;
            tv::enter(app, &ctx);
        }
        Some(Pick::Add) => tv::sign_in_here(app, &ctx),
        Some(Pick::Manage) => {
            app.tv.removing = !app.tv.removing;
            dpad::start(&ctx, ctx.content_rect().center());
        }
        None => {}
    }
}
