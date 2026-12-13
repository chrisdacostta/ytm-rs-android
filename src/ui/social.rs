//! The Friends page (beta, phone): the feed of what people followed played and shared,
//! messages sent to you, and your profile with the people you follow. Plus the sheet that
//! sends a song, playlist or album to a friend or shares it to the feed.

use egui::{Align2, Color32, Rect, Sense, Ui, pos2, vec2};

use super::{Action, App, Page, widgets};
use crate::model::{Link, Thumb, Track};
use crate::social::{Item, Person};
use crate::theme::{self, icon};

const RADIUS: f32 = 14.0;

/// Lucide 0.460's outlines (ISC), drawn with `super::vector::lucide`.
mod icons {
    pub const REFRESH: &str = "M21 12a9 9 0 1 1-9-9c2.52 0 4.93 1 6.74 2.74L21 8M21 3v5h-5";
    pub const CAMERA: &str = "M14.5 4h-5L7 7H4a2 2 0 0 0-2 2v9a2 2 0 0 0 2 2h16a2 2 0 0 0 2-2V9a2 2 0 0 0-2-2h-3l-2.5-3zM9 13a3 3 0 1 0 6 0a3 3 0 1 0-6 0";
    pub const PHONE: &str = "M7 2h10a2 2 0 0 1 2 2v16a2 2 0 0 1-2 2H7a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2zM12 18h.01";
    pub const TV: &str = "M4 7h16a2 2 0 0 1 2 2v11a2 2 0 0 1-2 2H4a2 2 0 0 1-2-2V9a2 2 0 0 1 2-2zM17 2l-5 5-5-5";
    pub const COMPUTER: &str = "M4 3h16a2 2 0 0 1 2 2v10a2 2 0 0 1-2 2H4a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2zM8 21h8M12 17v4";
    pub const X: &str = "M18 6 6 18M6 6l12 12";
}

#[derive(Clone, Copy, Default, PartialEq)]
pub(super) enum Tab {
    #[default]
    Feed,
    Inbox,
    Profile,
}

/// What the page keeps between frames: the tab and what's typed.
#[derive(Default)]
pub(super) struct View {
    pub tab: Tab,
    handle: String,
    name: String,
    query: String,
    searched: String,
    note: String,
    /// The code typed to let a new device in.
    code: String,
    /// Someone's profile page is open (their id).
    person: Option<String>,
    pub loaded: bool,
    /// The post whose reaction picker is open.
    pub picker: Option<i64>,
    /// The comment a reply answers, and who wrote it.
    pub reply_to: Option<(i64, String)>,
    /// The comment being written.
    pub comment: String,
    /// What's being reported, while the reasons show.
    pub report: Option<Reporting>,
    /// Block was pressed once for this person, at this time: a second press blocks.
    pub block_armed: Option<(String, f64)>,
    /// A reaction being written at a second of the playing song.
    pub mark: Option<super::moments::Draft>,
}

/// Someone, or one of their posts or comments, about to be reported.
#[derive(Clone)]
pub(super) struct Reporting {
    pub person: Person,
    pub post: Option<i64>,
    pub comment: Option<i64>,
}

/// Open someone's profile page in Friends.
pub(super) fn open_person(app: &mut App, id: &str) {
    app.social_view.person = Some(id.to_owned());
    app.social_view.report = None;
    app.social.open_profile(id);
    if app.page != Page::Social {
        app.actions.push(Action::Go(Page::Social));
    }
}

/// Lay `add` out in a column at most `max` wide, centered, so a wide window or a TV
/// doesn't stretch rows across the screen.
pub(super) fn centered(ui: &mut Ui, max: f32, add: impl FnOnce(&mut Ui)) {
    let full = ui.available_width();
    if full <= max + 48.0 {
        add(ui);
        return;
    }
    let pad = ((full - max) / 2.0).floor();
    ui.horizontal_top(|ui| {
        ui.add_space(pad);
        ui.vertical(|ui| {
            ui.set_width(max);
            add(ui);
        });
    });
}

/// Wide enough for the feed beside the friends' ranking (a computer or a TV).
const TWO_COLUMNS: f32 = 1040.0;
const SIDE: f32 = 320.0;

pub(super) fn page(app: &mut App, ui: &mut Ui) {
    let wide = ui.available_width() >= TWO_COLUMNS;
    let signed_in = app.social.state().me.is_some();
    if wide && signed_in && app.social_view.person.is_none() {
        // The page beside the week's ranking and people to follow.
        let main = (ui.available_width() - SIDE - 32.0).min(720.0);
        let pad = ((ui.available_width() - main - SIDE - 32.0) / 2.0).max(0.0).floor();
        ui.horizontal_top(|ui| {
            ui.add_space(pad);
            ui.vertical(|ui| {
                ui.set_width(main);
                page_column(app, ui);
            });
            ui.add_space(32.0);
            ui.vertical(|ui| {
                ui.set_width(SIDE);
                side(app, ui);
            });
        });
    } else {
        centered(ui, 720.0, |ui| page_column(app, ui));
    }
}

