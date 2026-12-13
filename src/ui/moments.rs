//! Friends, step 5: moments, and reactions at a moment in a song.
//!
//! A moment is where someone's listening: at the gym, at home, at work, in the car,
//! studying or at a party. Picking one puts a badge on your picture for a few hours, tags
//! what you play with it, and opens the friends' mix for it: what the people you follow
//! played there, the songs most of them played first.
//!
//! A mark is a reaction at a second of a song ("the beat comes in here!" at 0:42). The
//! people who follow you see it as a dot on the seek bar, and as a bubble with your picture
//! when the song gets there. It's set from the seek bar's menu, the pill under the phone's
//! seek bar, or the TV bar's button.

use egui::{Align2, Color32, Rect, Sense, Ui, pos2, vec2};

use super::{Action, App, Page, widgets};
use crate::model::{Link, Thumb, Track};
use crate::social::{MOMENTS, Mark, Mix, REACTIONS};
use crate::theme::{self, icon};

use super::social_talk::{color, glyph, name};

/// Lucide 0.460's outlines (ISC), drawn with `super::vector::lucide`.
mod icons {
    pub const DUMBBELL: &str = "M14.4 14.4 9.6 9.6M18.657 21.485a2 2 0 1 1-2.829-2.828l-1.767 1.768a2 2 0 1 1-2.829-2.829l6.364-6.364a2 2 0 1 1 2.829 2.829l-1.768 1.767a2 2 0 1 1 2.828 2.829zM21.5 21.5l-1.4-1.4M3.9 3.9 2.5 2.5M6.404 12.768a2 2 0 1 1-2.829-2.829l1.768-1.767a2 2 0 1 1-2.828-2.829l2.828-2.828a2 2 0 1 1 2.829 2.828l1.767-1.768a2 2 0 1 1 2.829 2.829z";
    pub const HOUSE: &str = "M15 21v-8a1 1 0 0 0-1-1h-4a1 1 0 0 0-1 1v8M3 10a2 2 0 0 1 .709-1.528l7-5.999a2 2 0 0 1 2.582 0l7 5.999A2 2 0 0 1 21 10v9a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z";
    pub const BRIEFCASE: &str = "M16 20V4a2 2 0 0 0-2-2h-4a2 2 0 0 0-2 2v16M4 6h16a2 2 0 0 1 2 2v10a2 2 0 0 1-2 2H4a2 2 0 0 1-2-2V8a2 2 0 0 1 2-2z";
    pub const CAR: &str = "M19 17h2c.6 0 1-.4 1-1v-3c0-.9-.7-1.7-1.5-1.9C18.7 10.6 16 10 16 10s-1.3-1.4-2.2-2.3c-.5-.4-1.1-.7-1.8-.7H5c-.6 0-1.1.4-1.4.9l-1.4 2.9A3.7 3.7 0 0 0 2 12v4c0 .6.4 1 1 1h2M5 17a2 2 0 1 0 4 0a2 2 0 1 0-4 0M9 17h6M15 17a2 2 0 1 0 4 0a2 2 0 1 0-4 0";
    pub const BOOK: &str = "M12 7v14M3 18a1 1 0 0 1-1-1V4a1 1 0 0 1 1-1h5a4 4 0 0 1 4 4 4 4 0 0 1 4-4h5a1 1 0 0 1 1 1v13a1 1 0 0 1-1 1h-6a3 3 0 0 0-3 3 3 3 0 0 0-3-3z";
    pub const PARTY: &str = "M5.8 11.3 2 22l10.7-3.79M4 3h.01M22 8h.01M15 2h.01M22 20h.01M22 2l-2.24.75a2.9 2.9 0 0 0-1.96 3.12c.1.86-.57 1.63-1.45 1.63h-.38c-.86 0-1.6.6-1.76 1.44L14 10M22 13l-.82-.33c-.86-.34-1.82.2-1.98 1.11c-.11.7-.72 1.22-1.43 1.22H17M11 2l.33.82c.34.86-.2 1.82-1.11 1.98C9.52 4.9 9 5.52 9 6.23V7M11 13c1.93 1.93 2.83 4.17 2 5-.83.83-3.07-.07-5-2-1.93-1.93-2.83-4.17-2-5 .83-.83 3.07.07 5 2z";
}

