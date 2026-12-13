#![cfg_attr(not(target_os = "android"), allow(dead_code))]

//! Play on a TV (see `crate::tv`), on screen.
//!
//! On a TV the app opens on a wall of covers, ready for phones on the same Wi-Fi to find
//! it and play on it; OK on the remote goes into the whole app, which the remote gets
//! around (see `dpad`). Music a phone sends opens now playing. A phone can sign the TV in
//! to its account, and the TV goes back to that account whenever that phone connects.
//!
//! On a phone, the TV button on Home opens a sheet to pick a TV; once connected the
//! phone's queue moves to the TV, the player bar shows what the TV plays, and the play
//! buttons and songs tapped all go to the TV.

use std::collections::HashMap;
use std::net::SocketAddr;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use serde::{Deserialize, Serialize};

use egui::{Align2, Color32, Key, Rect, Sense, Ui, pos2, vec2};

use super::brand::{cover_tiles, ease, gradient, logo, since, tile_colour};
use super::{Action, App, dpad, widgets};
use crate::backend::Req;
use crate::model::Target;
use crate::theme::{self, icon};
use crate::tv::{self, Cmd, Event, Found, Link, Scan, State, Status};

/// The sheet's height, at most.
const SHEET: f32 = 640.0;
/// How long the TV shows its wall of covers on opening, seconds, before the app.
const SPLASH: f64 = 6.0;

#[derive(Default)]
pub(super) struct Tv {
    /// This device is a TV (looked up on the first frame).
    is_tv: Option<bool>,
    /// Settings › "Use this device as a TV", when changed from what the device is.
    pub(super) receiver_setting: Option<bool>,
    receiver: Option<tv::Receiver>,
    /// Why the receiver couldn't start.
    receiver_error: Option<String>,
    /// What the TV mode on Android was last set to.
    mode_applied: Option<bool>,
    name: String,
    link: Option<Link>,
    scan: Option<Scan>,
    sheet: bool,
    typed: String,
    /// On the TV: in the app, past the wall of covers.
    pub(super) browsing: bool,
    /// On the TV: "Who's listening?" is up (`profiles`).
    pub(super) picking: bool,
    /// On the TV: picking a profile removes it.
    pub(super) removing: bool,
    /// On the TV: the phones that said who they are, by connection.
    phones: Vec<(u64, Phone)>,
    /// On the TV: the phone whose account it's signed in with.
    pub(super) owner: Option<String>,
    /// This phone, to TVs: the same every time.
    pub(super) my_id: String,
    /// A sign-in made on this phone for the TV, once it's done: the cookies, or why not.
    for_tv: Arc<Mutex<Option<Result<String, String>>>>,
    signing_in: Arc<AtomicBool>,
}

#[derive(Clone, Debug)]
struct Phone {
    id: String,
    name: String,
}

impl Tv {
    pub(super) fn new(receiver_setting: Option<bool>, my_id: Option<String>, owner: Option<String>) -> Self {
        let my_id = my_id.filter(|i| !i.is_empty()).unwrap_or_else(|| uuid::Uuid::new_v4().to_string());
        Self { receiver_setting, my_id, owner: owner.filter(|o| !o.is_empty()), ..Self::default() }
    }

    /// A real TV, run by its remote (not a phone made a TV, which is run by touch).
    pub(super) fn remote(&self) -> bool {
        self.receiving() && self.is_tv == Some(true)
    }

    /// Whether this device plays for phones: a TV, unless switched off, or anything
    /// switched on.
    pub(super) fn receiving(&self) -> bool {
        self.receiver_setting.unwrap_or(self.is_tv == Some(true))
    }

    /// Connected (or connecting) to a TV: what's played goes there.
    pub(super) fn linked(&self) -> bool {
        self.link.as_ref().is_some_and(Link::open)
    }

    pub(super) fn open_sheet(&mut self) {
        self.sheet = true;
    }

    /// A Google sign-in for the TV is open.
    pub(super) fn signing_in(&self) -> bool {
        self.signing_in.load(Ordering::Relaxed)
    }

    /// Put the sheet away. Whether it was up.
    pub(super) fn close_sheet(&mut self) -> bool {
        std::mem::take(&mut self.sheet)
    }
}

/// This device is a TV. Elsewhere than on Android, only with `YTM_TV` set: a preview of
/// the TV's screen, for trying it out on a computer.
fn is_television() -> bool {
    #[cfg(target_os = "android")]
    return crate::android::is_television();
    #[cfg(not(target_os = "android"))]
    super::dev::dev_var("YTM_TV").is_some()
}

fn device_name() -> String {
    #[cfg(target_os = "android")]
    return crate::android::device_name();
    #[cfg(not(target_os = "android"))]
    "TV da sala".into()
}

fn set_mode(on: bool) {
    #[cfg(target_os = "android")]
    crate::android::tv_mode(on);
    #[cfg(not(target_os = "android"))]
    let _ = on;
}

fn waker(ctx: &egui::Context) -> tv::Wake {
    let c = ctx.clone();
    Arc::new(move || c.request_repaint())
}