/// Beside the page on a wide screen: this week's ranking and people to follow.
fn side(app: &mut App, ui: &mut Ui) {
    let accent = app.accent_color();
    ui.add_space(52.0);
    let (_, board) = app.social.ranking(7);
    let frame = egui::Frame::new().fill(theme::glass(0.05)).corner_radius(RADIUS).inner_margin(egui::Margin::same(14));
    frame.show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.label(egui::RichText::new(crate::tr!("social-side-ranking")).font(theme::bold(16.0)).color(theme::text()));
        ui.add_space(6.0);
        match &board {
            None => {
                widgets::note(ui, crate::tr!("social-loading"), theme::regular(13.0), theme::text_dim());
            }
            Some(rows) => {
                for (i, row) in rows.iter().take(6).enumerate() {
                    if standing_row(ui, i, row, accent) && !row.me {
                        open_person(app, &row.person.id);
                    }
                }
                ui.add_space(4.0);
                if ui.add(egui::Button::new(egui::RichText::new(crate::tr!("social-see-ranking")).color(accent)).frame(false)).clicked() {
                    app.actions.push(Action::Go(Page::Stats));
                }
            }
        }
    });
    let suggestions = app.social.state().suggestions.clone();
    if !suggestions.is_empty() {
        ui.add_space(16.0);
        frame.show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(egui::RichText::new(crate::tr!("social-suggestions")).font(theme::bold(16.0)).color(theme::text()));
            ui.add_space(6.0);
            for p in suggestions.iter().take(5) {
                person_row(app, ui, p, accent);
            }
        });
    }
}

/// One line of the friends' ranking: place, picture, name, their top song, time. True when tapped.
pub(super) fn standing_row(ui: &mut Ui, index: usize, row: &crate::social::Standing, accent: Color32) -> bool {
    let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), 56.0), Sense::click());
    let response = widgets::named(response, &row.person.name);
    if row.me {
        ui.painter().rect_filled(rect, 12.0, theme::with_alpha(accent, 0.14));
    } else if response.hovered() {
        ui.painter().rect_filled(rect, 12.0, theme::glass(0.06));
    }
    let place = pos2(rect.left() + 16.0, rect.center().y);
    let color = if index < 3 { accent } else { theme::text_dim() };
    ui.painter().text(place, Align2::CENTER_CENTER, (index + 1).to_string(), theme::bold(15.0), color);
    avatar(ui, &row.person, Rect::from_center_size(pos2(rect.left() + 52.0, rect.center().y), vec2(38.0, 38.0)));
    let time = crate::stats::duration_label(row.secs);
    let time_w = ui.painter().layout_no_wrap(time.clone(), theme::semibold(13.0), Color32::PLACEHOLDER).size().x;
    let left = rect.left() + 80.0;
    let w = (rect.right() - 12.0 - time_w - 10.0 - left).max(30.0);
    let name = if row.me { format!("{} · {}", row.person.name, crate::tr!("social-you")) } else { row.person.name.clone() };
    widgets::text_at(ui, pos2(left, rect.center().y - 17.0), &name, theme::semibold(14.0), theme::text(), w);
    let sub = row.top.as_deref().map_or_else(|| crate::tr!("social-no-plays").to_owned(), |t| format!("♪ {t}"));
    widgets::text_at(ui, pos2(left, rect.center().y + 2.0), &sub, theme::regular(12.0), theme::text_dim(), w);
    ui.painter().text(pos2(rect.right() - 12.0, rect.center().y), Align2::RIGHT_CENTER, time, theme::semibold(13.0), theme::text());
    response.clicked()
}

fn page_column(app: &mut App, ui: &mut Ui) {
    let accent = app.accent_color();
    if !app.social_view.loaded {
        app.social_view.loaded = true;
        app.social.refresh();
    }
    let (me, checked, busy, error) = {
        let s = app.social.state();
        (s.me.clone(), s.checked, s.busy, s.error.clone())
    };
    let (done, url) = {
        let mut s = app.social.state();
        (s.done.take(), s.open_url.take())
    };
    if let Some(d) = done {
        app.toast(d);
    }
    if let Some(url) = url {
        ui.ctx().open_url(egui::OpenUrl::new_tab(url));
    }

    // Title, beta tag and the refresh button.
    let (head, _) = ui.allocate_exact_size(vec2(ui.available_width(), 44.0), Sense::hover());
    let title = ui.painter().text(head.left_center(), Align2::LEFT_CENTER, crate::tr!("social-title"), theme::bold(24.0), theme::text());
    super::stats::beta_tag(ui, pos2(title.right() + 10.0, head.center().y), accent);
    let refresh = Rect::from_center_size(pos2(head.right() - 20.0, head.center().y), vec2(40.0, 40.0));
    super::vector::lucide(ui, icons::REFRESH, refresh.center(), 19.0, if busy > 0 { theme::text_dim() } else { theme::text() });
    if widgets::named(ui.interact(refresh, ui.scope_id().with("social-refresh"), Sense::click()), crate::tr!("social-refresh")).clicked() {
        app.social.refresh();
    }
    if let Some(e) = &error {
        ui.add_space(4.0);
        widgets::note(ui, e, theme::regular(13.0), theme::text_dim());
    }
    ui.add_space(8.0);

    if !checked {
        ui.add_space(30.0);
        ui.vertical_centered(|ui| ui.label(egui::RichText::new(crate::tr!("social-loading")).color(theme::text_dim())));
        return;
    }
    let Some(me) = me else {
        sign_up(app, ui, accent);
        return;
    };
    if app.social.state().thread.is_some() {
        super::social_talk::thread(app, ui, accent);
        return;
    }
    if app.social_view.person.is_some() {
        person_page(app, ui, accent);
        return;
    }

    tabs(app, ui, me.unread);
    ui.add_space(12.0);
    match app.social_view.tab {
        Tab::Feed => feed(app, ui, accent),
        Tab::Inbox => inbox(app, ui),
        Tab::Profile => profile(app, ui, &me, accent),
    }
}

