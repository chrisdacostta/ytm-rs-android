//! Friends, step 6: chat. The Messages tab lists my conversations; one opens as a page of
//! bubbles, mine on the right in the accent colour, with a box to write at the bottom and
//! a button that sends the song playing. A song in a message plays with a tap.
//!
//! Two people can talk when one follows the other. What arrives while the app is open is
//! found by asking the server every so often (more often with a conversation on screen),
//! and said in a toast when it's from someone else than the conversation open.

use egui::{Align2, Color32, Rect, Sense, Ui, pos2, vec2};

use super::social::{Tab, ago, avatar, open};
use super::{App, Page, widgets};
use crate::social::{ChatMessage, Item, Person};
use crate::theme::{self, icon};

/// Lucide 0.460's outlines (ISC), drawn with `super::vector::lucide`.
mod icons {
    pub const SEND: &str = "M14.536 21.686a.5.5 0 0 0 .937-.024l6.5-19a.496.496 0 0 0-.635-.635l-19 6.5a.5.5 0 0 0-.024.937l7.93 3.18a2 2 0 0 1 1.112 1.11zM21.854 2.147l-10.94 10.939";
    pub const MESSAGE: &str = "M7.9 20A9 9 0 1 0 4 16.1L2 22z";
}

/// How often to look for news, in seconds: with a conversation on screen, and otherwise.
const POLL_OPEN: f64 = 6.0;
const POLL_IDLE: f64 = 45.0;

/// The most a message can say, as the server keeps it.
const BODY_MAX: usize = 1000;

/// Each frame: look for new messages when it's time, and wake up for the next look.
pub(super) fn keep(app: &mut App, ctx: &egui::Context, now: f64) {
    let (signed_in, open) = {
        let s = app.social.state();
        (s.me.is_some(), s.conversation.is_some())
    };
    if !signed_in {
        return;
    }
    // The first look is the refresh the app does when it starts: count from there.
    if app.social_view.polled <= 0.0 {
        app.social_view.polled = now;
        return;
    }
    let shown = open && app.page == Page::Social;
    let every = if shown { POLL_OPEN } else { POLL_IDLE };
    let next = app.social_view.polled + every;
    if now >= next {
        app.social.poll(shown);
        app.social_view.polled = now;
    } else {
        ctx.request_repaint_after(std::time::Duration::from_secs_f64(next - now));
    }
}

/// Talk to someone: their conversation, in Messages.
pub(super) fn open_with(app: &mut App, person: &Person) {
    app.social_view.person = None;
    app.social_view.tab = Tab::Inbox;
    app.social_view.message.clear();
    app.social_view.picked_message = None;
    app.social.open_chat(person.clone());
}