/// Every frame, from `logic`: the receiver's commands and state, and the link's.
pub(super) fn tick(app: &mut App, ctx: &egui::Context) {
    if app.tv.is_tv.is_none() {
        app.tv.is_tv = Some(is_television());
        app.tv.name = device_name();
        super::karaoke::set_light(app.tv.is_tv == Some(true));
        app.social.state().platform = match (cfg!(target_os = "android"), app.tv.is_tv == Some(true)) {
            (_, true) => "tv",
            (true, false) => "phone",
            (false, false) => "computer",
        };
    }
    let receiving = app.tv.receiving();
    if app.tv.mode_applied != Some(receiving) {
        app.tv.mode_applied = Some(receiving);
        set_mode(receiving);
        if receiving {
            // A TV is never a phone's remote too.
            app.tv.link = None;
            app.tv.receiver_error = None;
            app.tv.browsing = false;
            // Signing in, and the welcome, come from phones.
            app.welcomed = true;
            match tv::Receiver::start(app.tv.name.clone(), waker(ctx)) {
                Ok(r) => app.tv.receiver = Some(r),
                Err(e) => {
                    log::warn!("tv receiver: {e}");
                    app.tv.receiver_error = Some(e.to_string());
                }
            }
        } else {
            app.tv.receiver = None;
            app.tv.phones.clear();
        }
    }
    let remote = app.tv.remote() && (app.tv.browsing || app.tv.picking);
    dpad::set_on(ctx, remote);
    // The opening screens keep their own margins.
    #[cfg(target_os = "android")]
    crate::android::set_overscan(app.tv.remote() && app.tv.browsing);
    if remote {
        tv_zoom(ctx);
    }
    if let Some(r) = &app.tv.receiver {
        let events = r.drain();
        for event in events {
            match event {
                Event::Cmd(peer, cmd) => run(app, ctx, peer, *cmd),
                Event::Left(peer) => app.tv.phones.retain(|(p, _)| *p != peer),
            }
        }
        let state = state(app);
        if let Some(r) = &app.tv.receiver {
            r.publish(&state);
        }
        if app.playing() {
            ctx.request_repaint_after(Duration::from_millis(500));
        }
    }
    let done = app.tv.for_tv.lock().unwrap().take();
    match done {
        // On the TV: a new profile.
        Some(Ok(cookie)) if app.tv.receiving() => super::profiles::signed_in(app, ctx, cookie),
        Some(Ok(cookie)) => {
            if send(app, Cmd::Account { cookie }) {
                app.toast(crate::tr!("tv-account-sent"));
            }
        }
        Some(Err(e)) => app.toast(crate::tr!("login-failed", error = e.as_str())),
        None => {}
    }
    if let Some(link) = &app.tv.link {
        match link.status() {
            Status::Closed(why) => {
                let name = link.name.clone();
                let connected = link.state().is_some();
                log::info!("tv link to {name}: {why}");
                app.tv.link = None;
                app.toast(if connected { crate::tr!("tv-disconnected", name = name.as_str()) } else { crate::tr!("tv-failed", name = name.as_str()) });
            }
            _ if link.state().is_some_and(|(s, _)| s.playing) => ctx.request_repaint_after(Duration::from_millis(250)),
            _ => {}
        }
    }
}

/// What this TV plays, for its phones.
fn state(app: &App) -> State {
    let track = app.playing_track();
    State {
        name: app.tv.name.clone(),
        title: track.map(|t| t.title.clone()).unwrap_or_default(),
        artist: track.map(|t| t.artist_line()).unwrap_or_default(),
        cover: track.and_then(crate::backend::art_url),
        playing: app.playing(),
        buffering: app.buffering,
        // Whole seconds: the phones move it on between, and it isn't told every frame.
        position: app.audio.status.position().as_secs() as f32,
        duration: app.audio.status.duration().map(|d| d.as_secs_f32()).or(track.and_then(|t| t.duration).map(|d| d as f32)).unwrap_or(0.0),
        volume: (app.audio.volume() * 100.0).round() / 100.0,
        queue: app.queue.entries.iter().take(500).map(|e| tv::Song { title: e.track.title.clone(), artist: e.track.artist_line() }).collect(),
        index: app.queue.index,
        account: app.tv.owner.clone().filter(|_| app.logged_in),
    }
}

/// A TV app's size: the screen as 540 points tall (a 1080p TV at its usual density),
/// whatever the TV says its density is, so a 4K TV or one at another density shows the
/// same picture.
/// The app's own layout, sized for a TV across a room: the screen is 640 points tall (a
/// 1080p TV shows each point as 1.7 pixels), a little more room than a 960×540 TV app
/// layout, as the app's pages were made for a window.
fn tv_zoom(ctx: &egui::Context) {
    let tall = ctx.viewport_rect().height() * ctx.zoom_factor();
    let want = (tall / 640.0).clamp(0.75, 4.0);
    if (ctx.zoom_factor() - want).abs() > 0.01 {
        ctx.set_zoom_factor(want);
    }
}

/// The accounts phones signed this TV in with, by phone: kept with the passwords, for
/// when each phone is back.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub(super) struct Saved {
    pub(super) name: String,
    pub(super) cookie: String,
    /// The account's picture, once seen.
    #[serde(default)]
    pub(super) photo: Option<String>,
}

const ACCOUNTS: &str = "tv accounts";

pub(super) fn load_accounts(dir: &std::path::Path) -> HashMap<String, Saved> {
    crate::vault::get(ACCOUNTS, dir).and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default()
}

pub(super) fn save_accounts(dir: &std::path::Path, accounts: &HashMap<String, Saved>) {
    if let Err(e) = crate::vault::set(ACCOUNTS, dir, &serde_json::to_vec(accounts).unwrap_or_default()) {
        log::warn!("tv accounts: {e:#}");
    }
}

/// Sign the TV in with phone `id`'s account: `cookie`, or the one kept for it. The account
/// signed in now keeps its newest cookies, for when its own phone is back.
pub(super) fn use_account(app: &mut App, id: &str, name: &str, cookie: Option<String>) {
    keep_current(app);
    let dir = app.backend.data_dir().to_owned();
    let mut saved = load_accounts(&dir);
    let Some(cookie) = cookie.or_else(|| saved.get(id).map(|s| s.cookie.clone())) else { return };
    let photo = saved.get(id).and_then(|s| s.photo.clone());
    saved.insert(id.to_owned(), Saved { name: name.to_owned(), cookie: cookie.clone(), photo });
    save_accounts(&dir, &saved);
    app.tv.owner = Some(id.to_owned());
    app.backend.request(Req::SetCookie(cookie));
    app.toast(crate::tr!("tv-using-account", name = name));
}

/// The account signed in now keeps its newest cookies, for when it's picked again.
pub(super) fn keep_current(app: &App) {
    let Some(owner) = app.tv.owner.clone() else { return };
    let Some(now) = app.backend.api().account() else { return };
    let dir = app.backend.data_dir().to_owned();
    let mut saved = load_accounts(&dir);
    if let Some(s) = saved.get_mut(&owner)
        && s.cookie != now.cookie
    {
        s.cookie.clone_from(&now.cookie);
        save_accounts(&dir, &saved);
    }
}