/// Someone's profile: who they are, follow, and what they played this week.
fn person_page(app: &mut App, ui: &mut Ui, accent: Color32) {
    if ui.add(egui::Button::new(egui::RichText::new(format!("‹ {}", crate::tr!("social-back"))).font(theme::semibold(14.0)).color(theme::text())).frame(false)).clicked() {
        app.social_view.person = None;
        return;
    }
    ui.add_space(8.0);
    let profile = app.social.state().profile.clone();
    let Some(p) = profile.filter(|p| Some(&p.person.id) == app.social_view.person.as_ref()) else {
        widgets::note(ui, crate::tr!("social-loading"), theme::regular(14.0), theme::text_dim());
        return;
    };
    let (top, _) = ui.allocate_exact_size(vec2(ui.available_width(), 96.0), Sense::hover());
    avatar(ui, &p.person, Rect::from_min_size(top.left_top() + vec2(0.0, 6.0), vec2(84.0, 84.0)));
    let left = top.left() + 100.0;
    let w = top.right() - left;
    widgets::text_at(ui, pos2(left, top.top() + 14.0), &p.person.name, theme::bold(20.0), theme::text(), w);
    let handle = if p.follows_you { format!("@{} · {}", p.person.handle, crate::tr!("social-follows-you")) } else { format!("@{}", p.person.handle) };
    widgets::text_at(ui, pos2(left, top.top() + 40.0), &handle, theme::regular(14.0), theme::text_dim(), w);
    let counts = crate::tr!("social-counts", followers = p.followers, following = p.following_count);
    widgets::text_at(ui, pos2(left, top.top() + 62.0), &counts, theme::semibold(13.0), theme::text(), w);
    ui.add_space(10.0);
    let label = if p.person.following { crate::tr!("social-following-button") } else { crate::tr!("social-follow") };
    if p.blocked {
        widgets::note(ui, &crate::tr!("social-you-blocked", name = p.person.name.clone()), theme::regular(14.0), theme::text_dim());
        ui.add_space(6.0);
        super::social_talk::guard(app, ui, &p.person, true);
        return;
    }
    let clicked = if p.person.following { soft_button(ui, label) } else { big_button(ui, label, accent, true) };
    if clicked {
        app.social.follow(&p.person, !p.person.following);
    }
    ui.add_space(4.0);
    super::social_talk::guard(app, ui, &p.person, false);
    super::social_talk::report_box(app, ui);
    let Some(week) = p.week.filter(|_| p.shows) else {
        empty(ui, crate::tr!("social-private"));
        return;
    };
    heading(ui, crate::tr!("social-their-week"));
    let summary = crate::tr!("social-week-line", time = crate::stats::duration_label(week.secs), plays = week.plays);
    widgets::note(ui, &summary, theme::regular(14.0), theme::text_dim());
    ui.add_space(6.0);
    for s in week.top_songs.iter().take(5) {
        let item = Item { target_kind: "song".into(), target_id: s.id.clone(), title: s.title.clone(), subtitle: s.artist.clone(), thumb: s.thumb.clone(), note: None };
        if item_card(ui, &item) {
            open(app, &item);
        }
        ui.add_space(8.0);
    }
    let posts = p.posts.unwrap_or_default();
    if !posts.is_empty() {
        heading(ui, crate::tr!("social-their-posts"));
        for post in posts {
            let verb = if post.kind == "share" { crate::tr!("social-shared-verb") } else { crate::tr!("social-listened-verb") };
            let line = format!("{} · {}", verb, ago(post.at));
            widgets::note(ui, &line, theme::regular(12.5), theme::text_dim());
            ui.add_space(4.0);
            if item_card(ui, &post.item) {
                open(app, &post.item);
            }
            super::social_talk::bar(app, ui, &post.post(&p.person), true);
            ui.add_space(12.0);
        }
    }
}

fn tabs(app: &mut App, ui: &mut Ui, unread: i64) {
    let labels = [
        (Tab::Feed, crate::tr!("social-tab-feed").to_owned()),
        (Tab::Inbox, if unread > 0 { format!("{} · {unread}", crate::tr!("social-tab-inbox")) } else { crate::tr!("social-tab-inbox").to_owned() }),
        (Tab::Profile, crate::tr!("social-tab-profile").to_owned()),
    ];
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 8.0;
        for (tab, label) in labels {
            let on = app.social_view.tab == tab;
            let font = theme::semibold(13.5);
            let w = ui.painter().layout_no_wrap(label.clone(), font.clone(), Color32::PLACEHOLDER).size().x + 28.0;
            let (rect, response) = ui.allocate_exact_size(vec2(w, 36.0), Sense::click());
            let (fill, ink) = if on { (theme::text(), theme::on_text()) } else { (theme::glass(0.10), theme::text()) };
            ui.painter().rect_filled(rect, 18.0, fill);
            ui.painter().text(rect.center(), Align2::CENTER_CENTER, &label, font, ink);
            if widgets::named(response, &label).clicked() && !on {
                app.social_view.tab = tab;
                match tab {
                    Tab::Feed => app.social.load_feed(),
                    Tab::Inbox => app.social.load_inbox(),
                    Tab::Profile => app.social.load_following(),
                }
            }
        }
    });
}

