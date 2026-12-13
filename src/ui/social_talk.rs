//! Talking about posts in Friends: reactions with names, comments with replies, and
//! keeping people away (block) or telling the service about them (report).
//!
//! The reaction picker opens in place under the post, a row of five, so it works the
//! same with a finger, a mouse or a TV remote. A post's comments open as a page of
//! their own, with replies under the comment they answer.

use egui::{Align2, Color32, Rect, Sense, Ui, pos2, vec2};

use super::{App, widgets};
use crate::social::{Comment, Person, Post, REACTIONS, Reacts};
use crate::theme::{self, icon};

/// Lucide 0.460's outlines (ISC), drawn with `super::vector::lucide`.
mod icons {
    pub const FLAME: &str = "M8.5 14.5A2.5 2.5 0 0 0 11 12c0-1.38-.5-2-1-3-1.072-2.143-.224-4.054 2-6 .5 2.5 2 4.9 4 6.5 2 1.6 3 3.5 3 5.5a7 7 0 1 1-14 0c0-1.153.433-2.294 1-3a2.5 2.5 0 0 0 2.5 2.5z";
    pub const PARTY: &str = "M5.8 11.3 2 22l10.7-3.79M4 3h.01M22 8h.01M15 2h.01M22 20h.01M22 2l-2.24.75a2.9 2.9 0 0 0-1.96 3.12c.1.86-.57 1.63-1.45 1.63h-.38c-.86 0-1.6.6-1.76 1.44L14 10M22 13l-.82-.33c-.86-.34-1.82.2-1.98 1.11c-.11.7-.72 1.22-1.43 1.22H17M11 2l.33.82c.34.86-.2 1.82-1.11 1.98C9.52 4.9 9 5.52 9 6.23V7M11 13c1.93 1.93 2.83 4.17 2 5-.83.83-3.07-.07-5-2-1.93-1.93-2.83-4.17-2-5 .83-.83 3.07.07 5 2z";
    pub const MESSAGE: &str = "M7.9 20A9 9 0 1 0 4 16.1L2 22z";
    pub const SEND: &str = "M14.536 21.686a.5.5 0 0 0 .937-.024l6.5-19a.496.496 0 0 0-.635-.635l-19 6.5a.5.5 0 0 0-.024.937l7.93 3.18a2 2 0 0 1 1.112 1.11zM21.854 2.147l-10.94 10.939";
}

/// A kind of reaction's colour.
pub(super) fn color(kind: &str) -> Color32 {
    match kind {
        "heart" => Color32::from_rgb(0xFF, 0x30, 0x48),
        "fire" => Color32::from_rgb(0xFF, 0x7A, 0x1A),
        "repeat" => Color32::from_rgb(0x1E, 0xC8, 0x5A),
        "chills" => Color32::from_rgb(0x4F, 0xB8, 0xF7),
        _ => Color32::from_rgb(0xB3, 0x88, 0xFF),
    }
}

/// A kind of reaction's name, as the picker shows it.
pub(super) fn name(kind: &str) -> &'static str {
    match kind {
        "heart" => crate::tr!("social-react-heart"),
        "fire" => crate::tr!("social-react-fire"),
        "repeat" => crate::tr!("social-react-repeat"),
        "chills" => crate::tr!("social-react-chills"),
        _ => crate::tr!("social-react-dance"),
    }
}

/// A kind of reaction's picture.
pub(super) fn glyph(ui: &Ui, kind: &str, center: egui::Pos2, size: f32, color: Color32) {
    match kind {
        "heart" => super::vector::heart(ui, center, size, true, color),
        "fire" => super::vector::lucide(ui, icons::FLAME, center, size, color),
        "repeat" => widgets::icon_at(ui, center, icon::REPEAT, size, color),
        "chills" => widgets::icon_at(ui, center, icon::SPARKLES, size, color),
        _ => super::vector::lucide(ui, icons::PARTY, center, size, color),
    }
}

