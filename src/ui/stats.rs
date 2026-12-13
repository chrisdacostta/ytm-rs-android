//! The Stats page (beta): time listened, plays, and the songs and artists heard most,
//! from what the app counted on this device (`crate::stats`), with a summary to share.
//! Also the Telegram community card, which says the channel opens soon.

use egui::{Align2, Color32, Rect, Sense, Ui, pos2, vec2};

use crate::stats::{Period, Summary, duration_label};
use crate::theme;

use super::{App, widgets};

/// Lucide 0.460's outlines (ISC), as the Settings icons are drawn.
pub(super) mod icons {
    pub const CHART: &str = "M3 3v16a2 2 0 0 0 2 2h16M18 17V9M13 17V5M8 17v-3";
    pub const SEND: &str = "M14.536 21.686a.5.5 0 0 0 .937-.024l6.5-19a.496.496 0 0 0-.635-.635l-19 6.5a.5.5 0 0 0-.024.937l7.93 3.18a2 2 0 0 1 1.112 1.11zM21.854 2.147l-10.94 10.939";
}

const CARD_RADIUS: f32 = 14.0;

fn period_label(p: Period) -> &'static str {
    match p {
        Period::Week => crate::tr!("stats-period-week"),
        Period::Month => crate::tr!("stats-period-month"),
        Period::All => crate::tr!("stats-period-all"),
    }
}

/// A small "Beta" tag in the accent colour, `at` its left centre. Returns its rect.
pub(super) fn beta_tag(ui: &Ui, at: egui::Pos2, accent: Color32) -> Rect {
    let text = crate::tr!("stats-beta");
    let font = theme::bold(10.5);
    let w = ui.painter().layout_no_wrap(text.to_owned(), font.clone(), Color32::PLACEHOLDER).size().x + 12.0;
    let rect = Rect::from_min_size(pos2(at.x, at.y - 9.0), vec2(w, 18.0));
    ui.painter().rect_filled(rect, 9.0, theme::with_alpha(accent, 0.18));
    ui.painter().text(rect.center(), Align2::CENTER_CENTER, text, font, accent);
    rect
}

fn card(ui: &mut Ui, h: f32) -> Rect {
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), h), Sense::hover());
    ui.painter().rect_filled(rect, CARD_RADIUS, theme::glass(0.07));
    rect
}

/// The period as the server counts it: the last 7 or 30 days, or 0 for all.
pub(super) fn period_days(p: Period) -> i64 {
    match p {
        Period::Week => 7,
        Period::Month => 30,
        Period::All => 0,
    }
}

pub(super) fn page(app: &mut App, ui: &mut Ui) {
    super::social::centered(ui, 720.0, |ui| page_column(app, ui));
}