/// A reaction being written at a second of a song.
pub(super) struct Draft {
    song: String,
    at: u32,
    kind: &'static str,
    note: String,
}

/// The most a mark's note can say, as the server keeps it.
const NOTE_MAX: usize = 80;

/// How long, in the song's seconds, a mark's bubble stays once the song gets there.
const BUBBLE_SECS: f32 = 4.0;

/// A moment's name.
pub(super) fn moment_name(moment: &str) -> &'static str {
    match moment {
        "gym" => crate::tr!("moment-gym"),
        "home" => crate::tr!("moment-home"),
        "work" => crate::tr!("moment-work"),
        "car" => crate::tr!("moment-car"),
        "study" => crate::tr!("moment-study"),
        _ => crate::tr!("moment-party"),
    }
}

/// A moment's colour, for its badge.
fn moment_color(moment: &str) -> Color32 {
    match moment {
        "gym" => Color32::from_rgb(0xFF, 0x5A, 0x36),
        "home" => Color32::from_rgb(0x2E, 0xB8, 0x72),
        "work" => Color32::from_rgb(0x3D, 0x7B, 0xF7),
        "car" => Color32::from_rgb(0x14, 0xA8, 0xB8),
        "study" => Color32::from_rgb(0x8E, 0x63, 0xF0),
        _ => Color32::from_rgb(0xF0, 0x4A, 0xA8),
    }
}

/// A moment's picture.
fn moment_icon(ui: &Ui, moment: &str, center: egui::Pos2, size: f32, color: Color32) {
    let d = match moment {
        "gym" => icons::DUMBBELL,
        "home" => icons::HOUSE,
        "work" => icons::BRIEFCASE,
        "car" => icons::CAR,
        "study" => icons::BOOK,
        _ => icons::PARTY,
    };
    super::vector::lucide(ui, d, center, size, color);
}

/// The moment on someone's picture: a small disc at its lower right.
pub(super) fn badge(ui: &Ui, moment: &str, picture: Rect) {
    let r = (picture.width() * 0.2).max(8.0);
    let c = picture.right_bottom() - vec2(r * 0.55, r * 0.55);
    ui.painter().circle_filled(c, r + 2.0, theme::bg());
    ui.painter().circle_filled(c, r, moment_color(moment));
    moment_icon(ui, moment, c, r * 1.2, Color32::WHITE);
}

/// At the top of the feed: where I'm listening, and the friends' mix for it.
pub(super) fn card(app: &mut App, ui: &mut Ui, accent: Color32) {
    let mine = app.social.state().me.as_ref().and_then(|m| m.moment.clone());
    let frame = egui::Frame::new().fill(theme::glass(0.05)).corner_radius(14.0).inner_margin(egui::Margin::same(14));
    frame.show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.label(egui::RichText::new(crate::tr!("moment-title")).font(theme::bold(16.0)).color(theme::text()));
        ui.add_space(2.0);
        widgets::note(ui, crate::tr!("moment-desc"), theme::regular(12.5), theme::text_dim());
        ui.add_space(10.0);
        chips(app, ui, mine.as_deref(), accent);
        if let Some(m) = &mine {
            ui.add_space(14.0);
            mix(app, ui, m, accent);
        }
    });
    ui.add_space(16.0);
}