/// A small text button. True when pressed.
fn text_button(ui: &mut Ui, at: egui::Pos2, label: &str, id: impl std::hash::Hash + std::fmt::Debug, color: Color32) -> (bool, f32) {
    let font = theme::semibold(12.5);
    let g = ui.painter().layout_no_wrap(label.to_owned(), font, color);
    let rect = Rect::from_min_size(at, g.size()).expand2(vec2(6.0, 6.0));
    let resp = widgets::named(ui.interact(rect, ui.scope_id().with(("talk-text", id)), Sense::click()), label);
    let c = if resp.hovered() || resp.has_focus() { theme::text() } else { color };
    ui.painter().galley(at, g.clone(), c);
    (resp.clicked(), g.size().x)
}

/// Under a post: React (or my reaction), Comment with how many, and how people reacted.
/// With `comments` false the Comment button isn't there (the thread is already open).
pub(super) fn bar(app: &mut App, ui: &mut Ui, post: &Post, comments: bool) {
    let r = &post.reacts;
    let (row, _) = ui.allocate_exact_size(vec2(ui.available_width(), 40.0), Sense::hover());
    let cy = row.center().y;
    let picking = app.social_view.picker == Some(post.id);

    // React: my reaction, or an empty heart.
    let (label, ink) = match &r.mine {
        Some(k) => (name(k), color(k)),
        None => (crate::tr!("social-react"), theme::text_dim()),
    };
    let font = theme::semibold(13.0);
    let lw = ui.painter().layout_no_wrap(label.to_owned(), font.clone(), ink).size().x;
    let react = Rect::from_min_size(pos2(row.left(), row.top() + 2.0), vec2(lw + 46.0, 36.0));
    let resp = widgets::named(ui.interact(react, ui.scope_id().with(("react", post.id)), Sense::click()), crate::tr!("social-react"));
    let lit = resp.hovered() || resp.has_focus() || picking;
    ui.painter().rect_filled(react, 18.0, theme::glass(if lit { 0.12 } else { 0.06 }));
    match &r.mine {
        Some(k) => glyph(ui, k, pos2(react.left() + 20.0, cy), 17.0, ink),
        None => super::vector::heart(ui, pos2(react.left() + 20.0, cy), 17.0, false, ink),
    }
    ui.painter().text(pos2(react.left() + 34.0, cy), Align2::LEFT_CENTER, label, font.clone(), if r.mine.is_some() { ink } else { theme::text() });
    if resp.clicked() {
        app.social_view.picker = if picking { None } else { Some(post.id) };
    }

    // Comment, with how many there are.
    if comments {
        let label = if r.comments > 0 { r.comments.to_string() } else { crate::tr!("social-comment").to_owned() };
        let cw = ui.painter().layout_no_wrap(label.clone(), font.clone(), ink).size().x;
        let rect = Rect::from_min_size(pos2(react.right() + 8.0, row.top() + 2.0), vec2(cw + 46.0, 36.0));
        let resp = widgets::named(ui.interact(rect, ui.scope_id().with(("comments", post.id)), Sense::click()), crate::tr!("social-comments"));
        ui.painter().rect_filled(rect, 18.0, theme::glass(if resp.hovered() || resp.has_focus() { 0.12 } else { 0.06 }));
        super::vector::lucide(ui, icons::MESSAGE, pos2(rect.left() + 20.0, cy), 16.0, theme::text());
        ui.painter().text(pos2(rect.left() + 34.0, cy), Align2::LEFT_CENTER, label, font, theme::text());
        if resp.clicked() {
            app.social_view.picker = None;
            app.social_view.reply_to = None;
            app.social.open_thread(post.clone());
        }
    }

    summary(ui, r, row);
    if picking {
        picker(app, ui, post.id, r.mine.as_deref());
    }
}

/// On the right of a post's bar: the kinds given, as overlapping discs, and how many.
fn summary(ui: &Ui, r: &Reacts, row: Rect) {
    let total = r.total();
    if total == 0 {
        return;
    }
    let cy = row.center().y;
    let n = ui.painter().layout_no_wrap(total.to_string(), theme::semibold(13.0), theme::text_dim());
    let mut x = row.right() - n.size().x;
    ui.painter().galley(pos2(x, cy - n.size().y / 2.0), n, theme::text_dim());
    x -= 16.0;
    let kinds = r.top();
    for k in kinds.iter().take(3).rev() {
        let c = pos2(x, cy);
        ui.painter().circle_filled(c, 12.5, theme::over(theme::glass(0.16), theme::bg()));
        glyph(ui, k, c, 13.0, color(k));
        x -= 16.0;
    }
}

