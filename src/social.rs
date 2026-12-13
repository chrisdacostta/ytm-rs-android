//! Friends (beta): a profile, following people, a feed of what they played and shared,
//! hearts, and songs or playlists sent to a friend. The server is a Supabase project
//! whose tables nobody reaches directly: the app calls its `social_*` functions with
//! a secret made on this device (kept in `social-secret` in the data folder), and the
//! server finds the profile from it. One profile can be on several devices: a new one
//! joins with a code typed on a device that's already in, or by signing in with Google.
//! The key below is the project's public one.

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, OnceLock};

use serde::Deserialize;
use serde_json::{Value, json};

const URL: &str = "https://skgyeytbwfdoisneuuir.supabase.co/rest/v1/rpc/";
const KEY: &str = "sb_publishable_RCGuep7Zcj5tcCK9DP0NNg_JX9hTOwz";
const SECRET_FILE: &str = "social-secret";
/// The page that signs in with Google (the `google-login` edge function).
const GOOGLE_LOGIN: &str = "https://skgyeytbwfdoisneuuir.supabase.co/functions/v1/google-login";
/// How often a device waiting on a code or on Google asks how it went.
const POLL: std::time::Duration = std::time::Duration::from_secs(3);

#[derive(Clone, Debug, Default, Deserialize)]
pub struct Person {
    pub id: String,
    pub handle: String,
    pub name: String,
    #[serde(default)]
    pub avatar: Option<String>,
    #[serde(default)]
    pub avatar_version: i64,
    #[serde(default)]
    pub following: bool,
    /// Where they're listening, if they said in the last few hours: one of `MOMENTS`.
    #[serde(default)]
    pub moment: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize)]
pub struct Me {
    pub id: String,
    pub handle: String,
    pub name: String,
    #[serde(default)]
    pub avatar: Option<String>,
    #[serde(default)]
    pub avatar_version: i64,
    pub show_listening: bool,
    pub searchable: bool,
    pub followers: i64,
    pub following: i64,
    pub unread: i64,
    /// A Google account is tied to the profile.
    #[serde(default)]
    pub google: bool,
    /// Where I said I'm listening, for a few hours: one of `MOMENTS`.
    #[serde(default)]
    pub moment: Option<String>,
}

/// The moments someone can be listening in, as the server knows them.
pub const MOMENTS: [&str; 6] = ["gym", "home", "work", "car", "study", "party"];

/// A song from the friends' mix for a moment.
#[derive(Clone, Debug, Default, Deserialize)]
pub struct MixSong {
    pub id: String,
    pub title: String,
    #[serde(default)]
    pub subtitle: String,
    #[serde(default)]
    pub thumb: Option<String>,
}

/// What the people I follow (and I) played in a moment, and who's in it now.
#[derive(Clone, Debug, Default, Deserialize)]
pub struct Mix {
    pub songs: Vec<MixSong>,
    pub now: Vec<Person>,
}

/// A reaction at a moment in a song: "the beat comes in here!" at 0:42.
#[derive(Clone, Debug, Default, Deserialize)]
pub struct Mark {
    pub id: i64,
    /// Seconds into the song.
    pub at: i64,
    /// One of `REACTIONS`.
    pub kind: String,
    #[serde(default)]
    pub note: Option<String>,
    pub author: Person,
    #[serde(default)]
    pub mine: bool,
}

/// One line of the friends' ranking.
#[derive(Clone, Debug, Default, Deserialize)]
pub struct Standing {
    #[serde(flatten)]
    pub person: Person,
    pub secs: f64,
    /// This is the profile on this device.
    pub me: bool,
    /// Their most played song in the period.
    #[serde(default)]
    pub top: Option<String>,
}

/// Someone's profile page.
#[derive(Clone, Debug, Default, Deserialize)]
pub struct Profile {
    #[serde(flatten)]
    pub person: Person,
    pub followers: i64,
    pub following_count: i64,
    pub follows_you: bool,
    /// I blocked them.
    #[serde(default)]
    pub blocked: bool,
    /// They show what they play (else `week` and `posts` are empty).
    pub shows: bool,
    #[serde(default)]
    pub week: Option<Totals>,
    #[serde(default)]
    pub posts: Option<Vec<ProfilePost>>,
}

#[derive(Clone, Debug, Default, Deserialize)]
pub struct ProfilePost {
    pub id: i64,
    pub kind: String,
    #[serde(flatten)]
    pub item: Item,
    pub at: i64,
    #[serde(flatten)]
    pub reacts: Reacts,
}

impl ProfilePost {
    /// As a post in the feed, by `author`.
    pub fn post(&self, author: &Person) -> Post {
        Post { id: self.id, kind: self.kind.clone(), item: self.item.clone(), at: self.at, author: author.clone(), reacts: self.reacts.clone() }
    }
}

/// A profile's listening over a period, from all its devices (the server's sum).
#[derive(Clone, Debug, Default, Deserialize)]
pub struct Totals {
    pub secs: f64,
    pub plays: i64,
    pub songs: i64,
    pub artists: i64,
    pub days_listened: i64,
    #[serde(default)]
    pub daily: Vec<f64>,
    #[serde(default)]
    pub top_songs: Vec<TopSong>,
    #[serde(default)]
    pub top_artists: Vec<TopArtist>,
}