/// The six moments, wrapping onto as many rows as they need. The one I'm in is filled;
/// pressing it again says I'm not anywhere in particular.
fn chips(app: &mut App, ui: &mut Ui, mine: Option<&str>, accent: Color32) {
    let font = theme::semibold(13.5);
    let full = ui.available_width();
    let (h, gap) = (38.0, 8.0);
    let mut spots = Vec::new();
    let (mut x, mut y) = (0.0, 0.0);
    for m in MOMENTS {
        let w = ui.painter().layout_no_wrap(moment_name(m).to_owned(), font.clone(), Color32::WHITE).size().x + 48.0;
        if x > 0.0 && x + w > full {
            x = 0.0;
            y += h + gap;
        }
        spots.push((m, Rect::from_min_size(pos2(x, y), vec2(w, h))));
        x += w + gap;
    }
    let (area, _) = ui.allocate_exact_size(vec2(full, y + h), Sense::hover());
    for (m, r) in spots {
        let r = r.translate(area.min.to_vec2());
        let resp = widgets::named(ui.interact(r, ui.scope_id().with(("moment", m)), Sense::click()), moment_name(m));
        let on = mine == Some(m);
        let lit = widgets::tv_focus(ui, resp.id).max(if resp.hovered() { 1.0 } else { 0.0 });
        let (fill, ink) = if on { (accent, theme::on_fill(accent)) } else { (theme::glass(0.08 + 0.08 * lit), theme::text()) };
        ui.painter().rect_filled(r, h / 2.0, fill);
        moment_icon(ui, m, pos2(r.left() + 20.0, r.center().y), 16.0, ink);
        ui.painter().text(pos2(r.left() + 34.0, r.center().y), Align2::LEFT_CENTER, moment_name(m), font.clone(), ink);
        if resp.clicked() {
            app.social.set_moment(if on { None } else { Some(m) });
        }
    }
}

/// The friends' mix for `moment`: who's in it now, and its songs to play.
fn mix(app: &mut App, ui: &mut Ui, moment: &str, accent: Color32) {
    let Some(mix) = app.social.mix(moment) else {
        widgets::note(ui, crate::tr!("social-loading"), theme::regular(13.0), theme::text_dim());
        return;
    };
    here_now(ui, &mix);
    if mix.songs.is_empty() {
        widgets::note(ui, crate::tr!("moment-mix-empty"), theme::regular(13.0), theme::text_dim());
        return;
    }
    let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 76.0), Sense::click());
    let resp = widgets::named(resp, crate::tr!("moment-play"));
    let lit = widgets::tv_focus(ui, resp.id).max(if resp.hovered() { 1.0 } else { 0.0 });
    ui.painter().rect_filled(rect, 14.0, theme::glass(0.07 + 0.06 * lit));
    // The first songs' covers, fanned.
    let art = Rect::from_min_size(rect.left_top() + vec2(12.0, 12.0), vec2(52.0, 52.0));
    for (i, song) in mix.songs.iter().take(3).enumerate().rev() {
        let r = art.translate(vec2(i as f32 * 7.0, 0.0)).shrink(i as f32 * 3.0);
        match &song.thumb {
            Some(url) => widgets::paint_remote(ui, url, r, 8.0, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), Color32::WHITE),
            None => {
                ui.painter().rect_filled(r, 8.0, theme::over(theme::glass(0.16), theme::bg()));
                widgets::icon_at(ui, r.center(), icon::MUSIC, 18.0, theme::text_dim());
            }
        }
    }
    let left = art.right() + 14.0 + 14.0;
    let w = rect.right() - 64.0 - left;
    let title = crate::tr!("moment-mix", moment = moment_name(moment));
    widgets::text_at(ui, pos2(left, rect.top() + 18.0), &title, theme::bold(15.5), theme::text(), w);
    let count = crate::tr!("moment-mix-count", count = mix.songs.len());
    widgets::text_at(ui, pos2(left, rect.top() + 40.0), &count, theme::regular(12.5), theme::text_dim(), w);
    let play = pos2(rect.right() - 34.0, rect.center().y);
    ui.painter().circle_filled(play, 20.0 + 2.0 * lit, accent);
    widgets::icon_at(ui, play, icon::PLAY, 18.0, theme::on_fill(accent));
    if resp.clicked() {
        let tracks = mix.songs.iter().map(|s| track(&s.id, &s.title, &s.subtitle, s.thumb.as_deref())).collect();
        app.actions.push(Action::Play(tracks, 0));
    }
}

