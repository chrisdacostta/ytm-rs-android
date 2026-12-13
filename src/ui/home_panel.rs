//! The phone's home panel, above YouTube's feed: a greeting, the song to pick up
//! again, this week's ranking and shortcuts into the library.

use egui::{Color32, Rect, Sense, Ui, pos2, vec2};

use super::{Action, App, LibTab, Page, widgets};
use crate::stats::Period;
use crate::theme::{self, icon};

const RADIUS: f32 = 14.0;
const GAP: f32 = 10.0;

pub(super) fn panel(app: &mut App, ui: &mut Ui) {
    let accent = app.accent_color();
    #[cfg(target_os = "android")]
    update_banner(ui, accent);
    greeting(app, ui);
    pick_up(app, ui, accent);
    ranking(app, ui, accent);
    friends(app, ui, accent);
    shortcuts(app, ui);
    ui.add_space(6.0);
}

/// A newer version of the app, when there is one: a tap downloads it here, showing how
/// far it got, then Android asks to install it over this one.
#[cfg(target_os = "android")]
fn update_banner(ui: &mut Ui, accent: Color32) {
    use crate::android::update::{self, Status};
    let ctx = ui.ctx().clone();
    update::check_once(move || ctx.request_repaint());
    let (found, title, sub, progress) = match update::status() {
        Status::None => return,
        Status::Available(a) => {
            let sub = crate::tr!("update-tap", version = a.version.as_str());
            (a, crate::tr!("update-available").to_owned(), sub, None)
        }
        Status::Downloading(a, p) => {
            let pct = (p * 100.0).round() as i64;
            (a, crate::tr!("update-downloading-pct", percent = pct), crate::tr!("update-keep-open").to_owned(), Some(p))
        }
        Status::Installing(a, _) => (a, crate::tr!("update-ready").to_owned(), crate::tr!("update-install-tap").to_owned(), Some(1.0)),
        Status::Failed(a, _) => (a, crate::tr!("update-failed").to_owned(), crate::tr!("update-retry").to_owned(), None),
    };
    // The sheet says all this while it's up; the banner is for after it's put away.
    if !super::update_sheet::hidden(ui.ctx()) {
        return;
    }
    let later = egui::Id::unique(("update-later", found.version.as_str()));
    if progress.is_none() && ui.ctx().data(|d| d.get_temp::<bool>(later)).unwrap_or(false) {
        return;
    }
    let progress = progress.map(|p| ui.ctx().animate_value_with_time(egui::Id::unique("update-progress"), p, 0.45));
    ui.add_space(4.0);
    let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), 68.0), Sense::click());
    let response = widgets::named(response, &title);
    ui.painter().rect_filled(rect, RADIUS, theme::with_alpha(accent, if response.hovered() { 0.30 } else { 0.22 }));
    let badge = pos2(rect.left() + 32.0, rect.center().y - 2.0);
    ui.painter().circle_filled(badge, 20.0, accent);
    widgets::icon_at(ui, badge, icon::DOWNLOAD, 18.0, theme::on_fill(accent));
    // "Later", on the right, hides it until the app opens again; not while downloading.
    let mut right = rect.right() - 12.0;
    let mut later_hit = None;
    if progress.is_none() {
        let font = theme::semibold(13.0);
        let w = ui.painter().layout_no_wrap(crate::tr!("update-later").to_owned(), font.clone(), Color32::PLACEHOLDER).size().x + 24.0;
        let r = Rect::from_min_max(pos2(rect.right() - w, rect.top()), rect.right_bottom());
        later_hit = Some(widgets::named(ui.interact(r, ui.scope_id().with("update-later"), Sense::click()), crate::tr!("update-later")));
        ui.painter().text(r.center(), egui::Align2::CENTER_CENTER, crate::tr!("update-later"), font, theme::text_dim());
        right = r.left();
    }
    let left = badge.x + 32.0;
    let w = (right - left).max(40.0);
    widgets::text_at(ui, pos2(left, rect.top() + 12.0), &title, theme::bold(15.0), theme::text(), w);
    widgets::text_at(ui, pos2(left, rect.top() + 33.0), &sub, theme::regular(12.5), theme::text_dim(), w);
    if let Some(p) = progress {
        let track = Rect::from_min_max(pos2(left, rect.bottom() - 11.0), pos2(rect.right() - 16.0, rect.bottom() - 7.0));
        ui.painter().rect_filled(track, 2.0, theme::glass(0.15));
        let done = Rect::from_min_max(track.min, pos2(track.left() + track.width() * p, track.max.y));
        ui.painter().rect_filled(done, 2.0, accent);
    }
    if later_hit.is_some_and(|r| r.clicked()) {
        ui.ctx().data_mut(|d| d.insert_temp(later, true));
    } else if response.clicked() {
        super::update_sheet::show(ui.ctx());
        if !matches!(update::status(), Status::Downloading(..) | Status::Installing(..)) {
            let ctx = ui.ctx().clone();
            update::start(move || ctx.request_repaint());
        }
    }
    ui.add_space(GAP);
}