#[derive(Clone, Debug, Default, Deserialize)]
pub struct TopSong {
    pub id: String,
    pub title: String,
    #[serde(default)]
    pub artist: String,
    #[serde(default)]
    pub artist_id: Option<String>,
    #[serde(default)]
    pub thumb: Option<String>,
    pub secs: f64,
    pub plays: i64,
}

#[derive(Clone, Debug, Default, Deserialize)]
pub struct TopArtist {
    pub name: String,
    pub secs: f64,
    pub plays: i64,
    #[serde(default)]
    pub thumb: Option<String>,
}

impl Totals {
    /// As the Stats page draws its own numbers.
    pub fn summary(&self) -> crate::stats::Summary {
        crate::stats::Summary {
            secs: self.secs,
            plays: self.plays.max(0) as u32,
            songs: self.songs.max(0) as usize,
            artists: self.artists.max(0) as usize,
            days_listened: self.days_listened.max(0) as usize,
            top_songs: self.top_songs.iter().map(|s| crate::stats::Ranked {
                id: s.id.clone(),
                meta: crate::stats::Meta { title: s.title.clone(), artist: s.artist.clone(), artist_id: s.artist_id.clone(), thumb: s.thumb.clone() },
                secs: s.secs,
                plays: s.plays.max(0) as u32,
            }).collect(),
            top_artists: self.top_artists.iter().map(|a| (a.name.clone(), a.secs, a.plays.max(0) as u32, a.thumb.clone())).collect(),
            daily: self.daily.clone(),
        }
    }
}

/// A device the profile is on.
#[derive(Clone, Debug, Default, Deserialize)]
pub struct Device {
    pub id: String,
    #[serde(default)]
    pub name: String,
    /// `phone`, `tv`, `computer`, or empty for one that hasn't said.
    #[serde(default)]
    pub platform: String,
    /// When it was last used (Unix seconds).
    pub seen: i64,
    /// The device this app runs on.
    pub this: bool,
}

/// Joining a profile from this device, while it's under way.
#[derive(Clone, Debug, PartialEq)]
pub enum Joining {
    /// Showing a code to type on a device that's already in.
    Code { code: String, expired: bool },
    /// Signing in with Google in the browser.
    Google,
    /// Google knows no profile yet: the one made next here is tied to it.
    GoogleNew,
}

impl Me {
    pub fn person(&self) -> Person {
        Person {
            id: self.id.clone(),
            handle: self.handle.clone(),
            name: self.name.clone(),
            avatar: self.avatar.clone(),
            avatar_version: self.avatar_version,
            following: false,
            moment: self.moment.clone(),
        }
    }
}

/// What a post or a message points at.
#[derive(Clone, Debug, Default, Deserialize)]
pub struct Item {
    pub target_kind: String,
    pub target_id: String,
    pub title: String,
    #[serde(default)]
    pub subtitle: String,
    #[serde(default)]
    pub thumb: Option<String>,
    #[serde(default)]
    pub note: Option<String>,
}

/// The kinds of reaction, as the server names them, in the order the picker shows them.
pub const REACTIONS: [&str; 5] = ["heart", "fire", "repeat", "chills", "dance"];

/// How people reacted to a post, and the comments under it.
#[derive(Clone, Debug, Default, Deserialize)]
pub struct Reacts {
    /// How many of each kind.
    #[serde(default)]
    pub reactions: std::collections::HashMap<String, i64>,
    /// The one I gave.
    #[serde(default)]
    pub mine: Option<String>,
    #[serde(default)]
    pub comments: i64,
}

impl Reacts {
    pub fn total(&self) -> i64 {
        self.reactions.values().sum()
    }

    /// The kinds given, the most given first.
    pub fn top(&self) -> Vec<&'static str> {
        let mut kinds: Vec<_> = REACTIONS.iter().copied().filter(|k| self.reactions.get(*k).is_some_and(|n| *n > 0)).collect();
        kinds.sort_by_key(|k| std::cmp::Reverse(self.reactions[*k]));
        kinds
    }

    /// Mine changed to `kind` (none: taken back), before the server says so.
    fn set(&mut self, kind: Option<&str>) {
        if let Some(old) = self.mine.take()
            && let Some(n) = self.reactions.get_mut(&old)
        {
            *n = (*n - 1).max(0);
        }
        if let Some(k) = kind {
            *self.reactions.entry(k.to_owned()).or_default() += 1;
            self.mine = Some(k.to_owned());
        }
    }
}

#[derive(Clone, Debug, Default, Deserialize)]
pub struct Post {
    pub id: i64,
    pub kind: String,
    #[serde(flatten)]
    pub item: Item,
    pub at: i64,
    pub author: Person,
    #[serde(flatten)]
    pub reacts: Reacts,
}

/// A comment on a post, or a reply to one (`reply_to`).
#[derive(Clone, Debug, Default, Deserialize)]
pub struct Comment {
    pub id: i64,
    #[serde(default)]
    pub reply_to: Option<i64>,
    pub body: String,
    /// Hidden by the post's author: only they and whoever wrote it see it.
    #[serde(default)]
    pub hidden: bool,
    pub at: i64,
    pub author: Person,
    /// Written here.
    #[serde(default)]
    pub mine: bool,
    /// On my post: I can hide it.
    #[serde(default)]
    pub can_hide: bool,
}

/// A post opened with its comments.
#[derive(Clone, Debug, Default)]
pub struct Thread {
    pub post: Post,
    pub comments: Vec<Comment>,
    pub loaded: bool,
}

