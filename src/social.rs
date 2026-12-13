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

#[derive(Clone, Debug, Deserialize)]
pub struct Post {
    pub id: i64,
    pub kind: String,
    #[serde(flatten)]
    pub item: Item,
    pub at: i64,
    pub author: Person,
    pub hearts: i64,
    pub hearted: bool,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Message {
    #[serde(flatten)]
    pub item: Item,
    pub at: i64,
    pub unread: bool,
    pub from: Person,
}

/// What the Friends page shows, filled in by the requests as they answer.
#[derive(Default)]
pub struct State {
    /// The profile, once the server answered (None then means there's none yet).
    pub me: Option<Me>,
    pub checked: bool,
    pub feed: Vec<Post>,
    pub inbox: Vec<Message>,
    pub following: Vec<Person>,
    pub search: Vec<Person>,
    pub devices: Vec<Device>,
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
            if s.me.is_some() {
                s.joining = None;
                later(move || {
                    this.hello();
                    this.load_feed();
                    this.load_inbox();
                    this.load_following();
                    this.load_devices();
                });
            }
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

    pub fn load_inbox(&self) {
        self.call("social_inbox", json!({}), |s, v| {
            s.inbox = serde_json::from_value(v).unwrap_or_default();
            if let Some(me) = &mut s.me {
                me.unread = 0;
            }
        });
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
            for p in s.search.iter_mut().chain(s.following.iter_mut()).filter(|p| p.id == person.id) {
                p.following = on;
            }
            if let Some(me) = &mut s.me {
                me.following += if on { 1 } else { -1 };
            }
        }
        let this = self.clone();
        self.call("social_follow", json!({ "p_account": person.id, "p_on": on }), move |_, _| {
            later(move || {
                this.load_following();
                this.load_feed();
            });
        });
    }

    pub fn heart(&self, post: i64, on: bool) {
        if let Some(p) = self.state().feed.iter_mut().find(|p| p.id == post) {
            p.hearted = on;
            p.hearts += if on { 1 } else { -1 };
        }
        self.call("social_heart", json!({ "p_post": post, "p_on": on }), |_, _| {});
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
        self.call("social_send", json!({ "p_to": to.id, "p_target_kind": item.target_kind, "p_target_id": item.target_id,
            "p_title": item.title, "p_subtitle": item.subtitle, "p_thumb": item.thumb, "p_note": item.note }), move |s, _| {
            s.done = Some(crate::tr!("social-sent", name = name.as_str()));
        });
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

/// The server's refusals, as the person would say them.
fn friendly(e: &str) -> String {
    if e.contains("accounts_handle_key") || e.contains("duplicate key") {
        crate::tr!("social-handle-taken").to_owned()
    } else if e.contains("accounts_handle_check") {
        crate::tr!("social-handle-rules").to_owned()
    } else if e.contains("too many") {
        crate::tr!("social-too-many").to_owned()
    } else {
        crate::tr!("social-offline").to_owned()
    }
}