/// A phone's command, on the TV.
fn run(app: &mut App, ctx: &egui::Context, peer: u64, cmd: Cmd) {
    let from = app.tv.phones.iter().find(|(p, _)| *p == peer).map(|(_, f)| f.clone());
    // Music sent opens now playing, over the app.
    if matches!(cmd, Cmd::Play { .. } | Cmd::Shuffle { .. } | Cmd::Collection { .. } | Cmd::Radio { .. } | Cmd::Mix { .. }) {
        if !app.tv.browsing {
            enter(app, ctx);
        }
        app.np_open = true;
        if let Some(f) = &from {
            app.toast(crate::tr!("tv-from-phone", name = f.name.as_str()));
        }
    }
    if matches!(cmd, Cmd::Open { .. }) && !app.tv.browsing {
        enter(app, ctx);
    }
    match cmd {
        Cmd::Hello { name, id } => {
            app.toast(crate::tr!("tv-phone-connected", name = name.as_str()));
            // The TV goes back to this phone's account, if it signed the TV in before.
            if app.tv.owner.as_deref() != Some(id.as_str()) && load_accounts(app.backend.data_dir()).contains_key(&id) {
                use_account(app, &id, &name, None);
            }
            app.tv.phones.retain(|(p, _)| *p != peer);
            app.tv.phones.push((peer, Phone { id, name }));
        }
        Cmd::Account { cookie } => match from {
            Some(f) => use_account(app, &f.id, &f.name, Some(cookie)),
            None => log::warn!("tv: an account from a phone that didn't say who it is"),
        },
        Cmd::Play { tracks, index, at } => {
            app.queue_source = None;
            app.play_list_at(tracks, index, Duration::from_secs_f32(at.max(0.0)));
        }
        Cmd::Shuffle { tracks } => app.apply(Action::Shuffle(tracks)),
        Cmd::Collection { target, shuffle } => app.apply(Action::PlayCollection(target, shuffle)),
        Cmd::QueueCollection { target, next } => app.apply(Action::QueueCollection(target, next)),
        Cmd::Open { target } => app.apply(Action::Open(target)),
        Cmd::Radio { track } => app.apply(Action::Radio(track)),
        Cmd::Mix { track, list } => app.apply(Action::Mix(track, list)),
        Cmd::PlayNext { track } => app.apply(Action::PlayNext(track)),
        Cmd::Enqueue { track } => app.apply(Action::Enqueue(track)),
        Cmd::Jump { index } => app.apply(Action::QueueJump(index)),
        Cmd::Remove { index } => app.apply(Action::QueueRemove(index)),
        Cmd::Toggle => app.toggle(),
        Cmd::Skip => app.next(),
        Cmd::Prev => app.prev(),
        Cmd::Seek { at } => app.seek_to(Duration::from_secs_f32(at.max(0.0))),
        Cmd::Volume { volume } => app.audio.set_volume(volume.clamp(0.0, 1.0)),
    }
}

/// On a phone connected to a TV: send `cmd` there. Whether it went (otherwise it's the
/// phone's own to do).
pub(super) fn send(app: &App, cmd: Cmd) -> bool {
    match &app.tv.link {
        Some(link) if link.open() => {
            link.send(cmd);
            true
        }
        _ => false,
    }
}

/// On a phone connected to a TV, what's played goes to the TV: `None` once sent. The
/// rest (opening pages, liking, …) stays the phone's.
pub(super) fn phone_action(app: &mut App, a: Action) -> Option<Action> {
    if !app.tv.linked() {
        return Some(a);
    }
    let cmd = match a {
        Action::Play(tracks, index) | Action::PlayFound(tracks, index) | Action::PlayOffline(tracks, index) => Cmd::Play { tracks, index, at: 0.0 },
        Action::Shuffle(tracks) => Cmd::Shuffle { tracks },
        Action::PlayCollection(target, shuffle) => Cmd::Collection { target, shuffle },
        Action::QueueCollection(target, next) => Cmd::QueueCollection { target, next },
        Action::Open(Target::Song(track)) => Cmd::Open { target: Target::Song(track) },
        Action::Radio(track) => Cmd::Radio { track },
        Action::Mix(track, list) => Cmd::Mix { track, list },
        Action::PlayNext(track) => Cmd::PlayNext { track },
        Action::Enqueue(track) => Cmd::Enqueue { track },
        Action::Seek(at) => Cmd::Seek { at },
        Action::TogglePlay => Cmd::Toggle,
        // The phone's own queue isn't the TV's: the TV's is in the sheet.
        Action::QueueJump(_) | Action::QueueRemove(_) | Action::QueueMove { .. } | Action::QueueInsert { .. } => {
            app.tv.sheet = true;
            return None;
        }
        a => return Some(a),
    };
    send(app, cmd);
    None
}

/// Connect to a TV, and hand it what the phone plays, where it is in it.
fn connect(app: &mut App, ctx: &egui::Context, name: String, addr: SocketAddr) {
    let hello = Cmd::Hello { name: device_name(), id: app.tv.my_id.clone() };
    let link = Link::connect(name, addr, hello, waker(ctx));
    if app.current().is_some()
        && let Some((tracks, index)) = app.queue.saved()
    {
        let at = app.resume_at.unwrap_or_else(|| app.audio.status.position());
        link.send(Cmd::Play { tracks, index, at: at.as_secs_f32() });
        if app.shows_pause_control() {
            app.audio.send(crate::audio::AudioCmd::Pause);
        }
    }
    app.tv.link = Some(link);
    app.tv.scan = None;
}

/// Sign in to Google on this phone, for the TV: a sign-in of its own, which the phone
/// hands over and keeps no copy of, so the TV and the phone never share one session.
/// On the TV: a Google sign-in, for a new profile.
pub(super) fn sign_in_here(app: &App, ctx: &egui::Context) {
    sign_in_for_tv(app, ctx);
}

fn sign_in_for_tv(app: &App, ctx: &egui::Context) {
    if app.tv.signing_in.swap(true, Ordering::Relaxed) {
        return;
    }
    let (slot, busy, ctx) = (app.tv.for_tv.clone(), app.tv.signing_in.clone(), ctx.clone());
    crate::login::spawn(crate::login::Site::Google, app.backend.login_profile(), move |outcome| {
        let done = match outcome {
            crate::login::Outcome::Cookie(c) => Some(Ok(c)),
            crate::login::Outcome::Cancelled => None,
            crate::login::Outcome::Failed(e) => Some(Err(e.to_string())),
        };
        *slot.lock().unwrap() = done;
        busy.store(false, Ordering::Relaxed);
        ctx.request_repaint();
    });
}

fn disconnect(app: &mut App) {
    app.tv.link = None;
}

fn fmt_time(secs: f32) -> String {
    let s = secs.max(0.0) as u64;
    format!("{}:{:02}", s / 60, s % 60)
}

fn full_uv() -> Rect {
    Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0))
}