/// The Messages tab: my conversations, and the people I follow to start one with.
pub(super) fn list(app: &mut App, ui: &mut Ui, accent: Color32) {
    let (chats, following) = {
        let s = app.social.state();
        (s.chats.clone(), s.following.clone())
    };
    let fresh: Vec<Person> = following.into_iter().filter(|p| !chats.iter().any(|c| c.person.id == p.id)).collect();
    if !fresh.is_empty() {
        super::social::heading(ui, crate::tr!("chat-start"));
        start_row(app, ui, &fresh);
        ui.add_space(8.0);
    }
    if chats.is_empty() {
        ui.add_space(12.0);
        widgets::note(ui, crate::tr!("chat-empty"), theme::regular(14.5), theme::text_dim());
        return;
    }
    super::social::heading(ui, crate::tr!("chat-conversations"));
    for c in chats {
        let (row, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 68.0), Sense::click());
        let resp = widgets::named(resp, &c.person.name);
        let lit = widgets::tv_focus(ui, resp.id).max(if resp.hovered() { 1.0 } else { 0.0 });
        if lit > 0.0 {
            ui.painter().rect_filled(row, 14.0, theme::glass(0.06 * lit));
        }
        avatar(ui, &c.person, Rect::from_center_size(pos2(row.left() + 32.0, row.center().y), vec2(48.0, 48.0)));
        let left = row.left() + 68.0;
        let when = ago(c.last.at);
        let wg = ui.painter().layout_no_wrap(when, theme::regular(12.0), theme::text_dim());
        let right = row.right() - 12.0;
        ui.painter().galley(pos2(right - wg.size().x, row.top() + 16.0), wg.clone(), theme::text_dim());
        let w = right - wg.size().x - 12.0 - left;
        let unread = c.unread > 0;
        widgets::text_at(ui, pos2(left, row.top() + 14.0), &c.person.name, if unread { theme::bold(15.5) } else { theme::semibold(15.0) }, theme::text(), w);
        let line = if c.last.mine { crate::tr!("chat-you", text = crate::social::preview(&c.last)) } else { crate::social::preview(&c.last) };
        let ink = if unread { theme::text() } else { theme::text_dim() };
        widgets::text_at_elided(ui, pos2(left, row.top() + 38.0), &line, theme::regular(13.5), ink, right - 34.0 - left);
        if unread {
            let n = c.unread.min(99).to_string();
            let badge = Rect::from_center_size(pos2(right - 10.0, row.top() + 46.0), vec2(if n.len() > 1 { 26.0 } else { 20.0 }, 20.0));
            ui.painter().rect_filled(badge, 10.0, accent);
            ui.painter().text(badge.center(), Align2::CENTER_CENTER, n, theme::bold(11.5), theme::on_fill(accent));
        }
        if resp.clicked() {
            open_with(app, &c.person);
        }
    }
}

/// People I follow and haven't talked to, as pictures with their names: a tap starts.
fn start_row(app: &mut App, ui: &mut Ui, people: &[Person]) {
    let (cell, gap) = (72.0, 8.0);
    egui::ScrollArea::horizontal().id_salt("chat-start").show(ui, |ui| {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = gap;
            for p in people {
                let (r, resp) = ui.allocate_exact_size(vec2(cell, 84.0), Sense::click());
                let resp = widgets::named(resp, &p.name);
                let lit = widgets::tv_focus(ui, resp.id).max(if resp.hovered() { 1.0 } else { 0.0 });
                let pic = Rect::from_center_size(pos2(r.center().x, r.top() + 28.0), vec2(52.0, 52.0) * (1.0 + 0.06 * lit));
                if lit > 0.0 {
                    ui.painter().circle_filled(pic.center(), pic.width() / 2.0 + 4.0, theme::glass(0.10 * lit));
                }
                avatar(ui, p, pic);
                let first = p.name.split_whitespace().next().unwrap_or(&p.name);
                widgets::text_at_elided(ui, pos2(r.left() + 2.0, r.top() + 60.0), first, theme::regular(12.5), theme::text(), cell - 4.0);
                if resp.clicked() {
                    open_with(app, p);
                }
            }
        });
    });
}