/// A message in a conversation: words, something to play, or both.
#[derive(Clone, Debug, Default, Deserialize)]
pub struct ChatMessage {
    pub id: i64,
    /// I sent it.
    pub mine: bool,
    #[serde(default)]
    pub body: Option<String>,
    #[serde(default)]
    pub item: Option<Item>,
    pub at: i64,
    /// The other person opened the conversation since it was sent.
    #[serde(default)]
    pub seen: bool,
}

/// A conversation in the list: who with, the last message, how many I haven't read.
#[derive(Clone, Debug, Default, Deserialize)]
pub struct Chat {
    pub person: Person,
    pub last: ChatMessage,
    pub unread: i64,
    /// One of us still follows the other, and neither blocked the other.
    #[serde(default)]
    pub can_talk: bool,
}

/// The conversation open, with whom, and its messages in order.
#[derive(Clone, Debug, Default)]
pub struct Conversation {
    pub person: Person,
    pub messages: Vec<ChatMessage>,
    pub loaded: bool,
}

/// What the Friends page shows, filled in by the requests as they answer.
#[derive(Default)]
pub struct State {
    /// The profile, once the server answered (None then means there's none yet).
    pub me: Option<Me>,
    pub checked: bool,
    pub feed: Vec<Post>,
    /// My conversations, the latest first.
    pub chats: Vec<Chat>,
    /// The conversation open.
    pub conversation: Option<Conversation>,
    /// The latest message from someone else in the list, to tell what's new by.
    heard: Option<i64>,
    pub following: Vec<Person>,
    pub search: Vec<Person>,
    pub devices: Vec<Device>,
    pub followers: Vec<Person>,
    pub suggestions: Vec<Person>,
    /// My numbers from all my devices, by the period's days (7, 30, 0 for all).
    pub totals: std::collections::HashMap<i64, Totals>,
    /// The friends' ranking, by the period's days.
    pub board: std::collections::HashMap<i64, Vec<Standing>>,
    /// The profile page open, once it answered.
    pub profile: Option<Profile>,
    /// The post open with its comments.
    pub thread: Option<Thread>,
    /// People I blocked.
    pub blocked: Vec<Person>,
    /// The friends' mix for each moment asked about.
    pub mixes: std::collections::HashMap<String, Mix>,
    /// The marks on a song, and which song.
    pub marks: Option<(String, Vec<Mark>)>,
    /// Periods asked for since the numbers were last cleared.
    asked: std::collections::HashSet<i64>,
    /// The moments whose mix was asked for, and the song whose marks were.
    mixes_asked: std::collections::HashSet<String>,
    marks_asked: Option<String>,
    /// The day the server now has this device's listening up to, for `Stats::sent`.
    pub sent: Option<u32>,
    sending: bool,
    pub joining: Option<Joining>,
    /// A page to open in the browser (Google's sign-in), taken by the UI.
    pub open_url: Option<String>,
    /// `phone`, `tv` or `computer`, set by the UI, sent with the device's name.
    pub platform: &'static str,
    /// Requests under way.
    pub busy: usize,
    /// The last thing that went wrong, for a line on the page.
    pub error: Option<String>,
    /// Something done, for a toast.
    pub done: Option<String>,
}

#[derive(Clone)]
pub struct Social {
    state: Arc<Mutex<State>>,
    secret: Arc<String>,
    wake: Arc<dyn Fn() + Send + Sync>,
}

fn runtime() -> &'static tokio::runtime::Runtime {
    static RT: OnceLock<tokio::runtime::Runtime> = OnceLock::new();
    RT.get_or_init(|| tokio::runtime::Builder::new_multi_thread().worker_threads(1).enable_all().build().expect("social runtime"))
}

fn client() -> &'static reqwest::Client {
    static HTTP: OnceLock<reqwest::Client> = OnceLock::new();
    HTTP.get_or_init(|| {
        crate::proxy::apply(reqwest::Client::builder())
            .user_agent(concat!("ytm-rs/", env!("CARGO_PKG_VERSION")))
            .connect_timeout(std::time::Duration::from_secs(10))
            .timeout(std::time::Duration::from_secs(30))
            .build()
            .expect("social client")
    })
}

/// This phone's secret, made on first use.
fn secret(dir: &Path) -> String {
    let path: PathBuf = dir.join(SECRET_FILE);
    if let Ok(s) = std::fs::read_to_string(&path)
        && s.trim().len() >= 32
    {
        return s.trim().to_owned();
    }
    let mut bytes = [0_u8; 32];
    let _ = getrandom::fill(&mut bytes);
    let s: String = bytes.iter().map(|b| format!("{b:02x}")).collect();
    let _ = std::fs::write(&path, &s);
    s
}

async fn rpc(func: &str, args: Value) -> anyhow::Result<Value> {
    let resp = client().post(format!("{URL}{func}")).header("apikey", KEY).json(&args).send().await?;
    let status = resp.status();
    let body = resp.text().await?;
    if !status.is_success() {
        let msg = serde_json::from_str::<Value>(&body).ok().and_then(|v| v["message"].as_str().map(str::to_owned)).unwrap_or(body);
        anyhow::bail!("{msg}");
    }
    Ok(if body.trim().is_empty() { Value::Null } else { serde_json::from_str(&body)? })
}

/// Run `f` once the answer being handled has let go of the state: a `call` from
/// inside a `done` would wait on the lock that `done` holds, for ever.
fn later(f: impl FnOnce() + Send + 'static) {
    runtime().spawn(async move { f() });
}