fn cover(ui: &Ui, url: Option<&str>, rect: Rect, radius: f32) {
    ui.painter().rect_filled(rect, radius, theme::glass(0.10));
    match url {
        Some(url) => widgets::paint_remote(ui, url, rect, radius, full_uv(), Color32::WHITE),
        None => widgets::icon_at(ui, rect.center(), icon::MUSIC, rect.height() * 0.4, theme::text_dim()),
    }
}

/// A bar to drag along, `value` of the way: where it was let go, if it was.
fn slider(ui: &mut Ui, rect: Rect, id: &str, value: f32, accent: Color32) -> Option<f32> {
    let response = ui.interact(rect, ui.scope_id().with(id), Sense::click_and_drag());
    let dragging = response.dragged();
    let shown = match (dragging, response.interact_pointer_pos()) {
        (true, Some(p)) => ((p.x - rect.left()) / rect.width().max(1.0)).clamp(0.0, 1.0),
        _ => value.clamp(0.0, 1.0),
    };
    let y = rect.center().y;
    let thick = if dragging { 6.0 } else { 4.0 };
    let track = Rect::from_min_max(pos2(rect.left(), y - thick / 2.0), pos2(rect.right(), y + thick / 2.0));
    ui.painter().rect_filled(track, thick / 2.0, theme::glass(0.18));
    let until = egui::lerp(rect.x_range(), shown);
    ui.painter().rect_filled(Rect::from_min_max(track.min, pos2(until, track.bottom())), thick / 2.0, accent);
    ui.painter().circle_filled(pos2(until, y), if dragging { 8.0 } else { 6.0 }, Color32::WHITE);
    if response.clicked() || response.drag_stopped() {
        return response.interact_pointer_pos().map(|p| ((p.x - rect.left()) / rect.width().max(1.0)).clamp(0.0, 1.0));
    }
    None
}

fn round_button(ui: &mut Ui, center: egui::Pos2, radius: f32, glyph: char, name: &str, fill: Option<Color32>) -> bool {
    let rect = Rect::from_center_size(center, vec2(radius * 2.0, radius * 2.0));
    let r = widgets::named(ui.interact(rect, ui.scope_id().with(name), Sense::click()), name);
    let pressed = r.is_pointer_button_down_on();
    match fill {
        Some(f) => {
            ui.painter().circle_filled(center, radius * if pressed { 0.94 } else { 1.0 }, f);
            widgets::icon_at(ui, center, glyph, radius * 0.9, theme::on_fill(f));
        }
        None => {
            if pressed {
                ui.painter().circle_filled(center, radius, theme::glass(0.12));
            }
            widgets::icon_at(ui, center, glyph, radius * 0.85, theme::text());
        }
    }
    r.clicked()
}

// ------------------------------------------------------------------------ phone

/// The phone's player bar while it plays on a TV. Whether it was drawn.
pub(super) fn phone_bar(app: &mut App, ui: &mut Ui) -> bool {
    let Some(link) = app.tv.link.as_ref().filter(|l| l.open()) else { return false };
    let full = ui.max_rect();
    let accent = app.accent_color();
    let name = link.name.clone();
    let state = link.state();
    let start = full.left() + 8.0;
    let end = full.right() - 8.0;
    if let Some((s, since)) = &state
        && s.duration > 0.0
    {
        let y = full.top() + 6.0;
        ui.painter().hline(start..=end, y, egui::Stroke::new(2.0, theme::glass(0.20)));
        let f = (s.position_after(*since) / s.duration).clamp(0.0, 1.0);
        ui.painter().hline(start..=egui::lerp(start..=end, f), y, egui::Stroke::new(2.0, accent));
    }
    let row = Rect::from_min_max(pos2(start, full.top() + 13.0), pos2(end, full.bottom()));
    let art = Rect::from_center_size(pos2(start + 20.0, row.center().y), vec2(39.0, 39.0));
    cover(ui, state.as_ref().and_then(|(s, _)| s.cover.as_deref()), art, 6.0);
    let width = if full.width() < 330.0 { 37.0 } else { 43.0 };
    let transport = row.right() - 4.0 * width;
    let text = pos2(art.right() + 9.0, row.center().y - 16.0);
    let text_width = (transport - text.x - 3.0).max(0.0);
    let (title, playing) = match &state {
        Some((s, _)) if !s.title.is_empty() => (s.title.clone(), s.playing),
        Some(_) => (crate::tr!("tv-nothing").to_owned(), false),
        None => (crate::tr!("tv-connecting", name = name.as_str()), false),
    };
    widgets::text_at(ui, text, &title, theme::bold(13.0), theme::text(), text_width);
    let sub = crate::tr!("tv-playing-on", name = name.as_str());
    widgets::icon_at(ui, text + vec2(6.0, 23.0), icon::CAST, 12.0, accent);
    widgets::text_at(ui, text + vec2(16.0, 17.0), &sub, theme::regular(11.0), accent, text_width - 16.0);
    let song = Rect::from_min_max(row.min, pos2(transport, row.bottom()));
    if ui.interact(song, ui.scope_id().with("tv-bar-song"), Sense::click()).clicked() {
        app.tv.sheet = true;
    }
    let slot = |i: f32| pos2(transport + (i + 0.5) * width, row.center().y);
    if round_button(ui, slot(0.0), 16.0, icon::SKIP_BACK, "Previous", None) {
        send(app, Cmd::Prev);
    }
    let glyph = if playing { icon::PAUSE } else { icon::PLAY };
    if round_button(ui, slot(1.0), 16.0, glyph, "Play or pause", None) {
        send(app, Cmd::Toggle);
    }
    if round_button(ui, slot(2.0), 16.0, icon::SKIP_FORWARD, "Next", None) {
        send(app, Cmd::Skip);
    }
    if round_button(ui, slot(3.0), 16.0, icon::CAST, crate::tr!("tv-play-on-tv"), None) {
        app.tv.sheet = true;
    }
    true
}

