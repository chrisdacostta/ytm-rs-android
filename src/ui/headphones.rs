//! Settings per headphone: on a phone the app sees what the music plays through
//! (the speaker, a cable, USB or Bluetooth, a car's included) and remembers the
//! equalizer, volume normalization and high-quality audio for each. When one connects,
//! what was set for it comes back on its own.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::App;
use crate::audio::{Normalize, eq::Gains};

/// What sound settings mean for one output.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub(super) struct Profile {
    eq_on: bool,
    eq_gains: Gains,
    /// `Normalize::key`.
    normalize: String,
    high_quality: bool,
}

/// What the music plays through: its kind ("speaker", "wired", "usb" or "bluetooth")
/// and the name it gives itself (empty for a cable).
pub(super) type Output = (String, String);

#[derive(Default)]
pub(super) struct Headphones {
    /// Remember and bring back settings per output.
    pub on: bool,
    pub profiles: BTreeMap<String, Profile>,
    /// What plays the music now, once known.
    pub output: Option<Output>,
    polled: Option<f64>,
}

/// Outputs asked about every this many seconds: connecting one is rare, and it
/// takes a moment anyway.
const POLL_SECS: f64 = 2.0;

fn key((kind, name): &Output) -> String {
    format!("{kind}:{name}")
}

impl Headphones {
    /// As saved: on/off and the profiles as JSON.
    pub fn load(on: Option<String>, profiles: Option<String>) -> Self {
        Self {
            on: on.is_none_or(|v| v == "1"),
            profiles: profiles.and_then(|p| serde_json::from_str(&p).ok()).unwrap_or_default(),
            ..Self::default()
        }
    }

    pub fn profiles_json(&self) -> String {
        serde_json::to_string(&self.profiles).unwrap_or_default()
    }
}

/// An output's name to show: its own, with its kind, or just the kind.
pub(super) fn label((kind, name): &Output) -> String {
    let kind = match kind.as_str() {
        "wired" => crate::tr!("output-wired"),
        "usb" => crate::tr!("output-usb"),
        "bluetooth" => crate::tr!("output-bluetooth"),
        _ => crate::tr!("output-speaker"),
    };
    if name.is_empty() { kind.to_owned() } else { format!("{name} · {kind}") }
}

impl App {
    fn sound_profile(&self) -> Profile {
        Profile {
            eq_on: self.eq_on,
            eq_gains: self.eq_gains,
            normalize: self.normalize.key().to_owned(),
            high_quality: self.high_quality,
        }
    }

    fn apply_sound_profile(&mut self, p: &Profile) {
        if (self.eq_on, self.eq_gains) != (p.eq_on, p.eq_gains) {
            self.eq_on = p.eq_on;
            self.eq_gains = p.eq_gains;
            self.set_eq();
        }
        let normalize = Normalize::from_key(&p.normalize);
        if normalize != self.normalize {
            self.normalize = normalize;
            self.audio.set_normalize(normalize);
        }
        if p.high_quality != self.high_quality {
            self.high_quality = p.high_quality;
            self.backend.set_high_quality(p.high_quality);
        }
    }

    /// Every frame: notice another output and bring back its settings, then keep what
    /// is set now as the settings of the output playing.
    pub(super) fn sync_headphones(&mut self, now: f64) {
        if self.headphones.polled.is_none_or(|t| now - t >= POLL_SECS) {
            self.headphones.polled = Some(now);
            if let Some(out) = current_output() {
                self.output_changed(out);
            }
        }
        if !self.headphones.on {
            return;
        }
        let Some(out) = &self.headphones.output else { return };
        let k = key(out);
        let now = self.sound_profile();
        if self.headphones.profiles.get(&k) != Some(&now) {
            self.headphones.profiles.insert(k, now);
        }
    }

    fn output_changed(&mut self, out: Output) {
        if self.headphones.output.as_ref() == Some(&out) {
            return;
        }
        // At start there's no news to tell: the settings just come back quietly.
        let first = self.headphones.output.is_none();
        let saved = self.headphones.profiles.get(&key(&out)).cloned();
        let name = label(&out);
        self.headphones.output = Some(out);
        if !self.headphones.on {
            return;
        }
        match saved {
            Some(p) if p != self.sound_profile() => {
                self.apply_sound_profile(&p);
                if !first {
                    self.toast(crate::tr!("output-profile-applied", name = name));
                }
            }
            _ if !first => self.toast(crate::tr!("output-now", name = name)),
            _ => {}
        }
    }
}

#[cfg(target_os = "android")]
fn current_output() -> Option<Output> {
    crate::android::audio_output()
}

#[cfg(not(target_os = "android"))]
fn current_output() -> Option<Output> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn profiles_survive_a_save_and_names_read_well() {
        let mut h = Headphones::load(None, None);
        assert!(h.on, "on unless turned off");
        h.profiles.insert(
            key(&("bluetooth".into(), "Buds".into())),
            Profile { eq_on: true, eq_gains: [1.0; 10], normalize: "quiet".into(), high_quality: true },
        );
        let back = Headphones::load(Some("0".into()), Some(h.profiles_json()));
        assert!(!back.on);
        assert_eq!(back.profiles, h.profiles);
        assert!(label(&("bluetooth".into(), "Buds".into())).starts_with("Buds · "));
        assert!(!label(&("wired".into(), String::new())).contains('·'));
    }
}