/// A conversation: who, the messages, and the box to write.
pub(super) fn page(app: &mut App, ui: &mut Ui, accent: Color32) {
    if ui.add(egui::Button::new(egui::RichText::new(format!("‹ {}", crate::tr!("social-back"))).font(theme::semibold(14.0)).color(theme::text())).frame(false)).clicked() {
        app.social.close_chat();
        app.social.load_chats();
        return;
    }
    let Some(c) = app.social.state().conversation.clone() else { return };
    ui.add_space(6.0);
    // Who: a tap opens their profile.
    let (head, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 56.0), Sense::click());
    let resp = widgets::named(resp, &c.person.name);
    avatar(ui, &c.person, Rect::from_center_size(pos2(head.left() + 24.0, head.center().y), vec2(44.0, 44.0)));
    widgets::text_at(ui, pos2(head.left() + 58.0, head.top() + 8.0), &c.person.name, theme::bold(17.0), theme::text(), head.width() - 58.0);
    widgets::text_at(ui, pos2(head.left() + 58.0, head.top() + 31.0), &format!("@{}", c.person.handle), theme::regular(13.0), theme::text_dim(), head.width() - 58.0);
    if resp.clicked() {
        let id = c.person.id.clone();
        app.social.close_chat();
        super::social::open_person(app, &id);
        return;
    }
    ui.add_space(8.0);
    if !c.loaded {
        widgets::note(ui, crate::tr!("social-loading"), theme::regular(14.0), theme::text_dim());
    } else if c.messages.is_empty() {
        widgets::note(ui, &crate::tr!("chat-say-hi", name = c.person.name.as_str()), theme::regular(14.0), theme::text_dim());
    }
    let last_mine = c.messages.iter().rposition(|m| m.mine);
    let mut last_rect = None;
    for (i, m) in c.messages.iter().enumerate() {
        let next = c.messages.get(i + 1);
        // The time under the last of a run: before the other person talks, or a while passes.
        let ends_run = next.is_none_or(|n| n.mine != m.mine || n.at - m.at > 600);
        let seen = Some(i) == last_mine && m.seen;
        last_rect = Some(bubble(app, ui, m, ends_run, seen, accent));
        ui.add_space(if ends_run { 10.0 } else { 3.0 });
    }
    // To the newest when one arrives or is sent.
    if c.messages.len() != app.social_view.chat_len {
        app.social_view.chat_len = c.messages.len();
        if let Some(r) = last_rect {
            ui.scroll_to_rect(r, Some(egui::Align::BOTTOM));
        }
    }
    ui.add_space(8.0);
    // Neither follows the other any more: say why there's no box to write in.
    let can_talk = app.social.state().chats.iter().find(|x| x.person.id == c.person.id).is_none_or(|x| x.can_talk);
    if can_talk {
        composer(app, ui, &c.person, accent);
    } else {
        widgets::note(ui, crate::tr!("chat-cannot-talk"), theme::regular(13.5), theme::text_dim());
    }
}