impl Social {
    pub fn new(dir: &Path, wake: impl Fn() + Send + Sync + 'static) -> Self {
        Self { state: Arc::default(), secret: Arc::new(secret(dir)), wake: Arc::new(wake) }
    }

    pub fn state(&self) -> std::sync::MutexGuard<'_, State> {
        self.state.lock().unwrap()
    }

    /// Call `func` with the secret and `args`, then `done` with the answer.
    fn call(&self, func: &'static str, mut args: Value, done: impl FnOnce(&mut State, Value) + Send + 'static) {
        args["p_secret"] = json!(self.secret.as_str());
        let (state, wake) = (self.state.clone(), self.wake.clone());
        state.lock().unwrap().busy += 1;
        runtime().spawn(async move {
            let result = rpc(func, args).await;
            {
                let mut s = state.lock().unwrap();
                s.busy -= 1;
                match result {
                    Ok(v) => {
                        s.error = None;
                        done(&mut s, v);
                    }
                    Err(e) => {
                        log::info!("social {func}: {e:#}");
                        s.error = Some(friendly(&e.to_string()));
                    }
                }
            }
            wake();
        });
    }

    /// The profile, and with one the feed, messages and people followed.
    pub fn refresh(&self) {
        let this = self.clone();
        self.call("social_me", json!({}), move |s, v| {
            s.checked = true;
            s.me = serde_json::from_value(v).ok();
            // Asked again when next shown: a mix or a song's marks may have grown meanwhile.
            s.mixes_asked.clear();
            s.marks_asked = None;
            if s.me.is_some() {
                s.joining = None;
                later(move || {
                    this.hello();
                    this.load_feed();
                    this.load_chats();
                    this.load_following();
                    this.load_devices();
                    this.load_people();
                    this.load_blocked();
                });
            }
        });
    }

    /// Who follows me, and people I might know.
    pub fn load_people(&self) {
        self.call("social_followers", json!({}), |s, v| s.followers = serde_json::from_value(v).unwrap_or_default());
        self.call("social_suggestions", json!({}), |s, v| s.suggestions = serde_json::from_value(v).unwrap_or_default());
    }

    /// My numbers and the friends' ranking for the period, asking the server the first time.
    pub fn ranking(&self, days: i64) -> (Option<Totals>, Option<Vec<Standing>>) {
        let ask = {
            let mut s = self.state();
            s.asked.insert(days)
        };
        if ask {
            self.load_ranking(days);
        }
        let s = self.state();
        (s.totals.get(&days).cloned(), s.board.get(&days).cloned())
    }

    /// My numbers and the friends' ranking over the last `days` days (0: all).
    pub fn load_ranking(&self, days: i64) {
        self.call("social_stats", json!({ "p_days": days }), move |s, v| {
            if let Ok(t) = serde_json::from_value(v) {
                s.totals.insert(days, t);
            }
        });
        self.call("social_leaderboard", json!({ "p_days": days }), move |s, v| {
            s.board.insert(days, serde_json::from_value(v).unwrap_or_default());
        });
    }

    pub fn open_profile(&self, id: &str) {
        self.state().profile = None;
        self.call("social_profile", json!({ "p_account": id }), |s, v| s.profile = serde_json::from_value(v).ok());
    }

    /// Send this device's listening totals (rows from `Stats::unsent`), 500 at a time.
    pub fn send_listening(&self, rows: Vec<Value>, through: u32) {
        {
            let mut s = self.state();
            if s.sending || s.me.is_none() {
                return;
            }
            s.sending = true;
        }
        let this = self.clone();
        runtime().spawn(async move {
            let mut ok = true;
            for chunk in rows.chunks(500) {
                if let Err(e) = rpc("social_listens_put", json!({ "p_secret": this.secret.as_str(), "p_rows": chunk })).await {
                    log::info!("social listens: {e:#}");
                    ok = false;
                    break;
                }
            }
            let mut s = this.state();
            s.sending = false;
            if ok {
                s.sent = Some(through);
                // What's shown now is out of date.
                s.totals.clear();
                s.board.clear();
                s.asked.clear();
            }
            drop(s);
            (this.wake)();
        });
    }

    /// Tell the server this device's name and kind, and that it's in use.
    fn hello(&self) {
        let platform = self.state().platform;
        self.call("social_hello", json!({ "p_name": device_name(), "p_platform": platform }), |_, _| {});
    }

    pub fn load_devices(&self) {
        self.call("social_devices", json!({}), |s, v| s.devices = serde_json::from_value(v).unwrap_or_default());
    }

    /// Take another device off the profile.
    pub fn remove_device(&self, id: &str) {
        self.state().devices.retain(|d| d.id != id);
        let this = self.clone();
        self.call("social_device_remove", json!({ "p_device": id }), move |_, _| later(move || this.load_devices()));
    }

    /// On a device that's already in: let the device showing `code` in.
    pub fn approve(&self, code: &str) {
        let this = self.clone();
        let code: String = code.chars().filter(char::is_ascii_digit).collect();
        self.call("social_link_approve", json!({ "p_code": code }), move |s, v| match v.as_str() {
            Some("linked") => {
                s.done = Some(crate::tr!("social-device-added").to_owned());
                later(move || this.load_devices());
            }
            Some("slow") => s.error = Some(crate::tr!("social-too-many").to_owned()),
            _ => s.error = Some(crate::tr!("social-code-bad").to_owned()),
        });
    }

    /// On a new device: a code to show, then ask every few seconds whether it was typed.
    pub fn join_with_code(&self) {
        let platform = self.state().platform;
        let this = self.clone();
        self.call("social_link_request", json!({ "p_name": device_name(), "p_platform": platform }), move |s, v| {
            let Some(code) = v.as_str().map(str::to_owned) else { return };
            s.joining = Some(Joining::Code { code: code.clone(), expired: false });
            this.watch(move |this| {
                let code = code.clone();
                async move {
                    let still = matches!(&this.state().joining, Some(Joining::Code { code: c, expired: false }) if *c == code);
                    if !still {
                        return true;
                    }
                    let answer = rpc("social_link_check", json!({ "p_secret": this.secret.as_str(), "p_code": code })).await;
                    match answer.ok().as_ref().and_then(Value::as_str) {
                        Some("linked") => {
                            this.state().done = Some(crate::tr!("social-device-joined").to_owned());
                            later(move || this.refresh());
                            true
                        }
                        Some("expired") => {
                            if let Some(Joining::Code { expired, .. }) = &mut this.state().joining {
                                *expired = true;
                            }
                            true
                        }
                        _ => false,
                    }
                }
            });
        });
    }

    /// Sign in with Google in the browser, then ask every few seconds how it went. On a
    /// device with a profile this ties the Google account to it; on a new one it brings
    /// the profile with that Google account here.
    pub fn google(&self) {
        let this = self.clone();
        let signed_in = self.state().me.is_some();
        self.call("social_google_begin", json!({}), move |s, v| {
            let Some(state) = v.as_str().map(str::to_owned) else { return };
            s.open_url = Some(format!("{GOOGLE_LOGIN}?state={state}"));
            if !signed_in {
                s.joining = Some(Joining::Google);
            }
            let started = std::time::Instant::now();
            this.watch(move |this| {
                let state = state.clone();
                async move {
                    if !signed_in && this.state().joining != Some(Joining::Google) || started.elapsed().as_secs() > 15 * 60 {
                        return true;
                    }
                    let answer = rpc("social_google_check", json!({ "p_secret": this.secret.as_str(), "p_state": state })).await;
                    let mut s = this.state();
                    match answer.ok().as_ref().and_then(Value::as_str) {
                        Some("linked") => {
                            s.done = Some(if signed_in { crate::tr!("social-google-added") } else { crate::tr!("social-device-joined") }.to_owned());
                            drop(s);
                            later(move || this.refresh());
                            true
                        }
                        Some("unknown") => {
                            s.joining = Some(Joining::GoogleNew);
                            true
                        }
                        Some("error") => {
                            s.joining = None;
                            s.error = Some(crate::tr!("social-google-failed").to_owned());
                            true
                        }
                        _ => false,
                    }
                }
            });
        });
    }

    /// Untie the Google account from the profile.
    pub fn forget_google(&self) {
        self.call("social_google_forget", json!({}), |s, v| {
            if let Ok(me) = serde_json::from_value(v) {
                s.me = Some(me);
            }
        });
    }

    pub fn stop_joining(&self) {
        self.state().joining = None;
    }

    /// Run `step` every few seconds until it says it's done, waking the page each time.
    fn watch<F, Fut>(&self, step: F)
    where
        F: Fn(Self) -> Fut + Send + 'static,
        Fut: std::future::Future<Output = bool> + Send,
    {
        let this = self.clone();
        runtime().spawn(async move {
            loop {
                tokio::time::sleep(POLL).await;
                let done = step(this.clone()).await;
                (this.wake)();
                if done {
                    break;
                }
            }
        });
    }

    pub fn register(&self, handle: &str, name: &str) {
        let this = self.clone();
        self.call("social_register", json!({ "p_handle": handle.trim().trim_start_matches('@').to_lowercase(), "p_name": name.trim() }), move |s, v| {
            s.checked = true;
            s.me = serde_json::from_value(v).ok();
            s.joining = None;
            later(move || {
                this.hello();
                this.load_feed();
                this.load_devices();
            });
        });
    }

    pub fn load_feed(&self) {
        self.call("social_feed", json!({ "p_before": null }), |s, v| s.feed = serde_json::from_value(v).unwrap_or_default());
    }

    /// My conversations. A message from someone that wasn't there before, outside the
    /// conversation open, is said in a toast.
    pub fn load_chats(&self) {
        self.call("social_chats", json!({}), |s, v| {
            let chats: Vec<Chat> = serde_json::from_value(v).unwrap_or_default();
            let newest = chats.iter().filter(|c| !c.last.mine && c.unread > 0).max_by_key(|c| c.last.id);
            if let (Some(heard), Some(c)) = (s.heard, newest)
                && c.last.id > heard
                && s.conversation.as_ref().is_none_or(|o| o.person.id != c.person.id)
            {
                s.done = Some(format!("{}: {}", c.person.name, preview(&c.last)));
            }
            let latest = chats.iter().filter(|c| !c.last.mine).map(|c| c.last.id).max().unwrap_or(0);
            s.heard = Some(latest.max(s.heard.unwrap_or(0)));
            s.chats = chats;
            s.count_unread();
        });
    }

    /// Open a conversation with someone, and what they said is seen.
    pub fn open_chat(&self, person: Person) {
        let id = person.id.clone();
        self.state().conversation = Some(Conversation { person, messages: Vec::new(), loaded: false });
        self.load_chat(&id);
    }

    pub fn close_chat(&self) {
        self.state().conversation = None;
    }

    /// The latest messages with `with`, which marks theirs as seen.
    pub fn load_chat(&self, with: &str) {
        let key = with.to_owned();
        self.call("social_chat", json!({ "p_with": with, "p_before": null }), move |s, v| {
            if let Some(c) = s.conversation.as_mut().filter(|c| c.person.id == key) {
                c.messages = serde_json::from_value(v).unwrap_or_default();
                c.loaded = true;
            }
            if let Some(c) = s.chats.iter_mut().find(|c| c.person.id == key) {
                c.unread = 0;
            }
            s.count_unread();
        });
    }

    /// Say something to someone: words, something to play, or both.
    pub fn say(&self, to: &Person, body: &str, item: Option<&Item>) {
        let this = self.clone();
        let key = to.id.clone();
        let args = json!({ "p_to": to.id, "p_body": body.trim(), "p_target_kind": item.map(|i| &i.target_kind),
            "p_target_id": item.map(|i| &i.target_id), "p_title": item.map(|i| &i.title),
            "p_subtitle": item.map(|i| &i.subtitle), "p_thumb": item.and_then(|i| i.thumb.as_ref()) });
        self.call("social_say", args, move |s, v| {
            if let (Some(c), Ok(m)) = (s.conversation.as_mut().filter(|c| c.person.id == key), serde_json::from_value::<ChatMessage>(v)) {
                c.messages.push(m);
            }
            later(move || this.load_chats());
        });
    }

    /// Take back something I said.
    pub fn unsay(&self, message: i64) {
        if let Some(c) = self.state().conversation.as_mut() {
            c.messages.retain(|m| m.id != message);
        }
        let this = self.clone();
        self.call("social_unsay", json!({ "p_message": message }), move |_, _| later(move || this.load_chats()));
    }

    /// A look for news: my conversations, and the one open if it's on screen.
    pub fn poll(&self, conversation_shown: bool) {
        let open = {
            let s = self.state();
            if s.me.is_none() {
                return;
            }
            s.conversation.as_ref().filter(|_| conversation_shown).map(|c| c.person.id.clone())
        };
        self.load_chats();
        if let Some(id) = open {
            self.load_chat(&id);
        }
    }

    pub fn load_following(&self) {
        self.call("social_following", json!({}), |s, v| s.following = serde_json::from_value(v).unwrap_or_default());
    }

    pub fn search(&self, query: &str) {
        if query.trim().chars().count() < 2 {
            self.state().search.clear();
            return;
        }
        self.call("social_search", json!({ "p_query": query.trim().trim_start_matches('@') }), |s, v| s.search = serde_json::from_value(v).unwrap_or_default());
    }

    pub fn follow(&self, person: &Person, on: bool) {
        {
            let mut guard = self.state();
            let s = &mut *guard;
            for p in s.search.iter_mut().chain(s.following.iter_mut()).chain(s.followers.iter_mut()).chain(s.suggestions.iter_mut()).filter(|p| p.id == person.id) {
                p.following = on;
            }
            if let Some(p) = s.profile.as_mut().filter(|p| p.person.id == person.id) {
                p.person.following = on;
                p.followers += if on { 1 } else { -1 };
            }
            if let Some(me) = &mut s.me {
                me.following += if on { 1 } else { -1 };
            }
        }
        let this = self.clone();
        self.call("social_follow", json!({ "p_account": person.id, "p_on": on }), move |s, _| {
            s.board.clear();
            s.asked.clear();
            later(move || {
                this.load_following();
                this.load_feed();
            });
        });
    }

    /// React to a post with `kind`, or take my reaction back with none.
    pub fn react(&self, post: i64, kind: Option<&str>) {
        each_post(&mut self.state(), post, |r| r.set(kind));
        self.call("social_react", json!({ "p_post": post, "p_kind": kind }), move |s, v| {
            if let Ok(r) = serde_json::from_value::<Reacts>(v) {
                each_post(s, post, |mine| *mine = r.clone());
            }
        });
    }

    /// Open a post with its comments.
    pub fn open_thread(&self, post: Post) {
        let id = post.id;
        self.state().thread = Some(Thread { post, comments: Vec::new(), loaded: false });
        self.load_comments(id);
    }

    pub fn close_thread(&self) {
        self.state().thread = None;
    }

    pub fn load_comments(&self, post: i64) {
        self.call("social_comments", json!({ "p_post": post }), move |s, v| {
            if let Some(t) = s.thread.as_mut().filter(|t| t.post.id == post) {
                t.comments = serde_json::from_value(v).unwrap_or_default();
                t.loaded = true;
                let shown = t.comments.iter().filter(|c| !c.hidden).count() as i64;
                each_post(s, post, |r| r.comments = shown);
            }
        });
    }

    /// Comment on a post, or reply to one of its comments.
    pub fn comment(&self, post: i64, reply_to: Option<i64>, body: &str) {
        let this = self.clone();
        self.call("social_comment", json!({ "p_post": post, "p_reply_to": reply_to, "p_body": body.trim() }), move |_, _| {
            later(move || this.load_comments(post));
        });
    }

    pub fn delete_comment(&self, post: i64, comment: i64) {
        if let Some(t) = self.state().thread.as_mut() {
            t.comments.retain(|c| c.id != comment && c.reply_to != Some(comment));
        }
        let this = self.clone();
        self.call("social_comment_delete", json!({ "p_comment": comment }), move |_, _| later(move || this.load_comments(post)));
    }

    /// Hide a comment on my post from everyone else, or show it again.
    pub fn hide_comment(&self, comment: i64, hidden: bool) {
        if let Some(c) = self.state().thread.as_mut().and_then(|t| t.comments.iter_mut().find(|c| c.id == comment)) {
            c.hidden = hidden;
        }
        self.call("social_comment_hide", json!({ "p_comment": comment, "p_hidden": hidden }), |_, _| {});
    }

    /// Block someone, or unblock them. Blocking ends the follows both ways.
    pub fn block(&self, person: &Person, on: bool) {
        {
            let mut guard = self.state();
            let s = &mut *guard;
            if let Some(p) = s.profile.as_mut().filter(|p| p.person.id == person.id) {
                p.blocked = on;
                if on {
                    p.person.following = false;
                    p.follows_you = false;
                }
            }
            if on {
                s.feed.retain(|p| p.author.id != person.id);
                s.following.retain(|p| p.id != person.id);
                s.followers.retain(|p| p.id != person.id);
                s.suggestions.retain(|p| p.id != person.id);
                s.search.retain(|p| p.id != person.id);
                if let Some(t) = s.thread.as_mut() {
                    t.comments.retain(|c| c.author.id != person.id);
                }
            } else {
                s.blocked.retain(|p| p.id != person.id);
            }
        }
        let this = self.clone();
        let id = person.id.clone();
        self.call("social_block", json!({ "p_account": person.id, "p_on": on }), move |s, _| {
            s.done = Some(if on { crate::tr!("social-blocked-done") } else { crate::tr!("social-unblocked-done") }.to_owned());
            s.board.clear();
            s.asked.clear();
            let reopen = s.profile.as_ref().is_some_and(|p| p.person.id == id);
            later(move || {
                this.refresh();
                if reopen {
                    this.call("social_profile", json!({ "p_account": id }), |s, v| s.profile = serde_json::from_value(v).ok());
                }
            });
        });
    }

    pub fn load_blocked(&self) {
        self.call("social_blocked", json!({}), |s, v| s.blocked = serde_json::from_value(v).unwrap_or_default());
    }

    /// Report someone, or one of their posts or comments, to whoever looks after the service.
    pub fn report(&self, account: &str, post: Option<i64>, comment: Option<i64>, reason: &str) {
        self.call("social_report", json!({ "p_account": account, "p_post": post, "p_comment": comment, "p_reason": reason, "p_note": null }), |s, _| {
            s.done = Some(crate::tr!("social-report-done").to_owned());
        });
    }

    pub fn update(&self, name: Option<&str>, show_listening: Option<bool>, searchable: Option<bool>) {
        self.call("social_update", json!({ "p_name": name, "p_avatar": null, "p_show_listening": show_listening, "p_searchable": searchable }), |s, v| {
            if let Ok(me) = serde_json::from_value(v) {
                s.me = Some(me);
            }
        });
    }

    /// A new profile picture: a square 160 px JPEG made from the picture picked.
    pub fn set_avatar(&self, picture: PathBuf) {
        let this = self.clone();
        std::thread::spawn(move || {
            let avatar = std::fs::read(&picture).ok().and_then(|b| image::load_from_memory(&b).ok()).and_then(|img| {
                let img = img.resize_to_fill(160, 160, image::imageops::FilterType::Triangle).to_rgb8();
                let mut out = std::io::Cursor::new(Vec::new());
                image::codecs::jpeg::JpegEncoder::new_with_quality(&mut out, 78).encode_image(&img).ok()?;
                use base64::Engine as _;
                Some(base64::engine::general_purpose::STANDARD.encode(out.into_inner()))
            });
            // Android's picker hands over a copy; a computer's is the user's own file.
            #[cfg(target_os = "android")]
            let _ = std::fs::remove_file(&picture);
            match avatar {
                Some(a) => this.call("social_update", json!({ "p_name": null, "p_avatar": a, "p_show_listening": null, "p_searchable": null }), |s, v| {
                    if let Ok(me) = serde_json::from_value(v) {
                        s.me = Some(me);
                    }
                }),
                None => {
                    this.state().error = Some(crate::tr!("social-photo-failed").to_owned());
                    (this.wake)();
                }
            }
        });
    }

    /// A song played long enough to count goes to the friends' feed.
    pub fn post_listen(&self, track: &crate::model::Track) {
        if self.state().me.as_ref().is_none_or(|m| !m.show_listening) {
            return;
        }
        let artist = track.artists.first().map(|a| a.name.clone()).unwrap_or_default();
        let thumb = track.thumbs.iter().min_by_key(|t| t.width.abs_diff(226)).map(|t| t.url.clone());
        self.call("social_post", json!({ "p_kind": "listen", "p_target_kind": "song", "p_target_id": track.id,
            "p_title": track.title, "p_subtitle": artist, "p_thumb": thumb, "p_note": null }), |_, _| {});
    }

    /// Share a song, playlist or album to the feed, with a line about it.
    pub fn share(&self, item: &Item) {
        let this = self.clone();
        self.call("social_post", json!({ "p_kind": "share", "p_target_kind": item.target_kind, "p_target_id": item.target_id,
            "p_title": item.title, "p_subtitle": item.subtitle, "p_thumb": item.thumb, "p_note": item.note }), move |s, _| {
            s.done = Some(crate::tr!("social-shared").to_owned());
            later(move || this.load_feed());
        });
    }

    /// Send a song, playlist or album to someone followed.
    pub fn send(&self, to: &Person, item: &Item) {
        let name = to.name.clone();
        let this = self.clone();
        self.call("social_say", json!({ "p_to": to.id, "p_body": item.note.as_deref().unwrap_or(""), "p_target_kind": item.target_kind,
            "p_target_id": item.target_id, "p_title": item.title, "p_subtitle": item.subtitle, "p_thumb": item.thumb }), move |s, _| {
            s.done = Some(crate::tr!("social-sent", name = name.as_str()));
            later(move || this.load_chats());
        });
    }

    /// Say where I'm listening (one of `MOMENTS`), or that I'm not anywhere in particular.
    /// What I play then goes into that moment's mix.
    pub fn set_moment(&self, moment: Option<&str>) {
        if let Some(me) = &mut self.state().me {
            me.moment = moment.map(str::to_owned);
        }
        self.call("social_moment", json!({ "p_moment": moment }), |s, _| {
            s.mixes.clear();
            s.mixes_asked.clear();
        });
    }

    /// The friends' mix for `moment`, asking the server the first time.
    pub fn mix(&self, moment: &str) -> Option<Mix> {
        let ask = self.state().mixes_asked.insert(moment.to_owned());
        if ask {
            let key = moment.to_owned();
            self.call("social_moment_mix", json!({ "p_moment": moment }), move |s, v| {
                s.mixes.insert(key, serde_json::from_value(v).unwrap_or_default());
            });
        }
        self.state().mixes.get(moment).cloned()
    }

    /// Ask for the marks on `song` once while it plays: mine and the people I follow.
    pub fn marks_for(&self, song: &str) {
        {
            let mut s = self.state();
            if s.me.is_none() || s.marks_asked.as_deref() == Some(song) {
                return;
            }
            s.marks_asked = Some(song.to_owned());
            s.marks = None;
        }
        self.load_marks(song);
    }

    fn load_marks(&self, song: &str) {
        let key = song.to_owned();
        self.call("social_marks", json!({ "p_song": song }), move |s, v| {
            if s.marks_asked.as_deref() == Some(key.as_str()) {
                s.marks = Some((key, serde_json::from_value(v).unwrap_or_default()));
            }
        });
    }

    /// React at `at` seconds into `song`, with a short note if there is one.
    pub fn add_mark(&self, song: &str, at: u32, kind: &str, note: &str) {
        let this = self.clone();
        let key = song.to_owned();
        let note = note.trim();
        self.call("social_mark", json!({ "p_song": song, "p_at": at, "p_kind": kind, "p_note": (!note.is_empty()).then_some(note) }), move |s, _| {
            s.done = Some(crate::tr!("mark-posted", time = crate::ui::fmt_time(at)));
            later(move || this.load_marks(&key));
        });
    }

    pub fn delete_mark(&self, mark: i64) {
        if let Some((_, marks)) = self.state().marks.as_mut() {
            marks.retain(|m| m.id != mark);
        }
        self.call("social_mark_delete", json!({ "p_mark": mark }), |_, _| {});
    }

    /// Delete the profile and all it posted, sent and followed, here and on the server.
    pub fn delete(&self) {
        self.call("social_delete", json!({}), |s, _| {
            *s = State { checked: true, platform: s.platform, ..State::default() };
        });
    }
}