/// The row of five reactions, under the bar. Picking mine again takes it back.
fn picker(app: &mut App, ui: &mut Ui, post: i64, mine: Option<&str>) {
    let size = 60.0;
    let gap = 6.0;
    let width = REACTIONS.len() as f32 * (size + gap) - gap;
    let (area, _) = ui.allocate_exact_size(vec2(ui.available_width(), size + 30.0), Sense::hover());
    let tray = Rect::from_min_size(area.left_top() + vec2(0.0, 2.0), vec2(width + 16.0, size + 26.0));
    ui.painter().rect_filled(tray, 20.0, theme::over(theme::glass(0.10), theme::bg()));
    for (i, kind) in REACTIONS.iter().enumerate() {
        let cell = Rect::from_min_size(tray.left_top() + vec2(8.0 + i as f32 * (size + gap), 6.0), vec2(size, size + 14.0));
        let resp = widgets::named(ui.interact(cell, ui.scope_id().with(("pick", post, *kind)), Sense::click()), name(kind));
        let on = mine == Some(*kind);
        let lit = theme::anim_bool(ui.ctx(), resp.id.with("lit"), resp.hovered() || resp.has_focus(), 0.12);
        let c = pos2(cell.center().x, cell.top() + 24.0);
        if on || lit > 0.0 {
            ui.painter().circle_filled(c, 22.0 + 3.0 * lit, theme::with_alpha(color(kind), if on { 0.28 } else { 0.18 * lit }));
        }
        glyph(ui, kind, c, 24.0 * (1.0 + 0.15 * lit), color(kind));
        let label = name(kind);
        let g = ui.painter().layout(label.to_owned(), theme::semibold(10.5), theme::text_dim(), size + 4.0);
        ui.painter().galley(pos2(cell.center().x - g.size().x / 2.0, cell.top() + 50.0), g, theme::text_dim());
        if resp.clicked() {
            app.social.react(post, if on { None } else { Some(kind) });
            app.social_view.picker = None;
        }
    }
}

/// A post opened with its comments: the post, then each comment with its replies under
/// it, and a box to write one at the bottom.
pub(super) fn thread(app: &mut App, ui: &mut Ui, accent: Color32) {
    if ui.add(egui::Button::new(egui::RichText::new(format!("‹ {}", crate::tr!("social-back"))).font(theme::semibold(14.0)).color(theme::text())).frame(false)).clicked() {
        app.social.close_thread();
        app.social_view.reply_to = None;
        return;
    }
    ui.add_space(8.0);
    report_box(app, ui);
    let Some(t) = app.social.state().thread.clone() else { return };
    let post = &t.post;
    let verb = if post.kind == "share" { crate::tr!("social-shared-verb") } else { crate::tr!("social-listened-verb") };
    if super::social::author_line(ui, &post.author, verb, post.at) {
        super::social::open_person(app, &post.author.id);
        app.social.close_thread();
        return;
    }
    if super::social::item_card(ui, &post.item) {
        super::social::open(app, &post.item);
    }
    bar(app, ui, post, false);
    ui.add_space(6.0);
    let shown = t.comments.iter().filter(|c| !c.hidden).count();
    super::social::heading(ui, &crate::tr!("social-comments-count", count = shown));
    if !t.loaded {
        widgets::note(ui, crate::tr!("social-loading"), theme::regular(14.0), theme::text_dim());
    } else if t.comments.is_empty() {
        widgets::note(ui, crate::tr!("social-no-comments"), theme::regular(14.0), theme::text_dim());
    }
    for c in t.comments.iter().filter(|c| c.reply_to.is_none()) {
        comment(app, ui, post, c, 0.0);
        for r in t.comments.iter().filter(|r| r.reply_to == Some(c.id)) {
            comment(app, ui, post, r, 42.0);
        }
    }
    ui.add_space(12.0);
    composer(app, ui, post.id, accent);
}