/// "Bia and 2 more are here too", with their pictures.
fn here_now(ui: &mut Ui, mix: &Mix) {
    let Some(first) = mix.now.first() else { return };
    let (row, _) = ui.allocate_exact_size(vec2(ui.available_width(), 32.0), Sense::hover());
    let shown = mix.now.len().min(4);
    let mut x = row.left() + 13.0;
    for p in mix.now.iter().take(shown) {
        let c = pos2(x, row.center().y);
        ui.painter().circle_filled(c, 14.5, theme::over(theme::glass(0.05), theme::bg()));
        super::social::avatar(ui, p, Rect::from_center_size(c, vec2(26.0, 26.0)));
        x += 18.0;
    }
    let text = match mix.now.len() {
        1 => crate::tr!("moment-now-one", name = first.name.as_str()),
        n => crate::tr!("moment-now-more", name = first.name.as_str(), count = n - 1),
    };
    widgets::text_at(ui, pos2(x + 8.0, row.center().y - 8.0), &text, theme::regular(13.0), theme::text_dim(), row.right() - x - 8.0);
    ui.add_space(8.0);
}

/// A song to play from what the server keeps of it.
fn track(id: &str, title: &str, subtitle: &str, thumb: Option<&str>) -> Track {
    Track {
        id: id.to_owned(),
        title: title.to_owned(),
        artists: vec![Link { name: subtitle.to_owned(), id: None }],
        thumbs: thumb.iter().map(|u| Thumb { url: (*u).to_owned(), width: 226, height: 226 }).collect(),
        ..Track::default()
    }
}

/// Each frame: ask for the marks on what's playing, once a song, and say a reaction was
/// added from wherever it was (the Friends page isn't open to say it).
pub(super) fn keep(app: &mut App) {
    if let Some(id) = app.playing_id() {
        app.social.marks_for(id);
    }
    if app.page == Page::Social {
        return;
    }
    let done = app.social.state().done.take();
    if let Some(done) = done {
        app.toast(done);
    }
}

/// The marks on the playing song, if they've come.
fn marks(app: &App) -> Vec<Mark> {
    let Some(id) = app.playing_id() else { return Vec::new() };
    let s = app.social.state();
    s.marks.as_ref().filter(|(song, _)| song == id).map(|(_, m)| m.clone()).unwrap_or_default()
}

/// The marks on a seek bar's `line`: a dot in the reaction's colour at each one's second.
pub(super) fn paint_marks(app: &App, ui: &Ui, line: Rect, total: f32) {
    if total <= 0.0 {
        return;
    }
    for m in marks(app) {
        let x = line.left() + line.width() * (m.at as f32 / total).clamp(0.0, 1.0);
        let c = pos2(x, line.center().y);
        let r = (line.height() / 2.0 + 1.5).clamp(3.0, 5.0);
        ui.painter().circle_filled(c, r + 1.5, theme::shade(0.55));
        ui.painter().circle_filled(c, r, color(&m.kind));
    }
}