fn sign_up(app: &mut App, ui: &mut Ui, accent: Color32) {
    let joining = app.social.state().joining.clone();
    use crate::social::Joining;
    match joining {
        Some(Joining::Code { code, expired }) => return show_code(app, ui, accent, &code, expired),
        Some(Joining::Google) => {
            widgets::note(ui, crate::tr!("social-google-waiting"), theme::regular(14.5), theme::text_dim());
            ui.add_space(16.0);
            if soft_button(ui, crate::tr!("social-cancel")) {
                app.social.stop_joining();
            }
            return;
        }
        Some(Joining::GoogleNew) => {
            widgets::note(ui, crate::tr!("social-google-new"), theme::semibold(14.5), theme::text());
            ui.add_space(12.0);
        }
        None => {}
    }
    widgets::note(ui, crate::tr!("social-intro"), theme::regular(14.5), theme::text_dim());
    ui.add_space(16.0);
    field(ui, crate::tr!("social-handle"), &mut app.social_view.handle, "@");
    ui.add_space(10.0);
    field(ui, crate::tr!("social-name"), &mut app.social_view.name, "");
    ui.add_space(6.0);
    widgets::note(ui, crate::tr!("social-handle-rules"), theme::regular(12.5), theme::text_dim());
    ui.add_space(16.0);
    let handle = app.social_view.handle.trim().trim_start_matches('@').to_lowercase();
    let ok = handle.len() >= 3 && !app.social_view.name.trim().is_empty();
    if big_button(ui, crate::tr!("social-create"), accent, ok) {
        let name = app.social_view.name.clone();
        app.social.register(&handle, &name);
    }
    ui.add_space(12.0);
    widgets::note(ui, crate::tr!("social-privacy-note"), theme::regular(12.5), theme::text_dim());

    // A profile made on another device comes here with a code, or with Google.
    heading(ui, crate::tr!("social-have-profile"));
    widgets::note(ui, crate::tr!("social-have-profile-desc"), theme::regular(13.5), theme::text_dim());
    ui.add_space(12.0);
    if soft_button(ui, crate::tr!("social-use-code")) {
        app.social.join_with_code();
    }
    ui.add_space(8.0);
    if soft_button(ui, crate::tr!("social-google")) {
        app.social.google();
    }
}

/// On a new device: the code to type on one that's already in, big enough to read
/// across a room.
fn show_code(app: &mut App, ui: &mut Ui, accent: Color32, code: &str, expired: bool) {
    heading(ui, crate::tr!("social-use-code"));
    widgets::note(ui, crate::tr!("social-code-how"), theme::regular(14.5), theme::text_dim());
    ui.add_space(18.0);
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 96.0), Sense::hover());
    ui.painter().rect_filled(rect, RADIUS, theme::glass(0.07));
    let spaced = format!("{} {}", &code[..3.min(code.len())], &code[3.min(code.len())..]);
    let ink = if expired { theme::text_faint() } else { theme::text() };
    ui.painter().text(rect.center(), Align2::CENTER_CENTER, spaced, theme::bold(48.0), ink);
    ui.add_space(12.0);
    let status = if expired { crate::tr!("social-code-expired") } else { crate::tr!("social-code-waiting") };
    widgets::note(ui, status, theme::regular(13.5), theme::text_dim());
    ui.add_space(16.0);
    if expired && big_button(ui, crate::tr!("social-code-new"), accent, true) {
        app.social.join_with_code();
    }
    ui.add_space(8.0);
    if soft_button(ui, crate::tr!("social-cancel")) {
        app.social.stop_joining();
    }
}

/// Profile › Devices: where the profile is, a code to let one more in, and Google.
fn devices(app: &mut App, ui: &mut Ui, me: &crate::social::Me, accent: Color32) {
    heading(ui, crate::tr!("social-devices"));
    let list = app.social.state().devices.clone();
    for d in &list {
        let (row, _) = ui.allocate_exact_size(vec2(ui.available_width(), 56.0), Sense::hover());
        let glyph = match d.platform.as_str() {
            "tv" => icons::TV,
            "computer" => icons::COMPUTER,
            _ => icons::PHONE,
        };
        let disc = pos2(row.left() + 20.0, row.center().y);
        ui.painter().circle_filled(disc, 20.0, theme::glass(0.08));
        super::vector::lucide(ui, glyph, disc, 18.0, theme::text());
        let left = row.left() + 52.0;
        let w = row.width() - 52.0 - 48.0;
        let name = if d.name.is_empty() { crate::tr!("social-device-unnamed") } else { d.name.as_str() };
        widgets::text_at(ui, pos2(left, row.center().y - 18.0), name, theme::semibold(14.5), theme::text(), w);
        let sub = if d.this { crate::tr!("social-device-this").to_owned() } else { crate::tr!("social-device-seen", when = ago(d.seen)) };
        widgets::text_at(ui, pos2(left, row.center().y + 2.0), &sub, theme::regular(12.5), if d.this { accent } else { theme::text_dim() }, w);
        if !d.this {
            let x = Rect::from_center_size(pos2(row.right() - 20.0, row.center().y), vec2(40.0, 40.0));
            super::vector::lucide(ui, icons::X, x.center(), 18.0, theme::text_dim());
            let label = crate::tr!("social-device-remove", name = name);
            if widgets::named(ui.interact(x, ui.scope_id().with(("device-remove", &d.id)), Sense::click()), &label).clicked() {
                app.social.remove_device(&d.id);
            }
        }
    }
    ui.add_space(10.0);
    widgets::note(ui, crate::tr!("social-add-device"), theme::regular(13.5), theme::text_dim());
    ui.add_space(8.0);
    field(ui, crate::tr!("social-code-hint"), &mut app.social_view.code, "");
    let digits: String = app.social_view.code.chars().filter(char::is_ascii_digit).collect();
    ui.add_space(8.0);
    if big_button(ui, crate::tr!("social-code-connect"), accent, digits.len() == 6) {
        app.social.approve(&digits);
        app.social_view.code.clear();
    }

    ui.add_space(18.0);
    if me.google {
        super::pages::setting_row(ui, crate::tr!("social-google-on"), Some(crate::tr!("social-google-on-desc")), |ui| {
            if ui.add(egui::Button::new(egui::RichText::new(crate::tr!("social-google-off")).color(theme::text_dim())).frame(false)).clicked() {
                app.social.forget_google();
            }
        });
    } else {
        if soft_button(ui, crate::tr!("social-google-connect")) {
            app.social.google();
        }
        ui.add_space(6.0);
        widgets::note(ui, crate::tr!("social-google-connect-desc"), theme::regular(12.5), theme::text_dim());
    }
}