/// One comment: who and when, what they said, and what can be done with it.
fn comment(app: &mut App, ui: &mut Ui, post: &Post, c: &Comment, indent: f32) {
    let top = ui.cursor().min;
    let pic = Rect::from_min_size(pos2(top.x + indent, top.y + 4.0), vec2(32.0, 32.0));
    super::social::avatar(ui, &c.author, pic);
    let left = pic.right() + 10.0;
    let width = ui.max_rect().right() - left;
    ui.horizontal(|ui| {
        ui.add_space(left - top.x);
        ui.vertical(|ui| {
            ui.set_max_width(width);
            ui.add_space(4.0);
            let who = format!("{} · {}", c.author.name, super::social::ago(c.at));
            let (name_rect, _) = widgets::text_at_elided(ui, ui.cursor().min, &who, theme::semibold(13.0), theme::text(), width);
            let open = ui.interact(name_rect, ui.scope_id().with(("comment-who", c.id)), Sense::click());
            if widgets::named(open, &c.author.name).clicked() {
                super::social::open_person(app, &c.author.id);
                app.social.close_thread();
            }
            ui.add_space(name_rect.height() + 2.0);
            if c.hidden {
                widgets::note(ui, crate::tr!("social-comment-hidden"), theme::semibold(11.5), theme::text_dim());
            }
            let ink = if c.hidden { theme::text_dim() } else { theme::text() };
            ui.add(egui::Label::new(egui::RichText::new(&c.body).font(theme::regular(14.5)).color(ink)).wrap());
            ui.add_space(4.0);
            let (row, _) = ui.allocate_exact_size(vec2(width, 22.0), Sense::hover());
            let mut x = row.left();
            let dim = theme::text_dim();
            let mut button = |ui: &mut Ui, label: &str, key: &str| {
                let (clicked, w) = text_button(ui, pos2(x, row.top() + 3.0), label, (c.id, key.to_owned()), dim);
                x += w + 18.0;
                clicked
            };
            if button(ui, crate::tr!("social-reply"), "reply") {
                let to = c.reply_to.unwrap_or(c.id);
                app.social_view.reply_to = Some((to, c.author.name.clone()));
            }
            if c.can_hide && button(ui, if c.hidden { crate::tr!("social-unhide") } else { crate::tr!("social-hide") }, "hide") {
                app.social.hide_comment(c.id, !c.hidden);
            }
            if c.mine && button(ui, crate::tr!("social-delete-comment"), "delete") {
                app.social.delete_comment(post.id, c.id);
            }
            if !c.mine && button(ui, crate::tr!("social-report"), "report") {
                app.social_view.report = Some(super::social::Reporting { person: c.author.clone(), post: Some(post.id), comment: Some(c.id) });
            }
        });
    });
    ui.add_space(10.0);
}

/// The box at the bottom of a thread, saying who a reply answers.
fn composer(app: &mut App, ui: &mut Ui, post: i64, accent: Color32) {
    if let Some((_, to)) = app.social_view.reply_to.clone() {
        let (row, _) = ui.allocate_exact_size(vec2(ui.available_width(), 26.0), Sense::hover());
        let line = crate::tr!("social-replying-to", name = to);
        ui.painter().text(row.left_center(), Align2::LEFT_CENTER, line, theme::regular(13.0), theme::text_dim());
        let (cancel, _) = text_button(ui, pos2(row.right() - 60.0, row.top() + 5.0), crate::tr!("social-cancel"), ("reply-cancel", post), accent);
        if cancel {
            app.social_view.reply_to = None;
        }
    }
    let mut send = false;
    egui::Frame::new().fill(theme::glass(0.08)).corner_radius(24.0).inner_margin(egui::Margin { left: 16, right: 6, top: 6, bottom: 6 }).show(ui, |ui| {
        ui.horizontal(|ui| {
            let edit = egui::TextEdit::singleline(&mut app.social_view.comment)
                .hint_text(crate::tr!("social-comment-hint"))
                .font(theme::regular(15.5))
                .frame(egui::Frame::NONE)
                .char_limit(500)
                .desired_width(ui.available_width() - 48.0);
            let resp = ui.add(edit);
            if resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                send = true;
            }
            let ready = !app.social_view.comment.trim().is_empty();
            let (rect, b) = ui.allocate_exact_size(vec2(40.0, 40.0), Sense::click());
            ui.painter().circle_filled(rect.center(), 20.0, if ready { accent } else { theme::glass(0.10) });
            super::vector::lucide(ui, icons::SEND, rect.center(), 17.0, if ready { theme::on_fill(accent) } else { theme::text_dim() });
            if widgets::named(b, crate::tr!("social-send-comment")).clicked() {
                send = true;
            }
        });
    });
    if send && !app.social_view.comment.trim().is_empty() {
        let reply = app.social_view.reply_to.take().map(|(id, _)| id);
        app.social.comment(post, reply, &app.social_view.comment);
        app.social_view.comment.clear();
    }
}