/// Pick a TV, or control the one connected.
pub(super) fn sheet(app: &mut App, ctx: &egui::Context) {
    let open = ctx.animate_bool_with_time_and_easing(egui::Id::unique("tv-sheet-open"), app.tv.sheet, 0.35, egui::emath::easing::cubic_out);
    if open <= 0.0 {
        return;
    }
    if app.tv.sheet && !app.tv.linked() && !app.tv.receiving() && app.tv.scan.is_none() {
        app.tv.scan = Some(Scan::start(waker(ctx)));
    }
    let accent = app.accent_color();
    let screen = ctx.viewport_rect();
    let safe = ctx.content_rect();
    egui::Area::new(egui::Id::unique("tv-sheet")).order(egui::Order::Foreground).fixed_pos(screen.min).show(ctx, |ui| {
        let (_, back) = ui.allocate_exact_size(screen.size(), Sense::click());
        ui.painter().rect_filled(screen, 0.0, Color32::from_black_alpha((170.0 * open) as u8));
        let width = (safe.width() - 16.0).min(520.0);
        let height = (safe.height() * 0.85).min(SHEET);
        let top = safe.bottom() - height - 8.0 + (1.0 - open) * (height + 40.0);
        let card = Rect::from_min_size(pos2(safe.center().x - width / 2.0, top), vec2(width, height));
        ui.painter().rect_filled(card, 26.0, theme::menu_fill_solid());
        ui.painter().rect_filled(Rect::from_center_size(pos2(card.center().x, card.top() + 12.0), vec2(38.0, 4.0)), 2.0, theme::glass(0.25));
        if back.clicked() && !card.contains(back.interact_pointer_pos().unwrap_or_default()) {
            app.tv.sheet = false;
        }
        let inner = card.shrink2(vec2(20.0, 0.0)).with_min_y(card.top() + 26.0).with_max_y(card.bottom() - 14.0);
        let mut ui = ui.new_child(egui::UiBuilder::new().max_rect(inner).layout(egui::Layout::top_down(egui::Align::Min)));
        ui.set_clip_rect(card);
        egui::ScrollArea::vertical().id_salt("tv-sheet-scroll").auto_shrink([false, false]).show(&mut ui, |ui| {
            ui.set_width(inner.width());
            if app.tv.linked() {
                remote(app, ui, accent);
            } else {
                picker(app, ui, accent);
            }
        });
    });
}

fn heading(ui: &mut Ui, text: &str) {
    ui.add_space(4.0);
    ui.label(egui::RichText::new(text).font(theme::bold(21.0)).color(theme::text()));
}

fn note(ui: &mut Ui, text: &str) {
    ui.label(egui::RichText::new(text).font(theme::regular(13.5)).color(theme::text_dim()));
}

/// A full-width button: filled in the accent colour, or quiet.
fn wide_button(ui: &mut Ui, text: &str, filled: Option<Color32>) -> bool {
    let (rect, r) = ui.allocate_exact_size(vec2(ui.available_width(), 46.0), Sense::click());
    let r = widgets::named(r, text);
    let down = r.is_pointer_button_down_on();
    let (fill, color) = match filled {
        Some(a) => (if down { theme::with_alpha(a, 0.8) } else { a }, theme::on_fill(a)),
        None => (theme::glass(if down { 0.16 } else { 0.09 }), theme::text()),
    };
    ui.painter().rect_filled(rect, 23.0, fill);
    ui.painter().text(rect.center(), Align2::CENTER_CENTER, text, theme::semibold(15.0), color);
    r.clicked()
}

fn picker(app: &mut App, ui: &mut Ui, accent: Color32) {
    heading(ui, crate::tr!("tv-play-on-tv"));
    ui.add_space(4.0);
    note(ui, crate::tr!("tv-help"));
    ui.add_space(14.0);
    if !app.tv.receiving() {
        let found: Vec<Found> = app.tv.scan.as_ref().map(Scan::found).unwrap_or_default();
        let scanning = app.tv.scan.as_ref().is_some_and(|s| !s.done());
        let mut pick = None;
        for f in &found {
            let (rect, r) = ui.allocate_exact_size(vec2(ui.available_width(), 62.0), Sense::click());
            let r = widgets::named(r, &f.name);
            ui.painter().rect_filled(rect, 16.0, theme::glass(if r.is_pointer_button_down_on() { 0.14 } else { 0.07 }));
            let badge = Rect::from_center_size(pos2(rect.left() + 32.0, rect.center().y), vec2(40.0, 40.0));
            ui.painter().circle_filled(badge.center(), 20.0, theme::with_alpha(accent, 0.18));
            widgets::icon_at(ui, badge.center(), icon::CAST, 19.0, accent);
            widgets::text_at(ui, pos2(badge.right() + 12.0, rect.top() + 12.0), &f.name, theme::semibold(15.5), theme::text(), rect.width() - 80.0);
            widgets::text_at(ui, pos2(badge.right() + 12.0, rect.top() + 34.0), &f.addr.ip().to_string(), theme::regular(12.0), theme::text_dim(), rect.width() - 80.0);
            if r.clicked() {
                pick = Some(f.clone());
            }
            ui.add_space(8.0);
        }
        if let Some(f) = pick {
            connect(app, ui.ctx(), f.name, f.addr);
            return;
        }
        if scanning {
            ui.horizontal(|ui| {
                ui.add(egui::Spinner::new().size(16.0).color(accent));
                ui.label(egui::RichText::new(crate::tr!("tv-looking")).font(theme::regular(14.0)).color(theme::text_dim()));
            });
            ui.ctx().request_repaint_after(Duration::from_millis(100));
        } else if found.is_empty() {
            ui.label(egui::RichText::new(crate::tr!("tv-none-found")).font(theme::semibold(15.0)).color(theme::text()));
        }
        ui.add_space(10.0);
        if !scanning && wide_button(ui, crate::tr!("tv-search-again"), None) {
            app.tv.scan = Some(Scan::start(waker(ui.ctx())));
        }
        ui.add_space(18.0);
        note(ui, crate::tr!("tv-type-ip"));
        ui.add_space(6.0);
        let mut go = false;
        ui.horizontal(|ui| {
            let field = egui::Frame::new().fill(theme::glass(0.08)).corner_radius(12.0).inner_margin(egui::Margin::symmetric(12, 10));
            field.show(ui, |ui| {
                let r = ui.add(egui::TextEdit::singleline(&mut app.tv.typed).hint_text("192.168.0.10").font(theme::regular(16.0))
                    .frame(egui::Frame::NONE).desired_width((ui.available_width() - 120.0).max(80.0)));
                go |= r.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter));
            });
            let (rect, r) = ui.allocate_exact_size(vec2(96.0, 42.0), Sense::click());
            let r = widgets::named(r, crate::tr!("tv-connect"));
            ui.painter().rect_filled(rect, 21.0, accent);
            ui.painter().text(rect.center(), Align2::CENTER_CENTER, crate::tr!("tv-connect"), theme::semibold(14.5), theme::on_fill(accent));
            go |= r.clicked();
        });
        if go {
            match tv::parse_addr(&app.tv.typed) {
                Some(addr) => {
                    let name = addr.ip().to_string();
                    connect(app, ui.ctx(), name, addr);
                    return;
                }
                None => app.toast(crate::tr!("tv-bad-ip")),
            }
        }
        ui.add_space(22.0);
    }
    // Any device can be the TV: an old phone or tablet by the speakers, say.
    ui.horizontal(|ui| {
        ui.vertical(|ui| {
            ui.set_width(ui.available_width() - 60.0);
            ui.label(egui::RichText::new(crate::tr!("tv-be-a-tv")).font(theme::semibold(15.0)).color(theme::text()));
            note(ui, crate::tr!("tv-be-a-tv-desc"));
        });
        let mut on = app.tv.receiving();
        if super::pages::toggle(ui, &mut on, crate::tr!("tv-be-a-tv")).changed() {
            app.tv.receiver_setting = Some(on);
            app.tv.scan = None;
            if on {
                app.tv.sheet = false;
            }
        }
    });
}