fn greeting(app: &App, ui: &mut Ui) {
    let name = app.account_name.as_deref().filter(|_| app.logged_in)
        .and_then(|n| n.split_whitespace().next()).filter(|n| !n.is_empty());
    let text = match name {
        Some(name) => crate::tr!("home-hello-name", name = name),
        None => crate::tr!("home-hello").to_owned(),
    };
    ui.add_space(4.0);
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 34.0), Sense::hover());
    widgets::text_at(ui, rect.left_top(), &text, theme::bold(24.0), theme::text(), rect.width());
    ui.add_space(8.0);
}

/// The song playing or paused, with its play button.
fn pick_up(app: &mut App, ui: &mut Ui, accent: Color32) {
    let Some(track) = app.current() else { return };
    let title = track.title.clone();
    let artist = track.artists.first().map(|a| a.name.clone()).unwrap_or_default();
    let thumb = track.thumbs.iter().min_by_key(|t| t.width.abs_diff(120)).map(|t| t.url.clone());
    let playing = app.playing();

    let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), 76.0), Sense::click());
    let response = widgets::named(response, crate::tr!("home-pick-up"));
    ui.painter().rect_filled(rect, RADIUS, theme::glass(if response.hovered() { 0.10 } else { 0.07 }));
    let art = Rect::from_min_size(rect.left_top() + vec2(12.0, 12.0), vec2(52.0, 52.0));
    match &thumb {
        Some(url) => widgets::paint_remote(ui, url, art, 8.0, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), Color32::WHITE),
        None => {
            ui.painter().rect_filled(art, 8.0, theme::glass(0.10));
            widgets::icon_at(ui, art.center(), icon::MUSIC, 20.0, theme::text_dim());
        }
    }
    let button = Rect::from_center_size(pos2(rect.right() - 34.0, rect.center().y), vec2(40.0, 40.0));
    let glyph = widgets::accent_fill(ui.painter(), button, 20.0, accent, 0.0);
    widgets::icon_at(ui, button.center(), if playing { icon::PAUSE } else { icon::PLAY }, 18.0, glyph);
    let left = art.right() + 12.0;
    let w = (button.left() - 10.0 - left).max(40.0);
    widgets::text_at(ui, pos2(left, rect.top() + 13.0), crate::tr!("home-pick-up"), theme::semibold(11.5), accent, w);
    widgets::text_at(ui, pos2(left, rect.top() + 29.0), &title, theme::semibold(15.0), theme::text(), w);
    widgets::text_at(ui, pos2(left, rect.top() + 48.0), &artist, theme::regular(12.5), theme::text_dim(), w);
    if response.clicked() {
        app.actions.push(Action::TogglePlay);
    }
    ui.add_space(GAP);
}

/// This week in a line, and the way into My Ranking.
fn ranking(app: &mut App, ui: &mut Ui, accent: Color32) {
    let sum = app.stats.summary(Period::Week);
    let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), 64.0), Sense::click());
    let response = widgets::named(response, crate::tr!("stats-title"));
    ui.painter().rect_filled(rect, RADIUS, theme::with_alpha(accent, if response.hovered() { 0.20 } else { 0.14 }));
    let badge = pos2(rect.left() + 32.0, rect.center().y);
    ui.painter().circle_filled(badge, 20.0, theme::with_alpha(accent, 0.25));
    super::vector::lucide(ui, super::stats::icons::CHART, badge, 19.0, accent);

    let (line, sub) = if sum.secs >= 60.0 {
        let line = crate::tr!("home-ranking-week", time = crate::stats::duration_label(sum.secs));
        let plays = crate::tr!("stats-plays-count", count = i64::from(sum.plays));
        let sub = match sum.top_artists.first() {
            Some((artist, ..)) => format!("{plays} · {artist}"),
            None => plays,
        };
        (line, sub)
    } else {
        (crate::tr!("stats-title").to_owned(), crate::tr!("home-ranking-start").to_owned())
    };
    let chevron = pos2(rect.right() - 18.0, rect.center().y);
    widgets::icon_at(ui, chevron, icon::CHEVRON_RIGHT, 16.0, theme::text_dim());
    let left = badge.x + 32.0;
    let beta = super::stats::beta_tag(ui, pos2(chevron.x - 70.0, rect.center().y), accent);
    let w = (beta.left() - 8.0 - left).max(40.0);
    widgets::text_at(ui, pos2(left, rect.top() + 14.0), &line, theme::bold(15.0), theme::text(), w);
    widgets::text_at(ui, pos2(left, rect.top() + 35.0), &sub, theme::regular(12.5), theme::text_dim(), w);
    if response.clicked() {
        app.actions.push(Action::Go(Page::Stats));
    }
    ui.add_space(GAP);
}

