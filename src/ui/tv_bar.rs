//! The player bar on a TV: taller, read from the sofa, run by the remote.
//!
//! The time and the progress line go across the top, as in a streaming app's player.
//! Below them the song's name, its artists and its album each have a line of their own,
//! so none crowds the others out, and the controls are together on the right: the
//! transport, Play the biggest, then Like, React here, Lyrics, Queue and Now playing. With nothing
//! playing the bar isn't there at all (see `App::bar_height`).

use egui::{Color32, Rect, Sense, Ui, Vec2, pos2, vec2};

use super::widgets::{self, icon_button, named, paint_cover};
use super::{Action, App, NpTab, Repeat, fmt_time};
use crate::theme::{self, icon};

/// How tall the bar is on a TV.
pub(super) const HEIGHT: f32 = 140.0;

pub(super) fn bar(app: &mut App, ui: &mut Ui) {
    let full = ui.max_rect();
    let Some(t) = app.current().cloned() else { return };
    let status = app.audio.status.clone();
    let total = status.duration().map(|d| d.as_secs_f32()).or(t.duration.map(|d| d as f32)).unwrap_or(0.0);
    let pos = status.position_smooth().as_secs_f32().min(total.max(0.0));
    let playing = app.playing();
    let accent = app.accent_color();
    let pad = 32.0;

    // Top: the time gone, the progress line, the song's length, as a streaming app's player.
    let py = full.top() + 22.0;
    let time_font = theme::semibold(14.0);
    let gone = ui.painter().layout_no_wrap(fmt_time(pos as u32), time_font.clone(), theme::text_dim());
    let length = ui.painter().layout_no_wrap(if total > 0.0 { fmt_time(total as u32) } else { String::new() }, time_font, theme::text_dim());
    let line_left = full.left() + pad + gone.size().x.max(40.0) + 16.0;
    let line_right = full.right() - pad - length.size().x.max(40.0) - 16.0;
    ui.painter().galley(pos2(full.left() + pad, py - gone.size().y / 2.0), gone, theme::text_dim());
    ui.painter().galley(pos2(full.right() - pad - length.size().x, py - length.size().y / 2.0), length, theme::text_dim());
    let line = Rect::from_min_max(pos2(line_left, py - 2.0), pos2(line_right, py + 2.0));
    ui.painter().rect_filled(line, 2.0, theme::glass(0.16));
    if total > 0.0 {
        let done = Rect::from_min_size(line.min, vec2(line.width() * (pos / total).clamp(0.0, 1.0), line.height()));
        ui.painter().rect_filled(done, 2.0, accent);
        super::moments::paint_marks(app, ui, line, total);
        ui.painter().circle_filled(pos2(done.right(), py), 6.0, accent);
    }

    // Below it: the song on the left, the controls together on the right.
    let cy = full.top() + 40.0 + (full.height() - 40.0) / 2.0;
    let step = 54.0;
    // Right to left: Now playing, Queue, Lyrics, React here (with a Friends profile), Like,
    // then the transport.
    let right_x = full.right() - pad - 20.0;
    let react = app.social.state().me.is_some();
    let like_x = right_x - if react { 4.0 } else { 3.0 } * step;
    let gap = 58.0;
    let play_x = like_x - 36.0 - 2.0 * gap - 30.0;
    let center = pos2(play_x, cy);
    let transport_left = play_x - 2.0 * gap - 24.0;

    // The cover, then the song's name, its artists and its album, a line each.
    let side = 72.0;
    let art = Rect::from_min_size(pos2(full.left() + pad, cy - side / 2.0), Vec2::splat(side));
    widgets::soft_shadow(ui, art.translate(vec2(0.0, 4.0)), 8.0, 14.0, 0.35);
    paint_cover(ui, art, &t.thumbs, 8.0, 1.0);
    let x = art.right() + 18.0;
    let w = (transport_left - 32.0 - x).max(80.0);
    let album = t.album.as_ref().map(|a| a.name.trim()).filter(|a| !a.is_empty());
    let (title_px, artist_px, album_px) = (20.0, 15.5, 14.0);
    let block_h = title_px + 4.0 + artist_px + album.map_or(0.0, |_| 4.0 + album_px);
    let y = cy - block_h / 2.0 - 3.0;
    let (title_rect, _) = widgets::title_at_elided(ui, pos2(x, y), &t.title, t.explicit, theme::semibold(title_px), theme::text(), w);
    let (artist_rect, _) = widgets::text_at_elided(ui, pos2(x, title_rect.bottom() + 3.0), &t.artist_line(), theme::regular(artist_px), theme::text_dim(), w);
    if let Some(album) = album {
        widgets::text_at_elided(ui, pos2(x, artist_rect.bottom() + 3.0), album, theme::regular(album_px), theme::with_alpha(theme::text_dim(), 0.7), w);
    }
    // The cover and the song together open Now playing.
    let song = Rect::from_min_max(art.min, pos2(x + w, art.bottom()));
    let sresp = named(ui.interact(song, ui.scope_id().with("tv-song"), Sense::click()), crate::tr!("ui-open-now-playing"));
    if sresp.clicked() {
        app.actions.push(Action::OpenNowPlaying(!app.np_open));
    }

    let button = |ui: &mut Ui, at: f32, glyph: char, size: f32, name: &str, active: bool| -> bool {
        let r = Rect::from_center_size(pos2(at, cy), Vec2::splat(size + 16.0));
        let mut child = ui.new_child(egui::UiBuilder::new().max_rect(r));
        let clicked = icon_button(&mut child, glyph, size, name, active).clicked();
        if active {
            ui.painter().circle_filled(pos2(r.center().x, r.bottom() + 4.0), 2.5, accent);
        }
        clicked
    };
    if button(ui, center.x - 2.0 * gap, icon::SHUFFLE, 22.0, crate::tr!("ui-shuffle"), app.queue.shuffled()) {
        app.toggle_shuffle();
    }
    if button(ui, center.x - gap, icon::SKIP_BACK, 26.0, crate::tr!("ui-previous"), false) {
        app.prev();
    }
    if button(ui, center.x + gap, icon::SKIP_FORWARD, 26.0, crate::tr!("ui-next"), false) {
        app.next();
    }
    let (rep_icon, rep_on) = match app.queue.repeat {
        Repeat::Off => (icon::REPEAT, false),
        Repeat::All => (icon::REPEAT, true),
        Repeat::One => (icon::REPEAT_1, true),
    };
    if button(ui, center.x + 2.0 * gap, rep_icon, 22.0, crate::tr!("ui-repeat"), rep_on) {
        app.queue.repeat = app.queue.repeat.next();
    }
    // Play: a disc, growing a little while the remote is on it.
    let pr = Rect::from_center_size(center, Vec2::splat(60.0));
    let presp = named(ui.interact(pr, ui.scope_id().with("tv-play"), Sense::click()), if playing { crate::tr!("ui-pause") } else { crate::tr!("ui-play") });
    let lit = widgets::tv_focus(ui, presp.id).max(theme::anim_bool(ui.ctx(), presp.id.with("h"), presp.hovered(), 0.15));
    let r = 30.0 * (1.0 + 0.12 * lit);
    if lit > 0.0 {
        ui.painter().circle_filled(center, r + 10.0, theme::with_alpha(theme::text(), 0.10 * lit));
    }
    // A white disc, or the theme's accent (and its gradient) when its controls take it.
    let glyph = if app.look().app.accent_controls || app.accent_controls {
        widgets::accent_fill(ui.painter(), Rect::from_center_size(center, Vec2::splat(2.0 * r)), r, accent, 0.0)
    } else {
        ui.painter().circle_filled(center, r, if theme::light() { theme::text() } else { Color32::WHITE });
        theme::on_text()
    };
    if app.buffering {
        let a = ui.input(|i| i.time) as f32 * 6.0;
        let pts = (0..20).map(|i| center + vec2((a + i as f32 * 0.22).cos(), (a + i as f32 * 0.22).sin()) * 11.0).collect();
        ui.painter().add(egui::Shape::Path(egui::epaint::PathShape::line(pts, egui::epaint::PathStroke::new(3.0, glyph))));
        ui.ctx().request_repaint_after(std::time::Duration::from_millis(33));
    } else if playing {
        widgets::pause_bars(ui, center, 11.0, glyph);
    } else {
        widgets::play_triangle(ui, center, 11.5, glyph);
    }
    if presp.clicked() {
        app.toggle();
    }

    let mut rx = right_x;
    if button(ui, rx, if app.np_open { icon::CHEVRON_DOWN } else { icon::CHEVRON_UP }, 22.0, crate::tr!("ui-now-playing"), app.np_open) {
        app.actions.push(Action::OpenNowPlaying(!app.np_open));
    }
    rx -= step;
    if button(ui, rx, icon::LIST_MUSIC, 22.0, crate::tr!("ui-queue"), app.queue_shown()) {
        app.toggle_queue();
    }
    rx -= step;
    let lyrics_on = app.np_open && app.np_tab == NpTab::Lyrics && !app.no_lyrics();
    if button(ui, rx, icon::MIC_VOCAL, 22.0, crate::tr!("settings-lyrics"), lyrics_on) {
        app.toggle_lyrics();
    }
    if react {
        rx -= step;
        if button(ui, rx, icon::SPARKLES, 22.0, crate::tr!("mark-react-here"), false) {
            super::moments::open_sheet(app, pos);
        }
    }
    let liked = app.heard_liked();
    let lr = Rect::from_center_size(pos2(like_x, cy), Vec2::splat(38.0));
    let lresp = named(ui.interact(lr, ui.scope_id().with(("tv-like", &t.id)), Sense::click()), if liked { crate::tr!("ui-unlike") } else { crate::tr!("ui-like") });
    let lh = theme::anim_bool(ui.ctx(), lresp.id.with("h"), lresp.hovered() || lresp.has_focus(), 0.15);
    let pop = theme::anim_bool(ui.ctx(), ("liked", &t.id), liked, 0.3);
    let outline = theme::lerp_color(theme::lerp_color(theme::text_dim(), theme::text(), lh), theme::RED, pop);
    super::ratings::unlike_heart(ui, lr.center(), 22.0 * (1.0 + 0.25 * (pop * std::f32::consts::PI).sin()), pop, outline, theme::RED, 0.0);
    if lresp.clicked()
        && let Some(action) = app.heard_like_action(!liked)
    {
        app.actions.push(action);
    }
    if playing {
        ui.ctx().request_repaint_after(std::time::Duration::from_millis(250));
    }
}