fn remote(app: &mut App, ui: &mut Ui, accent: Color32) {
    let Some(link) = &app.tv.link else { return };
    let name = link.name.clone();
    let state = link.state();
    heading(ui, &crate::tr!("tv-playing-on", name = name.as_str()));
    ui.add_space(14.0);
    let Some((s, since)) = state else {
        ui.horizontal(|ui| {
            ui.add(egui::Spinner::new().size(16.0).color(accent));
            ui.label(egui::RichText::new(crate::tr!("tv-connecting", name = name.as_str())).font(theme::regular(14.0)).color(theme::text_dim()));
        });
        ui.add_space(16.0);
        if wide_button(ui, crate::tr!("tv-disconnect"), None) {
            disconnect(app);
        }
        return;
    };
    let w = ui.available_width();
    let side = (w * 0.62).min(260.0);
    let (row, _) = ui.allocate_exact_size(vec2(w, side), Sense::hover());
    cover(ui, s.cover.as_deref(), Rect::from_center_size(row.center(), vec2(side, side)), 18.0);
    ui.add_space(14.0);
    let title = if s.title.is_empty() { crate::tr!("tv-nothing").to_owned() } else { s.title.clone() };
    ui.vertical_centered(|ui| {
        ui.label(egui::RichText::new(title).font(theme::bold(19.0)).color(theme::text()));
        ui.label(egui::RichText::new(&s.artist).font(theme::regular(14.5)).color(theme::text_dim()));
    });
    ui.add_space(12.0);
    let at = s.position_after(since);
    let (bar, _) = ui.allocate_exact_size(vec2(w, 24.0), Sense::hover());
    if s.duration > 0.0
        && let Some(f) = slider(ui, bar, "tv-seek", at / s.duration, accent)
    {
        send(app, Cmd::Seek { at: f * s.duration });
    }
    let (times, _) = ui.allocate_exact_size(vec2(w, 16.0), Sense::hover());
    ui.painter().text(times.left_center(), Align2::LEFT_CENTER, fmt_time(at), theme::regular(11.5), theme::text_dim());
    ui.painter().text(times.right_center(), Align2::RIGHT_CENTER, fmt_time(s.duration), theme::regular(11.5), theme::text_dim());
    ui.add_space(8.0);
    let (controls, _) = ui.allocate_exact_size(vec2(w, 76.0), Sense::hover());
    let c = controls.center();
    if round_button(ui, c - vec2(86.0, 0.0), 26.0, icon::SKIP_BACK, "Previous", None) {
        send(app, Cmd::Prev);
    }
    if round_button(ui, c, 34.0, if s.playing { icon::PAUSE } else { icon::PLAY }, "Play or pause", Some(accent)) {
        send(app, Cmd::Toggle);
    }
    if round_button(ui, c + vec2(86.0, 0.0), 26.0, icon::SKIP_FORWARD, "Next", None) {
        send(app, Cmd::Skip);
    }
    ui.add_space(10.0);
    let (vol, _) = ui.allocate_exact_size(vec2(w, 32.0), Sense::hover());
    widgets::icon_at(ui, pos2(vol.left() + 10.0, vol.center().y), icon::VOLUME_1, 18.0, theme::text_dim());
    widgets::icon_at(ui, pos2(vol.right() - 10.0, vol.center().y), icon::VOLUME_2, 18.0, theme::text_dim());
    let track = Rect::from_min_max(pos2(vol.left() + 32.0, vol.top()), pos2(vol.right() - 32.0, vol.bottom()));
    if let Some(v) = slider(ui, track, "tv-volume", s.volume, accent) {
        send(app, Cmd::Volume { volume: v });
    }
    ui.add_space(18.0);
    // The TV plays from this phone's account: a sign-in made here, for the TV alone.
    if s.account.as_deref() == Some(app.tv.my_id.as_str()) {
        let (row, _) = ui.allocate_exact_size(vec2(w, 28.0), Sense::hover());
        widgets::icon_at(ui, pos2(row.left() + 10.0, row.center().y), icon::CHECK, 16.0, accent);
        widgets::text_at(ui, pos2(row.left() + 28.0, row.top() + 5.0), crate::tr!("tv-account-mine"), theme::semibold(14.5), theme::text(), w - 28.0);
    } else {
        let busy = app.tv.signing_in.load(Ordering::Relaxed);
        if wide_button(ui, crate::tr!("tv-account-use"), Some(accent)) && !busy {
            sign_in_for_tv(app, ui.ctx());
        }
        ui.add_space(6.0);
        note(ui, crate::tr!("tv-account-desc"));
    }
    ui.add_space(18.0);
    if !s.queue.is_empty() {
        ui.label(egui::RichText::new(crate::tr!("tv-queue")).font(theme::bold(16.0)).color(theme::text()));
        ui.add_space(6.0);
        let from = s.index.unwrap_or(0);
        let mut jump = None;
        for (i, song) in s.queue.iter().enumerate().skip(from).take(40) {
            let current = Some(i) == s.index;
            let (rect, r) = ui.allocate_exact_size(vec2(w, 46.0), Sense::click());
            if r.is_pointer_button_down_on() || current {
                ui.painter().rect_filled(rect, 10.0, theme::glass(if current { 0.08 } else { 0.12 }));
            }
            let color = if current { accent } else { theme::text() };
            widgets::text_at(ui, rect.min + vec2(10.0, 6.0), &song.title, theme::semibold(14.0), color, w - 20.0);
            widgets::text_at(ui, rect.min + vec2(10.0, 25.0), &song.artist, theme::regular(12.0), theme::text_dim(), w - 20.0);
            if r.clicked() && !current {
                jump = Some(i);
            }
        }
        if let Some(index) = jump {
            send(app, Cmd::Jump { index });
        }
        ui.add_space(14.0);
    }
    if wide_button(ui, crate::tr!("tv-disconnect"), None) {
        disconnect(app);
    }
    ui.add_space(10.0);
}