/// One message as a bubble: mine on the right, theirs on the left. A tap on one of mine
/// offers to take it back.
fn bubble(app: &mut App, ui: &mut Ui, m: &ChatMessage, time: bool, seen: bool, accent: Color32) -> Rect {
    let full = ui.available_width();
    let max = (full * 0.78).min(460.0);
    let pad = 12.0;
    let (fill, ink) = if m.mine { (accent, theme::on_fill(accent)) } else { (theme::glass(0.10), theme::text()) };
    let text = m.body.as_ref().map(|b| ui.painter().layout(b.clone(), theme::regular(15.0), ink, max - pad * 2.0));
    let card_h = if m.item.is_some() { 60.0 } else { 0.0 };
    let text_w = text.as_ref().map_or(0.0, |g| g.size().x);
    let w = if m.item.is_some() { max } else { (text_w + pad * 2.0).max(44.0) };
    let h = card_h + text.as_ref().map_or(0.0, |g| g.size().y + if card_h > 0.0 { 8.0 } else { pad * 2.0 - 4.0 }) + if card_h > 0.0 { 8.0 } else { 0.0 };
    let (row, _) = ui.allocate_exact_size(vec2(full, h), Sense::hover());
    let x = if m.mine { row.right() - w } else { row.left() };
    let rect = Rect::from_min_size(pos2(x, row.top()), vec2(w, h));
    let resp = widgets::named(ui.interact(rect, ui.scope_id().with(("chat-msg", m.id)), Sense::click()), &crate::social::preview(m));
    ui.painter().rect_filled(rect, 18.0, fill);
    let mut y = rect.top();
    if let Some(item) = &m.item {
        let card = Rect::from_min_size(rect.min + vec2(6.0, 6.0), vec2(w - 12.0, 52.0));
        if song_card(ui, item, card, m.mine, accent, m.id) {
            open(app, item);
        }
        y = card.bottom() + 2.0;
    }
    if let Some(g) = text {
        let top = if m.item.is_some() { y + 4.0 } else { y + pad - 2.0 };
        ui.painter().galley(pos2(rect.left() + pad, top), g, ink);
    }
    let picked = app.social_view.picked_message == Some(m.id);
    if m.mine && resp.clicked() {
        app.social_view.picked_message = if picked { None } else { Some(m.id) };
    }
    let mut bottom = rect;
    if time || seen || picked {
        let line = match (seen, time) {
            (true, _) => format!("{} · {}", ago(m.at), crate::tr!("chat-seen")),
            _ => ago(m.at),
        };
        let (under, _) = ui.allocate_exact_size(vec2(full, 18.0), Sense::hover());
        let (align, at) = if m.mine { (Align2::RIGHT_CENTER, pos2(under.right() - 4.0, under.center().y)) } else { (Align2::LEFT_CENTER, pos2(under.left() + 4.0, under.center().y)) };
        ui.painter().text(at, align, line, theme::regular(11.5), theme::text_dim());
        bottom = bottom.union(under);
    }
    if picked {
        let (under, _) = ui.allocate_exact_size(vec2(full, 30.0), Sense::hover());
        let label = crate::tr!("chat-unsend");
        let g = ui.painter().layout_no_wrap(label.to_owned(), theme::semibold(13.0), theme::RED);
        let r = Rect::from_min_size(pos2(under.right() - g.size().x - 20.0, under.top() + 2.0), g.size() + vec2(20.0, 10.0));
        let b = widgets::named(ui.interact(r, ui.scope_id().with(("chat-unsend", m.id)), Sense::click()), label);
        ui.painter().rect_filled(r, 13.0, theme::glass(if b.hovered() || b.has_focus() { 0.14 } else { 0.07 }));
        ui.painter().galley(r.min + vec2(10.0, 5.0), g, theme::RED);
        if b.clicked() {
            app.social.unsay(m.id);
            app.social_view.picked_message = None;
        }
        bottom = bottom.union(under);
    }
    bottom
}

/// A song, playlist or album in a message: its cover, name and a play mark. True when tapped.
fn song_card(ui: &mut Ui, item: &Item, rect: Rect, mine: bool, accent: Color32, id: i64) -> bool {
    let resp = widgets::named(ui.interact(rect, ui.scope_id().with(("chat-item", id)), Sense::click()), &item.title);
    let lit = widgets::tv_focus(ui, resp.id).max(if resp.hovered() { 1.0 } else { 0.0 });
    let back = if mine { theme::shade(0.18 + 0.08 * lit) } else { theme::glass(0.08 + 0.06 * lit) };
    ui.painter().rect_filled(rect, 13.0, back);
    let art = Rect::from_min_size(rect.min + vec2(6.0, 6.0), vec2(40.0, 40.0));
    match &item.thumb {
        Some(url) => widgets::paint_remote(ui, url, art, 7.0, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), Color32::WHITE),
        None => {
            ui.painter().rect_filled(art, 7.0, theme::glass(0.12));
            widgets::icon_at(ui, art.center(), icon::MUSIC, 16.0, theme::text_dim());
        }
    }
    let ink = if mine { theme::on_fill(accent) } else { theme::text() };
    let left = art.right() + 10.0;
    let w = rect.right() - 40.0 - left;
    widgets::text_at_elided(ui, pos2(left, rect.top() + 8.0), &item.title, theme::semibold(14.0), ink, w);
    widgets::text_at_elided(ui, pos2(left, rect.top() + 28.0), &item.subtitle, theme::regular(12.0), theme::with_alpha(ink, 0.75), w);
    widgets::icon_at(ui, pos2(rect.right() - 20.0, rect.center().y), icon::PLAY, 16.0, ink);
    resp.clicked()
}