fn feed(app: &mut App, ui: &mut Ui, accent: Color32) {
    super::moments::card(app, ui, accent);
    let posts = app.social.state().feed.clone();
    if posts.is_empty() {
        empty(ui, crate::tr!("social-feed-empty"));
        if big_button(ui, crate::tr!("social-find-people"), accent, true) {
            app.social_view.tab = Tab::Profile;
        }
        return;
    }
    for post in posts {
        let verb = if post.kind == "share" { crate::tr!("social-shared-verb") } else { crate::tr!("social-listened-verb") };
        if author_line(ui, &post.author, verb, post.at) {
            open_person(app, &post.author.id);
        }
        if item_card(ui, &post.item) {
            open(app, &post.item);
        }
        ui.add_space(2.0);
        super::social_talk::bar(app, ui, &post, true);
        ui.add_space(16.0);
    }
}

fn inbox(app: &mut App, ui: &mut Ui) {
    let messages = app.social.state().inbox.clone();
    if messages.is_empty() {
        empty(ui, crate::tr!("social-inbox-empty"));
        return;
    }
    for m in messages {
        let top = ui.cursor().min;
        if author_line(ui, &m.from, crate::tr!("social-sent-you"), m.at) {
            open_person(app, &m.from.id);
        }
        // A dot on what arrived since the inbox was last opened.
        if m.unread {
            ui.painter().circle_filled(pos2(ui.max_rect().right() - 8.0, top.y + 16.0), 4.0, app.accent_color());
        }
        if item_card(ui, &m.item) {
            open(app, &m.item);
        }
        ui.add_space(14.0);
    }
}

fn profile(app: &mut App, ui: &mut Ui, me: &crate::social::Me, accent: Color32) {
    // Picture (a tap changes it), name, @handle and the counts.
    let (top, _) = ui.allocate_exact_size(vec2(ui.available_width(), 96.0), Sense::hover());
    let pic = Rect::from_min_size(top.left_top() + vec2(0.0, 6.0), vec2(84.0, 84.0));
    avatar(ui, &me.person(), pic);
    let edit = pos2(pic.right() - 12.0, pic.bottom() - 12.0);
    ui.painter().circle_filled(edit, 13.0, accent);
    super::vector::lucide(ui, icons::CAMERA, edit, 13.0, theme::on_fill(accent));
    if widgets::named(ui.interact(pic, ui.scope_id().with("social-photo"), Sense::click()), crate::tr!("social-photo")).clicked() {
        let social = app.social.clone();
        std::thread::spawn(move || {
            #[cfg(target_os = "android")]
            let picked = crate::android::pick_image();
            #[cfg(not(target_os = "android"))]
            let picked = rfd::FileDialog::new().set_title(crate::tr!("social-photo")).add_filter("Images", &["jpg", "jpeg", "png", "webp"]).pick_file();
            if let Some(path) = picked {
                social.set_avatar(path);
            }
        });
    }
    let left = pic.right() + 16.0;
    let w = top.right() - left;
    widgets::text_at(ui, pos2(left, top.top() + 14.0), &me.name, theme::bold(20.0), theme::text(), w);
    widgets::text_at(ui, pos2(left, top.top() + 40.0), &format!("@{}", me.handle), theme::regular(14.0), theme::text_dim(), w);
    let counts = crate::tr!("social-counts", followers = me.followers, following = me.following);
    widgets::text_at(ui, pos2(left, top.top() + 62.0), &counts, theme::semibold(13.0), theme::text(), w);
    ui.add_space(12.0);

    // Privacy.
    super::pages::setting_row(ui, crate::tr!("social-show-listening"), Some(crate::tr!("social-show-listening-desc")), |ui| {
        let mut on = me.show_listening;
        if super::pages::toggle(ui, &mut on, crate::tr!("social-show-listening")).changed() {
            app.social.update(None, Some(on), None);
        }
    });
    super::pages::setting_row(ui, crate::tr!("social-searchable"), Some(crate::tr!("social-searchable-desc")), |ui| {
        let mut on = me.searchable;
        if super::pages::toggle(ui, &mut on, crate::tr!("social-searchable")).changed() {
            app.social.update(None, None, Some(on));
        }
    });
    ui.add_space(4.0);
    devices(app, ui, me, accent);
    ui.add_space(14.0);

    // Find people.
    heading(ui, crate::tr!("social-find-people"));
    field(ui, crate::tr!("social-search-hint"), &mut app.social_view.query, "");
    if app.social_view.query != app.social_view.searched {
        app.social_view.searched = app.social_view.query.clone();
        app.social.search(&app.social_view.query);
    }
    let (results, following) = {
        let s = app.social.state();
        (s.search.clone(), s.following.clone())
    };
    ui.add_space(6.0);
    for p in &results {
        person_row(app, ui, p, accent);
    }
    if !following.is_empty() {
        heading(ui, crate::tr!("social-following"));
        for p in &following {
            person_row(app, ui, p, accent);
        }
    }
    let (followers, suggestions) = {
        let s = app.social.state();
        (s.followers.clone(), s.suggestions.clone())
    };
    if !followers.is_empty() {
        heading(ui, crate::tr!("social-followers"));
        for p in &followers {
            person_row(app, ui, p, accent);
        }
    }
    if !suggestions.is_empty() && ui.available_width() < TWO_COLUMNS {
        heading(ui, crate::tr!("social-suggestions"));
        for p in &suggestions {
            person_row(app, ui, p, accent);
        }
    }
    let blocked = app.social.state().blocked.clone();
    if !blocked.is_empty() {
        heading(ui, crate::tr!("social-blocked"));
        for p in &blocked {
            blocked_row(app, ui, p);
        }
    }
    ui.add_space(24.0);
    if ui.add(egui::Button::new(egui::RichText::new(crate::tr!("social-delete")).color(theme::text_dim())).frame(false)).clicked() {
        app.social.delete();
    }
}