/// When the song gets to a mark: a bubble over the player bar with who reacted and how.
pub(super) fn bubble(app: &App, ctx: &egui::Context) {
    if !app.playing() {
        return;
    }
    let pos = app.audio.status.position_smooth().as_secs_f32();
    let Some(m) = marks(app).into_iter().rfind(|m| (0.0..BUBBLE_SECS).contains(&(pos - m.at as f32))) else { return };
    let age = pos - m.at as f32;
    let t = if theme::anim_off() { 1.0 } else { (age / 0.3).min((BUBBLE_SECS - age) / 0.4).clamp(0.0, 1.0) };
    ctx.request_repaint_after(std::time::Duration::from_millis(33));
    let screen = ctx.content_rect();
    let bottom = screen.bottom() - app.bar_height() - 18.0 + 10.0 * (1.0 - t);
    egui::Area::new(egui::Id::unique("mark-bubble"))
        .order(egui::Order::Tooltip)
        .interactable(false)
        .pivot(Align2::CENTER_BOTTOM)
        .fixed_pos(pos2(screen.center().x, bottom))
        .show(ctx, |ui| {
            ui.set_opacity(t);
            egui::Frame::new()
                .fill(theme::menu_fill_solid())
                .corner_radius(24.0)
                .inner_margin(egui::Margin { left: 8, right: 18, top: 8, bottom: 8 })
                .show(ui, |ui| {
                    ui.set_max_width((screen.width() - 48.0).min(560.0));
                    ui.horizontal(|ui| {
                        let (r, _) = ui.allocate_exact_size(vec2(32.0, 32.0), Sense::hover());
                        super::social::avatar(ui, &m.author, r);
                        let (g, _) = ui.allocate_exact_size(vec2(24.0, 32.0), Sense::hover());
                        glyph(ui, &m.kind, g.center(), 18.0, color(&m.kind));
                        let text = match &m.note {
                            Some(note) => format!("{}: {note}", m.author.name),
                            None => format!("{} · {}", m.author.name, name(&m.kind)),
                        };
                        ui.add(egui::Label::new(egui::RichText::new(text).font(theme::semibold(14.5)).color(theme::text())).truncate());
                    });
                });
        });
}

/// Start a reaction at `at` seconds into what's playing.
pub(super) fn open_sheet(app: &mut App, at: f32) {
    let Some(song) = app.playing_id().map(str::to_owned) else { return };
    if !app.social_view.loaded {
        app.social_view.loaded = true;
        app.social.refresh();
    }
    app.social_view.mark = Some(Draft { song, at: at.max(0.0) as u32, kind: REACTIONS[0], note: String::new() });
}

