//! Updates for the phone app. Its releases on GitHub say which `versionCode` they carry
//! (a line "versionCode: N" in their notes); the newest one above the installed app's is
//! offered on Home, and tapping it downloads its APK in the browser. Signed with the same
//! key, it installs over this one and keeps everything: sign-in, downloads, the ranking.

use std::sync::{Mutex, Once};

const RELEASES: &str = "https://api.github.com/repos/chrisdacostta/ytm-rs-android/releases?per_page=10";

/// A newer release: its name and its APK's download link.
#[derive(Clone, Debug, PartialEq)]
pub struct Available {
    pub version: String,
    pub url: String,
}

static FOUND: Mutex<Option<Available>> = Mutex::new(None);
static STARTED: Once = Once::new();

/// Look for a newer release once, in the background; `wake` redraws when one is found.
pub fn check_once(wake: impl Fn() + Send + 'static) {
    STARTED.call_once(|| {
        std::thread::spawn(move || {
            let Some(installed) = super::version_code() else { return };
            let Ok(rt) = tokio::runtime::Builder::new_current_thread().enable_all().build() else { return };
            let fetch = async {
                let http = crate::proxy::apply(reqwest::Client::builder())
                    .user_agent(concat!("ytm-rs/", env!("CARGO_PKG_VERSION")))
                    .connect_timeout(std::time::Duration::from_secs(10))
                    .build()?;
                let resp = crate::update::github_api(&http, RELEASES).await?;
                anyhow::Ok(resp.json::<serde_json::Value>().await?)
            };
            match rt.block_on(fetch) {
                Ok(releases) => {
                    if let Some(found) = pick(&releases, installed) {
                        *FOUND.lock().unwrap() = Some(found);
                        wake();
                    }
                }
                Err(e) => log::info!("update check: {e:#}"),
            }
        });
    });
}

pub fn available() -> Option<Available> {
    FOUND.lock().unwrap().clone()
}

/// The newest published release with an APK whose versionCode is above `installed`.
fn pick(releases: &serde_json::Value, installed: u64) -> Option<Available> {
    releases.as_array()?.iter()
        .filter(|r| !r["draft"].as_bool().unwrap_or(false))
        .filter_map(|r| {
            let code = r["body"].as_str()?.lines()
                .find_map(|l| l.trim().strip_prefix("versionCode:"))?.trim().parse::<u64>().ok()?;
            let url = r["assets"].as_array()?.iter()
                .find(|a| a["name"].as_str().is_some_and(|n| n.ends_with(".apk")))?["browser_download_url"].as_str()?.to_owned();
            let version = r["name"].as_str().or(r["tag_name"].as_str()).unwrap_or_default().to_owned();
            Some((code, Available { version, url }))
        })
        .filter(|(code, _)| *code > installed)
        .max_by_key(|(code, _)| *code)
        .map(|(_, a)| a)
}