fn page_column(app: &mut App, ui: &mut Ui) {
    let accent = app.accent_color();
    let w = ui.available_width();
    // With a Friends profile the numbers are the server's sum over every device, and
    // friends are ranked beside them; otherwise this device's own.
    let signed_in = app.social.state().me.is_some();
    let now = ui.input(|i| i.time);
    if signed_in && app.stats_sent_at.is_none_or(|t| now - t > 60.0) {
        app.send_listening(now);
    }
    let days = period_days(app.stats_period);
    let (totals, board) = if signed_in { app.social.ranking(days) } else { (None, None) };

    // Title, and that it's a test.
    let (head, _) = ui.allocate_exact_size(vec2(w, 40.0), Sense::hover());
    let title = ui.painter().text(head.left_center(), Align2::LEFT_CENTER, crate::tr!("stats-title"), theme::bold(24.0), theme::text());
    beta_tag(ui, pos2(title.right() + 10.0, head.center().y), accent);
    let note = if signed_in { crate::tr!("stats-all-devices") } else { crate::tr!("stats-beta-note") };
    widgets::note(ui, note, theme::regular(13.0), theme::text_dim());
    ui.add_space(14.0);

    // The period.
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 8.0;
        for p in Period::ALL {
            let label = period_label(p);
            let font = theme::semibold(13.0);
            let tw = ui.painter().layout_no_wrap(label.to_owned(), font.clone(), Color32::PLACEHOLDER).size().x + 26.0;
            let (rect, resp) = ui.allocate_exact_size(vec2(tw, 34.0), Sense::click());
            let resp = widgets::named(resp, label);
            let on = app.stats_period == p;
            let (fill, color) = if on { (theme::text(), theme::on_text()) } else { (theme::glass(0.10), theme::text()) };
            ui.painter().rect_filled(rect, 17.0, fill);
            ui.painter().text(rect.center(), Align2::CENTER_CENTER, label, font, color);
            if resp.clicked() {
                app.stats_period = p;
            }
        }
    });
    ui.add_space(16.0);

    let sum = totals.as_ref().map_or_else(|| app.stats.summary(app.stats_period), crate::social::Totals::summary);
    if sum.secs < 1.0 {
        let rect = card(ui, 120.0);
        super::vector::lucide(ui, icons::CHART, pos2(rect.center().x, rect.top() + 36.0), 26.0, theme::text_dim());
        widgets::text_at(ui, pos2(rect.left() + 20.0, rect.top() + 62.0), crate::tr!("stats-empty"), theme::regular(13.5), theme::text_dim(), rect.width() - 40.0);
        friends(app, ui, signed_in, board.as_deref(), accent);
        ui.add_space(24.0);
        community_card(app, ui);
        return;
    }

    hero(ui, &sum, accent);
    ui.add_space(10.0);
    figures(ui, &sum);
    ui.add_space(10.0);
    chart(ui, &sum, accent);

    heading(ui, crate::tr!("stats-top-artists"));
    for (i, (name, secs, _, thumb)) in sum.top_artists.iter().enumerate() {
        ranked_row(ui, i, thumb.as_deref(), true, name, &duration_label(*secs), None);
    }
    let mut play = None;

    heading(ui, crate::tr!("stats-top-songs"));
    for (i, song) in sum.top_songs.iter().enumerate() {
        let plays = crate::tr!("stats-plays-count", count = song.plays as i64);
        if ranked_row(ui, i, song.meta.thumb.as_deref(), false, &song.meta.title, &song.meta.artist, Some(&plays)) {
            play = Some(i);
        }
    }
    // A tap on a top song plays the list from there.
    if let Some(start) = play {
        let tracks = sum.top_songs.iter().map(|s| crate::model::Track {
            id: s.id.clone(),
            title: s.meta.title.clone(),
            artists: vec![crate::model::Link { name: s.meta.artist.clone(), id: s.meta.artist_id.clone() }],
            thumbs: s.meta.thumb.iter().map(|u| crate::model::Thumb { url: u.clone(), width: 120, height: 120 }).collect(),
            ..Default::default()
        }).collect();
        app.actions.push(super::Action::Play(tracks, start));
    }

    friends(app, ui, signed_in, board.as_deref(), accent);

    ui.add_space(20.0);
    ui.horizontal(|ui| {
        if widgets::pill(ui, crate::tr!("stats-share"), None, true).clicked() {
            share(app, ui.ctx(), &sum);
        }
        ui.add_space(6.0);
        // With a profile the numbers live on the server too; deleting the profile clears them.
        if !signed_in && widgets::pill(ui, crate::tr!("stats-clear"), None, false).clicked() {
            app.stats.clear();
            app.toast(crate::tr!("stats-cleared"));
        }
    });
    ui.add_space(24.0);
    community_card(app, ui);
}

/// Me and the people I follow, by time listened in the period. Without a profile, an
/// invitation to make one.
fn friends(app: &mut App, ui: &mut Ui, signed_in: bool, board: Option<&[crate::social::Standing]>, accent: Color32) {
    heading(ui, crate::tr!("stats-friends"));
    if !signed_in {
        let rect = card(ui, 92.0);
        widgets::text_at(ui, pos2(rect.left() + 18.0, rect.top() + 16.0), crate::tr!("stats-friends-invite"), theme::regular(13.5), theme::text_dim(), rect.width() - 36.0);
        let label = crate::tr!("social-create");
        let font = theme::semibold(13.5);
        let bw = ui.painter().layout_no_wrap(label.to_owned(), font.clone(), Color32::PLACEHOLDER).size().x + 30.0;
        let button = Rect::from_min_size(pos2(rect.left() + 18.0, rect.bottom() - 46.0), vec2(bw, 34.0));
        ui.painter().rect_filled(button, 17.0, accent);
        ui.painter().text(button.center(), Align2::CENTER_CENTER, label, font, theme::on_fill(accent));
        if widgets::named(ui.interact(button, ui.scope_id().with("stats-make-profile"), Sense::click()), label).clicked() {
            app.actions.push(super::Action::Go(super::Page::Social));
        }
        return;
    }
    let Some(board) = board else {
        widgets::note(ui, crate::tr!("social-loading"), theme::regular(13.5), theme::text_dim());
        return;
    };
    if board.len() <= 1 {
        widgets::note(ui, crate::tr!("stats-friends-empty"), theme::regular(13.5), theme::text_dim());
    }
    for (i, row) in board.iter().enumerate() {
        if super::social::standing_row(ui, i, row, accent) && !row.me {
            super::social::open_person(app, &row.person.id);
        }
    }
}