/// The way into Friends (beta), with how many songs friends sent that are not seen yet.
fn friends(app: &mut App, ui: &mut Ui, accent: Color32) {
    if !app.social_view.loaded {
        app.social_view.loaded = true;
        app.social.refresh();
    }
    let (has_profile, unread) = {
        let s = app.social.state();
        (s.me.is_some(), s.me.as_ref().map_or(0, |m| m.unread))
    };
    let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), 64.0), Sense::click());
    let response = widgets::named(response, crate::tr!("social-title"));
    ui.painter().rect_filled(rect, RADIUS, theme::glass(if response.hovered() { 0.12 } else { 0.08 }));
    let badge = pos2(rect.left() + 32.0, rect.center().y);
    ui.painter().circle_filled(badge, 20.0, theme::with_alpha(accent, 0.25));
    widgets::icon_at(ui, badge, icon::USERS, 19.0, accent);
    let chevron = pos2(rect.right() - 18.0, rect.center().y);
    widgets::icon_at(ui, chevron, icon::CHEVRON_RIGHT, 16.0, theme::text_dim());
    let mut right = chevron.x - 16.0;
    if unread > 0 {
        let count = unread.min(99).to_string();
        let pill = Rect::from_center_size(pos2(right - 12.0, rect.center().y), vec2(24.0, 20.0));
        ui.painter().rect_filled(pill, 10.0, accent);
        ui.painter().text(pill.center(), egui::Align2::CENTER_CENTER, count, theme::bold(12.0), theme::on_fill(accent));
        right = pill.left() - 8.0;
    }
    let left = badge.x + 32.0;
    let sub = if has_profile { crate::tr!("home-friends-sub") } else { crate::tr!("home-friends-start") };
    let w = (right - left).max(40.0);
    widgets::text_at(ui, pos2(left, rect.top() + 14.0), crate::tr!("social-title"), theme::bold(15.0), theme::text(), w);
    widgets::text_at(ui, pos2(left, rect.top() + 35.0), sub, theme::regular(12.5), theme::text_dim(), w);
    if response.clicked() {
        app.actions.push(Action::Go(Page::Social));
    }
    ui.add_space(GAP);
}

/// Four tiles, two by two: liked songs, downloads, history and listening together.
fn shortcuts(app: &mut App, ui: &mut Ui) {
    let tiles = [
        (icon::HEART, LibTab::Songs.label(), Color32::from_rgb(0x5B, 0x3A, 0x8E), Page::Library(LibTab::Songs)),
        (icon::DOWNLOAD, LibTab::Downloads.label(), Color32::from_rgb(0x3A, 0x7A, 0x55), Page::Library(LibTab::Downloads)),
        (icon::HISTORY, LibTab::History.label(), Color32::from_rgb(0x2F, 0x5E, 0x7A), Page::Library(LibTab::History)),
        (icon::USERS, crate::tr!("nav-together"), Color32::from_rgb(0x8E, 0x3A, 0x3A), Page::Jam),
    ];
    let width = ui.available_width();
    let each = (width - 8.0) / 2.0;
    let (area, _) = ui.allocate_exact_size(vec2(width, 52.0 * 2.0 + 8.0), Sense::hover());
    for (i, (glyph, label, color, page)) in tiles.into_iter().enumerate() {
        let (col, row) = ((i % 2) as f32, (i / 2) as f32);
        let rect = Rect::from_min_size(area.left_top() + vec2(col * (each + 8.0), row * 60.0), vec2(each, 52.0));
        let response = widgets::named(ui.interact(rect, ui.scope_id().with(("home-shortcut", i)), Sense::click()), label);
        ui.painter().rect_filled(rect, 10.0, theme::glass(if response.hovered() { 0.12 } else { 0.08 }));
        let square = Rect::from_min_size(rect.left_top(), vec2(52.0, 52.0));
        ui.painter().rect_filled(square, egui::CornerRadius { nw: 10, sw: 10, ne: 0, se: 0 }, color);
        widgets::icon_at(ui, square.center(), glyph, 20.0, Color32::WHITE);
        widgets::text_at(ui, pos2(square.right() + 10.0, rect.center().y - 9.0), label, theme::semibold(13.5), theme::text(), rect.right() - square.right() - 16.0);
        if response.clicked() {
            app.actions.push(Action::Go(page));
        }
    }
}