/// Under someone's follow button: block or unblock them, and report them. Blocking asks
/// for a second press, so a stray one doesn't do it.
pub(super) fn guard(app: &mut App, ui: &mut Ui, person: &Person, blocked: bool) {
    let (row, _) = ui.allocate_exact_size(vec2(ui.available_width(), 30.0), Sense::hover());
    let now = ui.input(|i| i.time);
    let armed = app.social_view.block_armed.as_ref().is_some_and(|(id, at)| *id == person.id && now - at < 4.0);
    let label = if blocked {
        crate::tr!("social-unblock")
    } else if armed {
        crate::tr!("social-block-sure")
    } else {
        crate::tr!("social-block")
    };
    let color = if armed { theme::RED } else { theme::text_dim() };
    let (clicked, w) = text_button(ui, pos2(row.left() + 4.0, row.top() + 7.0), label, ("block", &person.id), color);
    if armed {
        ui.ctx().request_repaint_after(std::time::Duration::from_millis(250));
    }
    if clicked {
        if blocked {
            app.social.block(person, false);
        } else if armed {
            app.social_view.block_armed = None;
            app.social.block(person, true);
        } else {
            app.social_view.block_armed = Some((person.id.clone(), now));
        }
    }
    if !blocked {
        let (report, _) = text_button(ui, pos2(row.left() + w + 30.0, row.top() + 7.0), crate::tr!("social-report"), ("report", &person.id), theme::text_dim());
        if report {
            app.social_view.report = Some(super::social::Reporting { person: person.clone(), post: None, comment: None });
        }
    }
}

/// The reasons to report for, once Report was pressed; one press sends it.
pub(super) fn report_box(app: &mut App, ui: &mut Ui) {
    let Some(r) = app.social_view.report.clone() else { return };
    egui::Frame::new().fill(theme::glass(0.08)).corner_radius(16.0).inner_margin(egui::Margin::same(14)).show(ui, |ui| {
        ui.set_width(ui.available_width());
        let title = if r.comment.is_some() { crate::tr!("social-report-comment", name = r.person.name.clone()) } else { crate::tr!("social-report-person", name = r.person.name.clone()) };
        widgets::note(ui, &title, theme::bold(16.0), theme::text());
        widgets::note(ui, crate::tr!("social-report-why"), theme::regular(13.0), theme::text_dim());
        ui.add_space(8.0);
        let reasons = [
            ("spam", crate::tr!("social-report-spam")),
            ("abuse", crate::tr!("social-report-abuse")),
            ("hate", crate::tr!("social-report-hate")),
            ("other", crate::tr!("social-report-other")),
        ];
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = vec2(8.0, 8.0);
            for (key, label) in reasons {
                let font = theme::semibold(13.5);
                let w = ui.painter().layout_no_wrap(label.to_owned(), font.clone(), Color32::PLACEHOLDER).size().x + 28.0;
                let (rect, resp) = ui.allocate_exact_size(vec2(w, 36.0), Sense::click());
                let resp = widgets::named(resp, label);
                ui.painter().rect_filled(rect, 18.0, theme::glass(if resp.hovered() || resp.has_focus() { 0.16 } else { 0.10 }));
                ui.painter().text(rect.center(), Align2::CENTER_CENTER, label, font, theme::text());
                if resp.clicked() {
                    app.social.report(&r.person.id, r.post, r.comment, key);
                    app.social_view.report = None;
                }
            }
        });
        ui.add_space(6.0);
        if ui.add(egui::Button::new(egui::RichText::new(crate::tr!("social-cancel")).font(theme::semibold(13.5)).color(theme::text_dim())).frame(false)).clicked() {
            app.social_view.report = None;
        }
    });
    ui.add_space(10.0);
}