/// The time listened, big, over a wash of the accent.
fn hero(ui: &mut Ui, sum: &Summary, accent: Color32) {
    let rect = card(ui, 118.0);
    ui.painter().rect_filled(rect, CARD_RADIUS, theme::with_alpha(accent, 0.16));
    let left = rect.left() + 20.0;
    ui.painter().text(pos2(left, rect.top() + 26.0), Align2::LEFT_CENTER, crate::tr!("stats-time"), theme::semibold(13.0), theme::text_dim());
    ui.painter().text(pos2(left, rect.top() + 64.0), Align2::LEFT_CENTER, duration_label(sum.secs), theme::bold(34.0), theme::text());
    let days = crate::tr!("stats-days-count", count = sum.days_listened as i64);
    ui.painter().text(pos2(left, rect.bottom() - 20.0), Align2::LEFT_CENTER, days, theme::regular(12.5), theme::text_dim());
    super::vector::lucide(ui, icons::CHART, pos2(rect.right() - 34.0, rect.top() + 34.0), 26.0, accent);
}

/// Plays, songs and artists, side by side.
fn figures(ui: &mut Ui, sum: &Summary) {
    let gap = 8.0;
    let (row, _) = ui.allocate_exact_size(vec2(ui.available_width(), 74.0), Sense::hover());
    let each = (row.width() - 2.0 * gap) / 3.0;
    let items = [
        (sum.plays.to_string(), crate::tr!("stats-plays")),
        (sum.songs.to_string(), crate::tr!("stats-songs")),
        (sum.artists.to_string(), crate::tr!("stats-artists")),
    ];
    for (i, (value, label)) in items.iter().enumerate() {
        let r = Rect::from_min_size(pos2(row.left() + i as f32 * (each + gap), row.top()), vec2(each, row.height()));
        ui.painter().rect_filled(r, CARD_RADIUS, theme::glass(0.07));
        ui.painter().text(pos2(r.left() + 14.0, r.top() + 27.0), Align2::LEFT_CENTER, value, theme::bold(22.0), theme::text());
        widgets::text_at(ui, pos2(r.left() + 14.0, r.top() + 46.0), label, theme::regular(12.0), theme::text_dim(), r.width() - 20.0);
    }
}

/// A bar a day, the last 7 or 30 days.
fn chart(ui: &mut Ui, sum: &Summary, accent: Color32) {
    let rect = card(ui, 150.0);
    ui.painter().text(pos2(rect.left() + 16.0, rect.top() + 20.0), Align2::LEFT_CENTER, crate::tr!("stats-daily"), theme::semibold(13.0), theme::text_dim());
    let plot = Rect::from_min_max(pos2(rect.left() + 16.0, rect.top() + 40.0), pos2(rect.right() - 16.0, rect.bottom() - 16.0));
    let max = sum.daily.iter().copied().fold(0.0_f64, f64::max).max(60.0);
    let n = sum.daily.len().max(1) as f32;
    let slot = plot.width() / n;
    let bar = (slot * 0.62).clamp(2.0, 18.0);
    for (i, secs) in sum.daily.iter().enumerate() {
        let x = plot.left() + slot * (i as f32 + 0.5);
        let h = (plot.height() * (*secs / max) as f32).max(2.0);
        let r = Rect::from_min_max(pos2(x - bar / 2.0, plot.bottom() - h), pos2(x + bar / 2.0, plot.bottom()));
        let today = i + 1 == sum.daily.len();
        let color = if *secs < 1.0 { theme::glass(0.10) } else if today { accent } else { theme::with_alpha(accent, 0.55) };
        ui.painter().rect_filled(r, (bar / 2.0).min(4.0), color);
    }
}

fn heading(ui: &mut Ui, title: &str) {
    ui.add_space(26.0);
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 22.0), Sense::hover());
    ui.painter().text(rect.left_center(), Align2::LEFT_CENTER, title, theme::bold(18.0), theme::text());
    ui.add_space(6.0);
}

/// True when tapped.
fn ranked_row(ui: &mut Ui, index: usize, thumb: Option<&str>, round: bool, title: &str, sub: &str, right: Option<&str>) -> bool {
    let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), 58.0), if round { Sense::hover() } else { Sense::click() });
    if response.hovered() && !round {
        ui.painter().rect_filled(rect, 10.0, theme::glass(0.05));
    }
    let rank = pos2(rect.left() + 12.0, rect.center().y);
    ui.painter().text(rank, Align2::CENTER_CENTER, (index + 1).to_string(), theme::bold(15.0), theme::text_dim());
    let art = Rect::from_center_size(pos2(rect.left() + 52.0, rect.center().y), vec2(46.0, 46.0));
    let radius = if round { 23.0 } else { 6.0 };
    match thumb {
        Some(url) => widgets::paint_remote(ui, url, art, radius, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), Color32::WHITE),
        None => {
            ui.painter().rect_filled(art, radius, theme::glass(0.10));
            widgets::icon_at(ui, art.center(), crate::theme::icon::MUSIC, 18.0, theme::text_dim());
        }
    }
    let right_w = right.map_or(0.0, |r| ui.painter().layout_no_wrap(r.to_owned(), theme::regular(12.5), Color32::PLACEHOLDER).size().x + 12.0);
    let text_left = art.right() + 12.0;
    let text_w = (rect.right() - right_w - text_left).max(40.0);
    widgets::text_at(ui, pos2(text_left, rect.center().y - 18.0), title, theme::semibold(14.5), theme::text(), text_w);
    widgets::text_at(ui, pos2(text_left, rect.center().y + 2.0), sub, theme::regular(12.5), theme::text_dim(), text_w);
    if let Some(r) = right {
        ui.painter().text(pos2(rect.right(), rect.center().y), Align2::RIGHT_CENTER, r, theme::regular(12.5), theme::text_dim());
    }
    widgets::named(response, title).clicked()
}