fn person_row(app: &mut App, ui: &mut Ui, p: &Person, accent: Color32) {
    let (row, _) = ui.allocate_exact_size(vec2(ui.available_width(), 58.0), Sense::hover());
    avatar(ui, p, Rect::from_center_size(pos2(row.left() + 22.0, row.center().y), vec2(44.0, 44.0)));
    let label = if p.following { crate::tr!("social-following-button") } else { crate::tr!("social-follow") };
    let font = theme::semibold(13.0);
    let bw = ui.painter().layout_no_wrap(label.to_owned(), font.clone(), Color32::PLACEHOLDER).size().x + 28.0;
    let button = Rect::from_center_size(pos2(row.right() - bw / 2.0, row.center().y), vec2(bw, 34.0));
    let (fill, ink) = if p.following { (theme::glass(0.10), theme::text()) } else { (accent, theme::on_fill(accent)) };
    ui.painter().rect_filled(button, 17.0, fill);
    ui.painter().text(button.center(), Align2::CENTER_CENTER, label, font, ink);
    let left = row.left() + 56.0;
    let w = button.left() - 10.0 - left;
    widgets::text_at(ui, pos2(left, row.center().y - 18.0), &p.name, theme::semibold(14.5), theme::text(), w);
    widgets::text_at(ui, pos2(left, row.center().y + 2.0), &format!("@{}", p.handle), theme::regular(12.5), theme::text_dim(), w);
    if widgets::named(ui.interact(button, ui.scope_id().with(("follow", &p.id)), Sense::click()), label).clicked() {
        app.social.follow(p, !p.following);
    }
    let card = Rect::from_min_max(row.min, pos2(button.left() - 6.0, row.max.y));
    if widgets::named(ui.interact(card, ui.scope_id().with(("person", &p.id)), Sense::click()), &p.name).clicked() {
        open_person(app, &p.id);
    }
}

/// Someone I blocked, with Unblock.
fn blocked_row(app: &mut App, ui: &mut Ui, p: &Person) {
    let (row, _) = ui.allocate_exact_size(vec2(ui.available_width(), 52.0), Sense::hover());
    avatar(ui, p, Rect::from_center_size(pos2(row.left() + 20.0, row.center().y), vec2(40.0, 40.0)));
    let label = crate::tr!("social-unblock");
    let font = theme::semibold(13.0);
    let bw = ui.painter().layout_no_wrap(label.to_owned(), font.clone(), Color32::PLACEHOLDER).size().x + 28.0;
    let button = Rect::from_center_size(pos2(row.right() - bw / 2.0, row.center().y), vec2(bw, 34.0));
    let resp = widgets::named(ui.interact(button, ui.scope_id().with(("unblock", &p.id)), Sense::click()), label);
    ui.painter().rect_filled(button, 17.0, theme::glass(if resp.hovered() || resp.has_focus() { 0.16 } else { 0.10 }));
    ui.painter().text(button.center(), Align2::CENTER_CENTER, label, font, theme::text());
    let left = row.left() + 52.0;
    widgets::text_at(ui, pos2(left, row.center().y - 9.0), &format!("{} · @{}", p.name, p.handle), theme::semibold(14.0), theme::text(), button.left() - 10.0 - left);
    if resp.clicked() {
        app.social.block(p, false);
    }
}