// ------------------------------------------------------------------------ TV

/// The TV's own update, as one line for its screen, when there is one. Elsewhere than on
/// Android, `YTM_TV_UPDATE=1` shows how one looks.
fn update_line(ctx: &egui::Context) -> Option<String> {
    #[cfg(target_os = "android")]
    {
        use crate::android::update::{self, Status};
        let c = ctx.clone();
        update::check_once(move || c.request_repaint());
        match update::status() {
            Status::None => None,
            Status::Available(_) => Some(crate::tr!("tv-update-available").to_owned()),
            Status::Downloading(_, p) => {
                ctx.request_repaint_after(Duration::from_millis(200));
                Some(crate::tr!("tv-update-downloading", percent = (p * 100.0).round() as i64))
            }
            Status::Installing(..) => Some(crate::tr!("tv-update-installing").to_owned()),
            Status::Failed(..) => Some(crate::tr!("tv-update-failed").to_owned()),
        }
    }
    #[cfg(not(target_os = "android"))]
    {
        let _ = ctx;
        super::dev::dev_var("YTM_TV_UPDATE").map(|_| crate::tr!("tv-update-available").to_owned())
    }
}

/// ▲ on the remote: download the update, or ask the installer again.
fn start_update(ctx: &egui::Context) {
    #[cfg(target_os = "android")]
    {
        let c = ctx.clone();
        crate::android::update::start(move || c.request_repaint());
    }
    #[cfg(not(target_os = "android"))]
    let _ = ctx;
}

/// Into the whole app, from the wall of covers.
pub(super) fn enter(app: &mut App, ctx: &egui::Context) {
    app.tv.browsing = true;
    app.tv.picking = false;
    dpad::start(ctx, ctx.content_rect().center());
}