/// What this device is called, for the list of devices.
fn device_name() -> String {
    #[cfg(target_os = "android")]
    return crate::android::device_name();
    #[cfg(not(target_os = "android"))]
    {
        let name = std::env::var("COMPUTERNAME")
            .or_else(|_| std::env::var("HOSTNAME"))
            .ok()
            .or_else(|| std::fs::read_to_string("/etc/hostname").ok())
            .map(|n| n.trim().to_owned())
            .filter(|n| !n.is_empty());
        name.unwrap_or_else(|| crate::tr!("social-device-computer").to_owned())
    }
}

impl State {
    /// Unread messages, from the conversations.
    fn count_unread(&mut self) {
        let unread = self.chats.iter().map(|c| c.unread).sum();
        if let Some(me) = &mut self.me {
            me.unread = unread;
        }
    }
}

/// A message in a line: its words, or what it sent to play.
pub fn preview(m: &ChatMessage) -> String {
    match (&m.body, &m.item) {
        (Some(b), _) => b.clone(),
        (None, Some(i)) => format!("♪ {}", i.title),
        (None, None) => String::new(),
    }
}

/// `f` on a post's reactions wherever it shows: the feed, the profile open, the thread.
fn each_post(s: &mut State, id: i64, mut f: impl FnMut(&mut Reacts)) {
    for p in s.feed.iter_mut().filter(|p| p.id == id) {
        f(&mut p.reacts);
    }
    for p in s.profile.iter_mut().flat_map(|p| p.posts.iter_mut().flatten()).filter(|p| p.id == id) {
        f(&mut p.reacts);
    }
    if let Some(t) = s.thread.as_mut().filter(|t| t.post.id == id) {
        f(&mut t.post.reacts);
    }
}

/// The server's refusals, as the person would say them.
fn friendly(e: &str) -> String {
    if e.contains("accounts_handle_key") || e.contains("duplicate key") {
        crate::tr!("social-handle-taken").to_owned()
    } else if e.contains("accounts_handle_check") {
        crate::tr!("social-handle-rules").to_owned()
    } else if e.contains("cannot talk") {
        crate::tr!("chat-cannot-talk").to_owned()
    } else if e.contains("too many") {
        crate::tr!("social-too-many").to_owned()
    } else {
        crate::tr!("social-offline").to_owned()
    }
}