/// "Name played · 5 min" over a post or message. True when tapped.
pub(super) fn author_line(ui: &mut Ui, p: &Person, verb: &str, at: i64) -> bool {
    let (row, response) = ui.allocate_exact_size(vec2(ui.available_width(), 40.0), Sense::click());
    avatar(ui, p, Rect::from_center_size(pos2(row.left() + 16.0, row.center().y), vec2(32.0, 32.0)));
    let line = format!("{} {verb} · {}", p.name, ago(at));
    widgets::text_at(ui, pos2(row.left() + 42.0, row.center().y - 9.0), &line, theme::semibold(13.5), theme::text(), row.width() - 42.0);
    widgets::named(response, &p.name).clicked()
}

/// The song, playlist or album, with the note sent along. True when tapped.
pub(super) fn item_card(ui: &mut Ui, item: &Item) -> bool {
    let note_h = if item.note.is_some() { 26.0 } else { 0.0 };
    let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), 72.0 + note_h), Sense::click());
    let response = widgets::named(response, &item.title);
    ui.painter().rect_filled(rect, RADIUS, theme::glass(if response.hovered() { 0.10 } else { 0.07 }));
    let art = Rect::from_min_size(rect.left_top() + vec2(10.0, 10.0), vec2(52.0, 52.0));
    match &item.thumb {
        Some(url) => widgets::paint_remote(ui, url, art, 8.0, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), Color32::WHITE),
        None => {
            ui.painter().rect_filled(art, 8.0, theme::glass(0.10));
            widgets::icon_at(ui, art.center(), icon::MUSIC, 20.0, theme::text_dim());
        }
    }
    let left = art.right() + 12.0;
    let w = rect.right() - 48.0 - left;
    let kind = match item.target_kind.as_str() {
        "playlist" => crate::tr!("social-kind-playlist"),
        "album" => crate::tr!("social-kind-album"),
        _ => crate::tr!("social-kind-song"),
    };
    widgets::text_at(ui, pos2(left, rect.top() + 16.0), &item.title, theme::semibold(15.0), theme::text(), w);
    widgets::text_at(ui, pos2(left, rect.top() + 38.0), &format!("{kind} · {}", item.subtitle), theme::regular(12.5), theme::text_dim(), w);
    widgets::icon_at(ui, pos2(rect.right() - 26.0, rect.top() + 36.0), icon::PLAY, 18.0, theme::text());
    if let Some(note) = &item.note {
        widgets::text_at(ui, pos2(rect.left() + 12.0, rect.top() + 74.0), &format!("“{note}”"), theme::regular(13.5), theme::text(), rect.width() - 24.0);
    }
    response.clicked()
}

/// Play the song, or open the playlist or album.
pub(super) fn open(app: &mut App, item: &Item) {
    match item.target_kind.as_str() {
        "playlist" => app.actions.push(Action::Go(Page::Playlist(item.target_id.clone()))),
        "album" => app.actions.push(Action::Go(Page::Album(item.target_id.clone()))),
        _ => {
            let track = Track {
                id: item.target_id.clone(),
                title: item.title.clone(),
                artists: vec![Link { name: item.subtitle.clone(), id: None }],
                thumbs: item.thumb.iter().map(|u| Thumb { url: u.clone(), width: 226, height: 226 }).collect(),
                ..Track::default()
            };
            app.actions.push(Action::Play(vec![track], 0));
        }
    }
}

/// A round profile picture, or the initial on a disc, with the moment they're in if they
/// said and there's room for it.
pub(super) fn avatar(ui: &Ui, p: &Person, rect: Rect) {
    picture(ui, p, rect);
    if let Some(m) = &p.moment
        && rect.width() >= 28.0
    {
        super::moments::badge(ui, m, rect);
    }
}

fn picture(ui: &Ui, p: &Person, rect: Rect) {
    let r = rect.width() / 2.0;
    if let Some(data) = &p.avatar {
        let uri = format!("bytes://avatar-{}-{}.jpg", p.id, p.avatar_version);
        let ctx = ui.ctx();
        let known = egui::Id::unique(("avatar-loaded", uri.as_str()));
        if !ctx.data(|d| d.get_temp::<bool>(known)).unwrap_or(false) {
            use base64::Engine as _;
            if let Ok(bytes) = base64::engine::general_purpose::STANDARD.decode(data) {
                ctx.include_bytes(uri.clone(), bytes);
            }
            ctx.data_mut(|d| d.insert_temp(known, true));
        }
        egui::Image::new(uri).corner_radius(r).paint_at(ui, rect);
        return;
    }
    ui.painter().circle_filled(rect.center(), r, theme::glass(0.14));
    let initial = p.name.chars().next().map(|c| c.to_uppercase().to_string()).unwrap_or_default();
    ui.painter().text(rect.center(), Align2::CENTER_CENTER, initial, theme::semibold(r * 0.9), theme::text());
}

pub(super) fn ago(at: i64) -> String {
    let secs = (crate::unix_secs() as i64 - at).max(0);
    match secs {
        0..60 => crate::tr!("social-ago-now").to_owned(),
        60..3600 => crate::tr!("social-ago-min", count = secs / 60),
        3600..86_400 => crate::tr!("social-ago-hours", count = secs / 3600),
        _ => crate::tr!("social-ago-days", count = secs / 86_400),
    }
}

pub(super) fn heading(ui: &mut Ui, title: &str) {
    ui.add_space(12.0);
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 24.0), Sense::hover());
    ui.painter().text(rect.left_center(), Align2::LEFT_CENTER, title, theme::bold(17.0), theme::text());
    ui.add_space(6.0);
}

fn empty(ui: &mut Ui, text: &str) {
    ui.add_space(20.0);
    widgets::note(ui, text, theme::regular(14.5), theme::text_dim());
    ui.add_space(16.0);
}