/// The TV's opening screen: a wall of covers, how to play on it from a phone, and then
/// the app (at once with OK). Sized for a room, not a desk: everything scales with the screen, at
/// the sizes TV apps use.
pub(super) fn screen(app: &mut App, ui: &mut Ui) {
    if app.tv.picking {
        return super::profiles::picker(app, ui);
    }
    let ctx = ui.ctx().clone();
    // The remote: OK goes in, up updates. A phone made a TV goes in by a tap.
    let (ok, up) = ctx.input(|i| (i.key_pressed(Key::Enter) || i.key_pressed(Key::Space), i.key_pressed(Key::ArrowUp)));
    let update = update_line(&ctx);
    if up && update.is_some() {
        start_update(&ctx);
    }
    let full = ctx.viewport_rect();
    let safe = ctx.content_rect();
    let accent = app.accent_color();
    let p = ui.painter().clone();
    p.rect_filled(full, 0.0, Color32::from_rgb(10, 9, 12));
    // One unit is a point on a 960×540 screen (a 1080p TV at its usual density), so a TV of
    // any size and density shows the same picture. Sizes follow the TV type scale the big
    // TV apps use (Android TV's Material): 36 for titles, 22 under them, 16–18 to read, 13–14
    // for small print.
    let k = (safe.height() / 540.0).min(safe.width() / 960.0).max(0.4);
    // Clear of the edges some TVs crop: 58 at the sides, 28 above and below.
    let (mx, my) = (58.0 * k, 28.0 * k);
    let footer_h = 52.0 * k;
    let body = Rect::from_min_max(safe.min + vec2(mx, my), safe.max - vec2(mx, my + footer_h));
    let white = |a: u8| Color32::from_white_alpha(a);
    let tap = ui.interact(full, ui.scope_id().with("tv-wall"), Sense::click()).clicked();
    // A wall of covers in columns, drifting, under a dark veil, and how to play on this TV
    // in the middle of it.
    let t = since(&ctx, "tv-open", 2.0);
    let tiles = cover_tiles(app, 90);
    mosaic(ui, full, &tiles, ease(t, 0.0, 1.2));
    gradient(&p, Rect::from_min_max(full.min, pos2(full.right(), full.center().y)), Color32::from_black_alpha(200), Color32::from_black_alpha(120));
    gradient(&p, Rect::from_min_max(pos2(full.left(), full.center().y), full.max), Color32::from_black_alpha(120), Color32::from_black_alpha(230));
    let a = ease(t, 0.4, 0.7);
    let rise = 24.0 * k * (1.0 - a);
    let steps = crate::tr!("tv-ready-steps", name = app.tv.name.as_str());
    let wrap = (body.width() * 0.7).min(620.0 * k);
    let mut job = egui::text::LayoutJob::simple(steps, theme::regular(18.0 * k), white(220).gamma_multiply(a), wrap);
    job.halign = egui::Align::Center;
    let g = p.layout_job(job);
    let width = (g.size().x.max(420.0 * k) + 80.0 * k).min(body.width());
    let button_h = 44.0 * k;
    let height = 204.0 * k + g.size().y + 22.0 * k + button_h;
    // Centred, and below the update line when there's one.
    let top = if update.is_some() { safe.top() + my + 46.0 * k } else { body.top() };
    let cy = body.center().y.max(top + height / 2.0);
    let panel = Rect::from_center_size(pos2(body.center().x, cy + rise), vec2(width, height));
    p.rect_filled(panel, 24.0 * k, Color32::from_rgba_unmultiplied(12, 10, 14, (205.0 * a) as u8));
    p.rect_stroke(panel, 24.0 * k, egui::Stroke::new(1.0, white((22.0 * a) as u8)), egui::StrokeKind::Inside);
    let c = pos2(panel.center().x, panel.top() + 64.0 * k);
    let beat = ((ui.input(|i| i.time) * 1.6).sin() as f32 * 0.5 + 0.5) * 0.08;
    p.circle_filled(c, 38.0 * k * (1.0 + beat), theme::with_alpha(accent, 0.16 * a));
    logo(&p, c, 56.0 * k, a);
    p.text(c + vec2(0.0, 70.0 * k), Align2::CENTER_CENTER, crate::tr!("tv-ready"), theme::bold(36.0 * k), Color32::WHITE.gamma_multiply(a));
    let steps_top = c.y + 100.0 * k;
    let steps_h = g.size().y;
    p.galley(pos2(panel.center().x, steps_top), g, Color32::WHITE);
    // OK on the remote: shown as the button it presses, highlighted as the remote's are.
    let label = p.layout_no_wrap(crate::tr!("tv-browse").to_owned(), theme::semibold(17.0 * k), theme::on_fill(accent));
    let button = Rect::from_center_size(pos2(panel.center().x, steps_top + steps_h + 22.0 * k + button_h / 2.0), vec2(label.size().x + 56.0 * k, button_h));
    p.rect_filled(button, button_h / 2.0, accent.gamma_multiply(a));
    p.rect_stroke(button.expand(3.0 * k), button_h / 2.0 + 3.0 * k, egui::Stroke::new(2.0 * k, white((200.0 * a) as u8)), egui::StrokeKind::Outside);
    p.galley(button.center() - label.size() / 2.0, label, theme::on_fill(accent));
    ctx.request_repaint();
    // The footer: the remote's keys, and who's connected.
    gradient(&p, Rect::from_min_max(pos2(full.left(), full.bottom() - 150.0 * k), full.max), Color32::TRANSPARENT, Color32::from_black_alpha(215));
    let fy = safe.bottom() - my - footer_h / 2.0;
    let phones: Vec<&str> = app.tv.phones.iter().map(|(_, f)| f.name.as_str()).collect();
    let who = match (&app.tv.receiver_error, phones.as_slice()) {
        (Some(e), _) => crate::tr!("tv-busy", error = e.as_str()),
        (None, []) => crate::tr!("tv-waiting").to_owned(),
        (None, [one]) if app.playing() => crate::tr!("tv-from-phone", name = *one),
        (None, [one]) => crate::tr!("tv-phone-connected", name = *one),
        (None, many) => crate::tr!("tv-phones", count = many.len() as i64),
    };
    let lit = !phones.is_empty();
    widgets::icon_at(ui, pos2(safe.left() + mx + 10.0 * k, fy), icon::CAST, 20.0 * k, if lit { accent } else { white(180) });
    p.text(pos2(safe.left() + mx + 30.0 * k, fy), Align2::LEFT_CENTER, who, theme::semibold(16.0 * k), white(225));
    p.text(pos2(safe.right() - mx, fy), Align2::RIGHT_CENTER, crate::tr!("tv-keys"), theme::regular(14.0 * k), white(160));
    // A new version, at the top: ▲ on the remote gets it.
    if let Some(line) = update {
        let g = p.layout_no_wrap(line, theme::semibold(14.0 * k), Color32::WHITE);
        let pill = Rect::from_min_size(pos2(safe.right() - mx - g.size().x - 54.0 * k, safe.top() + my), vec2(g.size().x + 54.0 * k, 34.0 * k));
        p.rect_filled(pill, 17.0 * k, accent);
        widgets::icon_at(ui, pos2(pill.left() + 20.0 * k, pill.center().y), icon::DOWNLOAD, 16.0 * k, theme::on_fill(accent));
        p.galley(pos2(pill.left() + 36.0 * k, pill.center().y - g.size().y / 2.0), g, theme::on_fill(accent));
    }
    // A phone or tablet made a TV goes back by touch; a real TV stays one.
    let mut exited = false;
    if app.tv.is_tv != Some(true) {
        let exit = Rect::from_min_size(pos2(safe.left() + mx, safe.top() + my), vec2(170.0, 40.0));
        let r = widgets::named(ui.interact(exit, ui.scope_id().with("tv-exit"), Sense::click()), crate::tr!("tv-exit"));
        p.rect_filled(exit, 20.0, white(if r.is_pointer_button_down_on() { 50 } else { 28 }));
        p.text(exit.center(), Align2::CENTER_CENTER, crate::tr!("tv-exit"), theme::semibold(14.0), Color32::WHITE);
        if r.clicked() {
            app.tv.receiver_setting = Some(false);
            exited = true;
        }
    }
    // An app of its own, like any on the TV: in it after a moment, whether a phone comes or not.
    // With profiles, who's listening first.
    if (ok || tap || t > SPLASH) && !exited {
        if super::profiles::any(app) {
            super::profiles::open(app, &ctx);
        } else {
            enter(app, &ctx);
        }
    }
}

/// Square covers, close together in columns that fill the screen, every other column
/// drifting up and the rest down, each at its own pace. `appear` fades and lifts them in.
fn mosaic(ui: &Ui, screen: Rect, covers: &[(String, Rect)], appear: f32) {
    let tile = (screen.height() / 6.4).max(32.0);
    let gap = (tile * 0.035).round().max(2.0);
    let step = tile + gap;
    let cols = (screen.width() / step).ceil() as usize + 1;
    // The columns centred, overflowing both sides alike.
    let left = screen.center().x - cols as f32 * step / 2.0;
    let rows = (screen.height() / step).ceil() as usize + 2;
    let now = ui.input(|i| i.time) as f32;
    let radius = tile * 0.05;
    for c in 0..cols {
        let dir = if c % 2 == 0 { 1.0 } else { -1.0 };
        let speed = tile * (0.07 + 0.02 * (c % 3) as f32);
        let shift = ((now * speed * dir + c as f32 * step * 0.37) % step + step) % step;
        let fade = ease(f64::from(appear) * 1.6 - c as f64 * 0.04, 0.0, 1.0);
        let enter = (1.0 - fade) * tile * 0.5;
        let x = left + c as f32 * step;
        for r in 0..rows {
            let y = screen.top() - step + r as f32 * step + shift + enter;
            let rect = Rect::from_min_size(pos2(x, y), vec2(tile, tile));
            if !rect.intersects(screen) {
                continue;
            }
            // Neighbours show other covers, as long as there are a dozen or so.
            let i = c * 5 + r * 11;
            ui.painter().rect_filled(rect, radius, tile_colour(i).gamma_multiply(fade));
            if let Some((url, uv)) = covers.get(i % covers.len().max(1)) {
                widgets::paint_remote(ui, url, rect, radius, *uv, Color32::WHITE.gamma_multiply(fade));
            }
        }
    }
}