/// The summary as text, for the system's share sheet (Android) or the clipboard.
fn share_text(period: Period, sum: &Summary) -> String {
    let mut lines = vec![
        crate::tr!("stats-share-heading", period = period_label(period)),
        crate::tr!("stats-share-time", time = duration_label(sum.secs)),
    ];
    if let Some((name, ..)) = sum.top_artists.first() {
        lines.push(crate::tr!("stats-share-top-artist", name = name.as_str()));
    }
    if let Some(s) = sum.top_songs.first() {
        lines.push(crate::tr!("stats-share-top-song", title = s.meta.title.as_str(), artist = s.meta.artist.as_str()));
    }
    lines.join("\n")
}

fn share(app: &mut App, ctx: &egui::Context, sum: &Summary) {
    let text = share_text(app.stats_period, sum);
    #[cfg(target_os = "android")]
    {
        let _ = (app, ctx);
        crate::android::share_text(&text);
    }
    #[cfg(not(target_os = "android"))]
    {
        ctx.copy_text(text);
        app.toast(crate::tr!("stats-copied"));
    }
}

/// The Telegram community: the channel isn't open yet, so it says so.
pub(super) fn community_card(app: &mut App, ui: &mut Ui) {
    let accent = app.accent_color();
    let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 76.0), Sense::click());
    let resp = widgets::named(resp, crate::tr!("community-telegram"));
    let telegram = Color32::from_rgb(42, 171, 238);
    ui.painter().rect_filled(rect, CARD_RADIUS, theme::glass(if resp.hovered() { 0.10 } else { 0.07 }));
    let badge = Rect::from_center_size(pos2(rect.left() + 36.0, rect.center().y), vec2(40.0, 40.0));
    ui.painter().circle_filled(badge.center(), 20.0, telegram);
    super::vector::lucide(ui, icons::SEND, badge.center() + vec2(-1.0, 1.0), 20.0, Color32::WHITE);
    let left = badge.right() + 14.0;
    let soon = crate::tr!("community-soon");
    let soon_w = ui.painter().layout_no_wrap(soon.to_owned(), theme::semibold(12.0), Color32::PLACEHOLDER).size().x + 20.0;
    let text_w = rect.right() - soon_w - 16.0 - left;
    let t = widgets::text_at(ui, pos2(left, rect.top() + 15.0), crate::tr!("community-telegram"), theme::semibold(14.5), theme::text(), text_w - 50.0);
    beta_tag(ui, pos2(t.right() + 8.0, t.center().y), accent);
    widgets::text_at(ui, pos2(left, rect.top() + 38.0), crate::tr!("community-telegram-desc"), theme::regular(12.0), theme::text_dim(), text_w);
    let pill = Rect::from_min_size(pos2(rect.right() - 12.0 - soon_w, rect.center().y - 14.0), vec2(soon_w, 28.0));
    ui.painter().rect_filled(pill, 14.0, theme::glass(0.12));
    ui.painter().text(pill.center(), Align2::CENTER_CENTER, soon, theme::semibold(12.0), theme::text_dim());
    if resp.clicked() {
        app.toast(crate::tr!("community-soon-toast"));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_shared_summary_names_the_period_and_the_tops() {
        let sum = Summary {
            secs: 3700.0,
            top_artists: vec![("X".into(), 3000.0, 4, None)],
            top_songs: vec![crate::stats::Ranked {
                id: "x".into(),
                meta: crate::stats::Meta { title: "Song".into(), artist: "X".into(), ..Default::default() },
                secs: 3000.0,
                plays: 4,
            }],
            ..Default::default()
        };
        let text = share_text(Period::Week, &sum);
        assert!(text.contains("7"), "{text}");
        assert!(text.contains("1 h 01 min"), "{text}");
        assert!(text.contains("Song"), "{text}");
        assert_eq!(text.lines().count(), 4);
    }
}