pub(super) fn field(ui: &mut Ui, hint: &str, text: &mut String, prefix: &str) {
    let frame = egui::Frame::new().fill(theme::glass(0.08)).corner_radius(12.0).inner_margin(egui::Margin::symmetric(14, 12));
    frame.show(ui, |ui| {
        ui.horizontal(|ui| {
            if !prefix.is_empty() {
                ui.label(egui::RichText::new(prefix).font(theme::regular(16.0)).color(theme::text_dim()));
            }
            ui.add(egui::TextEdit::singleline(text).hint_text(hint).font(theme::regular(16.0)).frame(egui::Frame::NONE).desired_width(f32::INFINITY));
        });
    });
}

/// A quieter full-width button, for the second choice.
fn soft_button(ui: &mut Ui, label: &str) -> bool {
    let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), 50.0), Sense::click());
    let response = widgets::named(response, label);
    ui.painter().rect_filled(rect, 25.0, theme::glass(if response.hovered() { 0.14 } else { 0.09 }));
    ui.painter().text(rect.center(), Align2::CENTER_CENTER, label, theme::semibold(15.5), theme::text());
    response.clicked()
}

pub(super) fn big_button(ui: &mut Ui, label: &str, accent: Color32, enabled: bool) -> bool {
    let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), 50.0), Sense::click());
    let fill = if enabled { accent } else { theme::glass(0.10) };
    let ink = if enabled { theme::on_fill(accent) } else { theme::text_dim() };
    ui.painter().rect_filled(rect, 25.0, fill);
    ui.painter().text(rect.center(), Align2::CENTER_CENTER, label, theme::semibold(15.5), ink);
    enabled && widgets::named(response, label).clicked()
}

/// The sheet that sends a song, playlist or album: to someone followed, or to the feed.
pub(super) fn send_sheet(app: &mut App, ctx: &egui::Context) {
    let Some(item) = app.social_send.clone() else { return };
    let accent = app.accent_color();
    let (me, following) = {
        let s = app.social.state();
        (s.me.is_some(), s.following.clone())
    };
    if !app.social_view.loaded {
        app.social_view.loaded = true;
        app.social.refresh();
    }
    let mut close = false;
    let mut action: Option<Option<Person>> = None;
    let screen = ctx.viewport_rect();
    let safe = ctx.content_rect();
    egui::Area::new(egui::Id::unique("social-send")).order(egui::Order::Foreground).fixed_pos(screen.min).show(ctx, |ui| {
        let (_, back) = ui.allocate_exact_size(screen.size(), Sense::click());
        ui.painter().rect_filled(screen, 0.0, Color32::from_black_alpha(170));
        let width = safe.width() - 24.0;
        let height = (safe.height() * 0.7).min(560.0);
        let card = Rect::from_min_size(pos2(safe.left() + 12.0, safe.bottom() - height - 8.0), vec2(width, height));
        ui.painter().rect_filled(card, 22.0, theme::menu_fill_solid());
        let mut inner = ui.new_child(egui::UiBuilder::new().max_rect(card.shrink(18.0)));
        let ui = &mut inner;
        ui.label(egui::RichText::new(crate::tr!("social-send-title")).font(theme::bold(19.0)).color(theme::text()));
        ui.add_space(4.0);
        ui.label(egui::RichText::new(&item.title).font(theme::regular(14.0)).color(theme::text_dim()));
        ui.add_space(10.0);
        if !me {
            widgets::note(ui, crate::tr!("social-need-profile"), theme::regular(14.0), theme::text_dim());
            ui.add_space(12.0);
            if big_button(ui, crate::tr!("social-create"), accent, true) {
                close = true;
                app.actions.push(Action::Go(Page::Social));
            }
            return;
        }
        field(ui, crate::tr!("social-note-hint"), &mut app.social_view.note, "");
        ui.add_space(10.0);
        if big_button(ui, crate::tr!("social-share-feed"), accent, true) {
            action = Some(None);
        }
        ui.add_space(8.0);
        egui::ScrollArea::vertical().max_height(ui.available_height()).show(ui, |ui| {
            if following.is_empty() {
                widgets::note(ui, crate::tr!("social-follow-first"), theme::regular(13.5), theme::text_dim());
            }
            for p in &following {
                let (row, response) = ui.allocate_exact_size(vec2(ui.available_width(), 54.0), Sense::click());
                avatar(ui, p, Rect::from_center_size(pos2(row.left() + 20.0, row.center().y), vec2(40.0, 40.0)));
                widgets::text_at(ui, pos2(row.left() + 52.0, row.center().y - 9.0), &p.name, theme::semibold(14.5), theme::text(), row.width() - 120.0);
                super::vector::lucide(ui, super::stats::icons::SEND, pos2(row.right() - 18.0, row.center().y), 18.0, accent);
                if widgets::named(response, &p.name).clicked() {
                    action = Some(Some(p.clone()));
                }
            }
        });
        if back.clicked() && !ui.rect_contains_pointer(card) {
            close = true;
        }
    });
    if let Some(to) = action {
        let note = app.social_view.note.trim().to_owned();
        let item = Item { note: (!note.is_empty()).then_some(note), ..item };
        match to {
            Some(p) => app.social.send(&p, &item),
            None => app.social.share(&item),
        }
        app.social_view.note.clear();
        close = true;
    }
    if close {
        app.social_send = None;
    }
}