/// The sheet that writes a reaction at a second of the song: its kind, a short note, and
/// mine already on the song, to take back.
pub(super) fn sheet(app: &mut App, ctx: &egui::Context) {
    let Some(mut draft) = app.social_view.mark.take() else { return };
    let accent = app.accent_color();
    let signed_in = app.social.state().me.is_some();
    let mine: Vec<Mark> = marks(app).into_iter().filter(|m| m.mine).collect();
    let mut keep = true;
    let screen = ctx.viewport_rect();
    let safe = ctx.content_rect();
    egui::Area::new(egui::Id::unique("mark-sheet")).order(egui::Order::Foreground).fixed_pos(screen.min).show(ctx, |ui| {
        let (_, back) = ui.allocate_exact_size(screen.size(), Sense::click());
        ui.painter().rect_filled(screen, 0.0, Color32::from_black_alpha(170));
        let width = (safe.width() - 24.0).min(520.0);
        let height = if signed_in { 372.0 + if mine.is_empty() { 0.0 } else { 30.0 + mine.len().min(3) as f32 * 44.0 } } else { 210.0 };
        // At the bottom on a phone; in the middle on a wide screen.
        let card = if safe.width() > 700.0 {
            Rect::from_center_size(safe.center(), vec2(width, height))
        } else {
            Rect::from_min_size(pos2(safe.center().x - width / 2.0, safe.bottom() - height - 8.0), vec2(width, height))
        };
        ui.painter().rect_filled(card, 22.0, theme::menu_fill_solid());
        if ui.input(|i| i.key_pressed(egui::Key::Escape)) || (back.clicked() && !card.contains(back.interact_pointer_pos().unwrap_or_default())) {
            keep = false;
        }
        let mut inner = ui.new_child(egui::UiBuilder::new().max_rect(card.shrink(18.0)));
        let ui = &mut inner;
        let title = crate::tr!("mark-title", time = super::fmt_time(draft.at));
        ui.label(egui::RichText::new(title).font(theme::bold(19.0)).color(theme::text()));
        ui.add_space(4.0);
        widgets::note(ui, crate::tr!("mark-desc"), theme::regular(13.5), theme::text_dim());
        ui.add_space(12.0);
        if !signed_in {
            widgets::note(ui, crate::tr!("social-need-profile"), theme::regular(14.0), theme::text_dim());
            ui.add_space(12.0);
            if super::social::big_button(ui, crate::tr!("social-create"), accent, true) {
                keep = false;
                app.actions.push(Action::Go(Page::Social));
            }
            return;
        }
        kinds(ui, &mut draft);
        ui.add_space(12.0);
        super::social::field(ui, crate::tr!("mark-note-hint"), &mut draft.note, "");
        if draft.note.chars().count() > NOTE_MAX {
            draft.note = draft.note.chars().take(NOTE_MAX).collect();
        }
        ui.add_space(12.0);
        if super::social::big_button(ui, crate::tr!("mark-post"), accent, true) {
            app.social.add_mark(&draft.song, draft.at, draft.kind, &draft.note);
            keep = false;
        }
        if !mine.is_empty() {
            ui.add_space(12.0);
            ui.label(egui::RichText::new(crate::tr!("mark-mine")).font(theme::semibold(13.0)).color(theme::text_dim()));
            for m in mine.iter().take(3) {
                let (row, _) = ui.allocate_exact_size(vec2(ui.available_width(), 44.0), Sense::hover());
                glyph(ui, &m.kind, pos2(row.left() + 12.0, row.center().y), 17.0, color(&m.kind));
                let time = super::fmt_time(m.at.max(0) as u32);
                let line = match &m.note {
                    Some(n) => format!("{time} · {n}"),
                    None => time,
                };
                widgets::text_at(ui, pos2(row.left() + 34.0, row.center().y - 9.0), &line, theme::regular(14.0), theme::text(), row.width() - 84.0);
                let x = Rect::from_center_size(pos2(row.right() - 18.0, row.center().y), vec2(36.0, 36.0));
                let resp = widgets::named(ui.interact(x, ui.scope_id().with(("mark-remove", m.id)), Sense::click()), crate::tr!("mark-remove"));
                let lit = widgets::tv_focus(ui, resp.id).max(if resp.hovered() { 1.0 } else { 0.0 });
                ui.painter().circle_filled(x.center(), 18.0, theme::glass(0.06 + 0.08 * lit));
                widgets::icon_at(ui, x.center(), icon::X, 16.0, theme::text_dim());
                if resp.clicked() {
                    app.social.delete_mark(m.id);
                }
            }
        }
    });
    if keep {
        app.social_view.mark = Some(draft);
    }
}

/// The five kinds of reaction, the one picked lit in its colour, with its name under them.
fn kinds(ui: &mut Ui, draft: &mut Draft) {
    let gap = 8.0;
    let size = ((ui.available_width() + gap) / REACTIONS.len() as f32 - gap).min(84.0);
    let (row, _) = ui.allocate_exact_size(vec2(ui.available_width(), size), Sense::hover());
    let mut x = row.left();
    for k in REACTIONS {
        let r = Rect::from_min_size(pos2(x, row.top()), vec2(size, size));
        let resp = widgets::named(ui.interact(r, ui.scope_id().with(("mark-kind", k)), Sense::click()), name(k));
        let on = draft.kind == k;
        let lit = widgets::tv_focus(ui, resp.id).max(if resp.hovered() { 1.0 } else { 0.0 });
        let fill = if on { theme::with_alpha(color(k), 0.22) } else { theme::glass(0.06 + 0.06 * lit) };
        ui.painter().rect_filled(r, 16.0, fill);
        if on {
            ui.painter().rect_stroke(r, 16.0, egui::Stroke::new(2.0, color(k)), egui::StrokeKind::Inside);
        }
        glyph(ui, k, r.center(), size * 0.38 * (1.0 + 0.1 * lit), color(k));
        if resp.clicked() {
            draft.kind = k;
        }
        x += size + gap;
    }
    ui.add_space(6.0);
    let (label, _) = ui.allocate_exact_size(vec2(ui.available_width(), 20.0), Sense::hover());
    ui.painter().text(label.center(), Align2::CENTER_CENTER, name(draft.kind), theme::semibold(14.0), color(draft.kind));
}
