//! Updates for the phone app. Its releases on GitHub say which `versionCode` they carry
//! (a line "versionCode: N" in their notes); the newest one above the installed app's is
//! offered on Home. A tap downloads its APK inside the app, showing how far it got, and
//! hands it to Android's installer. Signed with the same key, it installs over this one
//! and keeps everything: sign-in, downloads, the ranking.

use std::path::PathBuf;
use std::sync::{Mutex, Once};

const RELEASES: &str = "https://api.github.com/repos/chrisdacostta/ytm-rs-android/releases?per_page=10";

/// A newer release: its name, its APK's download link and size.
#[derive(Clone, Debug, PartialEq)]
pub struct Available {
    pub version: String,
    pub url: String,
    pub size: u64,
}

/// Where an update is at.
#[derive(Clone, Debug, PartialEq)]
pub enum Status {
    /// Nothing newer, or not looked yet.
    None,
    Available(Available),
    /// Downloading, from 0 to 1.
    Downloading(Available, f32),
    /// Handed to Android's installer, which asks to confirm. Another tap asks again.
    Installing(Available, PathBuf),
    /// The download or the install couldn't go on; a tap tries again.
    Failed(Available, String),
}

static STATUS: Mutex<Status> = Mutex::new(Status::None);
static STARTED: Once = Once::new();

fn folder() -> PathBuf {
    super::data_dir().join("updates")
}

fn set(status: Status) {
    *STATUS.lock().unwrap() = status;
}

pub fn status() -> Status {
    STATUS.lock().unwrap().clone()
}

fn runtime() -> Option<tokio::runtime::Runtime> {
    tokio::runtime::Builder::new_current_thread().enable_all().build().ok()
}

fn client() -> anyhow::Result<reqwest::Client> {
    Ok(crate::proxy::apply(reqwest::Client::builder())
        .user_agent(concat!("ytm-rs/", env!("CARGO_PKG_VERSION")))
        .connect_timeout(std::time::Duration::from_secs(10))
        .build()?)
}

/// Look for a newer release once, in the background; `wake` redraws when one is found.
/// An APK left from an earlier update is installed by now, so it goes.
pub fn check_once(wake: impl Fn() + Send + 'static) {
    STARTED.call_once(|| {
        std::thread::spawn(move || {
            let _ = std::fs::remove_dir_all(folder());
            let Some(installed) = super::version_code() else { return };
            let Some(rt) = runtime() else { return };
            let fetch = async {
                let resp = crate::update::github_api(&client()?, RELEASES).await?;
                anyhow::Ok(resp.json::<serde_json::Value>().await?)
            };
            match rt.block_on(fetch) {
                Ok(releases) => {
                    if let Some(found) = pick(&releases, installed) {
                        set(Status::Available(found));
                        wake();
                    }
                }
                Err(e) => log::info!("update check: {e:#}"),
            }
        });
    });
}

/// Download the update and hand it to the installer, or ask the installer again.
pub fn start(wake: impl Fn() + Send + Sync + 'static) {
    let found = match status() {
        Status::Installing(_, path) => {
            if let Err(why) = super::install_update(&path) {
                log::warn!("update install: {why}");
            }
            return;
        }
        Status::Available(a) | Status::Failed(a, _) => a,
        Status::None | Status::Downloading(..) => return,
    };
    set(Status::Downloading(found.clone(), 0.0));
    wake();
    std::thread::spawn(move || {
        let Some(rt) = runtime() else { return };
        let path = folder().join("update.apk");
        let result = rt.block_on(download(&found, &path, &wake));
        match result.map_err(|e| format!("{e:#}")).and_then(|()| super::install_update(&path)) {
            Ok(()) => set(Status::Installing(found, path)),
            Err(why) => {
                log::warn!("update: {why}");
                set(Status::Failed(found, why));
            }
        }
        wake();
    });
}

async fn download(found: &Available, path: &std::path::Path, wake: &(impl Fn() + Send + Sync)) -> anyhow::Result<()> {
    use std::io::Write;
    std::fs::create_dir_all(folder())?;
    let mut resp = client()?.get(&found.url).send().await?.error_for_status()?;
    let total = resp.content_length().unwrap_or(found.size).max(1);
    let part = path.with_extension("part");
    let mut file = std::io::BufWriter::new(std::fs::File::create(&part)?);
    let (mut got, mut shown) = (0_u64, 0.0_f32);
    while let Some(chunk) = resp.chunk().await? {
        file.write_all(&chunk)?;
        got += chunk.len() as u64;
        let p = (got as f32 / total as f32).min(1.0);
        // Redraw at each whole percent, not for every chunk.
        if p - shown >= 0.01 {
            shown = p;
            set(Status::Downloading(found.clone(), p));
            wake();
        }
    }
    file.flush()?;
    drop(file);
    if found.size > 0 && got != found.size {
        anyhow::bail!("the download stopped at {got} of {} bytes", found.size);
    }
    std::fs::rename(&part, path)?;
    Ok(())
}

/// The newest published release with an APK whose versionCode is above `installed`.
fn pick(releases: &serde_json::Value, installed: u64) -> Option<Available> {
    releases.as_array()?.iter()
        .filter(|r| !r["draft"].as_bool().unwrap_or(false))
        .filter_map(|r| {
            let code = r["body"].as_str()?.lines()
                .find_map(|l| l.trim().strip_prefix("versionCode:"))?.trim().parse::<u64>().ok()?;
            let asset = r["assets"].as_array()?.iter()
                .find(|a| a["name"].as_str().is_some_and(|n| n.ends_with(".apk")))?;
            let url = asset["browser_download_url"].as_str()?.to_owned();
            let size = asset["size"].as_u64().unwrap_or(0);
            let version = r["name"].as_str().or(r["tag_name"].as_str()).unwrap_or_default().to_owned();
            Some((code, Available { version, url, size }))
        })
        .filter(|(code, _)| *code > installed)
        .max_by_key(|(code, _)| *code)
        .map(|(_, a)| a)
}