/// The box to write in, Send, and a button that sends the song playing.
fn composer(app: &mut App, ui: &mut Ui, to: &Person, accent: Color32) {
    let playing = app.playing_track().map(|t| Item {
        target_kind: "song".into(),
        target_id: t.id.clone(),
        title: t.title.clone(),
        subtitle: t.artists.first().map(|a| a.name.clone()).unwrap_or_default(),
        thumb: t.thumbs.iter().min_by_key(|th| th.width.abs_diff(226)).map(|th| th.url.clone()),
        note: None,
    });
    let mut send = false;
    let mut send_song = false;
    egui::Frame::new().fill(theme::glass(0.08)).corner_radius(24.0).inner_margin(egui::Margin { left: 16, right: 6, top: 6, bottom: 6 }).show(ui, |ui| {
        ui.horizontal(|ui| {
            // The row as tall as its buttons from the start, so the box is centred on them.
            ui.set_min_height(40.0);
            let extra = if playing.is_some() { 96.0 } else { 48.0 };
            let edit = egui::TextEdit::singleline(&mut app.social_view.message)
                .hint_text(crate::tr!("chat-hint"))
                .font(theme::regular(15.5))
                .frame(egui::Frame::NONE)
                .char_limit(BODY_MAX)
                .desired_width(ui.available_width() - extra);
            let resp = ui.add(edit);
            if resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                send = true;
            }
            if let Some(song) = &playing {
                let (rect, b) = ui.allocate_exact_size(vec2(40.0, 40.0), Sense::click());
                let b = widgets::named(b, &crate::tr!("chat-send-playing", title = song.title.as_str())).on_hover_text(crate::tr!("chat-send-playing", title = song.title.as_str()));
                let lit = widgets::tv_focus(ui, b.id).max(if b.hovered() { 1.0 } else { 0.0 });
                ui.painter().circle_filled(rect.center(), 20.0, theme::glass(0.08 + 0.08 * lit));
                widgets::icon_at(ui, rect.center(), icon::MUSIC, 17.0, theme::text());
                if b.clicked() {
                    send_song = true;
                }
            }
            let ready = !app.social_view.message.trim().is_empty();
            let (rect, b) = ui.allocate_exact_size(vec2(40.0, 40.0), Sense::click());
            ui.painter().circle_filled(rect.center(), 20.0, if ready { accent } else { theme::glass(0.10) });
            super::vector::lucide(ui, icons::SEND, rect.center(), 17.0, if ready { theme::on_fill(accent) } else { theme::text_dim() });
            if widgets::named(b, crate::tr!("chat-send")).clicked() {
                send = true;
            }
        });
    });
    if send_song && let Some(song) = &playing {
        app.social.say(to, &app.social_view.message, Some(song));
        app.social_view.message.clear();
    } else if send && !app.social_view.message.trim().is_empty() {
        app.social.say(to, &app.social_view.message, None);
        app.social_view.message.clear();
    }
}

/// On someone's profile: a button that opens our conversation.
pub(super) fn message_button(app: &mut App, ui: &mut Ui, person: &Person) {
    let label = crate::tr!("chat-message");
    let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 46.0), Sense::click());
    let resp = widgets::named(resp, label);
    let lit = widgets::tv_focus(ui, resp.id).max(if resp.hovered() { 1.0 } else { 0.0 });
    ui.painter().rect_filled(rect, 23.0, theme::glass(0.08 + 0.06 * lit));
    let g = ui.painter().layout_no_wrap(label.to_owned(), theme::semibold(15.0), theme::text());
    let x = rect.center().x - (g.size().x + 26.0) / 2.0;
    super::vector::lucide(ui, icons::MESSAGE, pos2(x + 9.0, rect.center().y), 17.0, theme::text());
    ui.painter().galley(pos2(x + 26.0, rect.center().y - g.size().y / 2.0), g, theme::text());
    if resp.clicked() {
        open_with(app, person);
    }
}
