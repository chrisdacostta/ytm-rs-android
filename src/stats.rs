//! Listening stats (beta): how long each song has played, day by day, kept on the device
//! only (`listening-stats.json` in the data folder). The Stats page sums it for a period:
//! time listened, plays, and the songs and artists heard most.

use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

const FILE: &str = "listening-stats.json";
/// A song counts as played once it has played this long in one go.
const PLAY_SECS: f64 = 30.0;
/// Saved at most this often while music plays, so little is lost if the app is closed.
const SAVE_EVERY: f64 = 30.0;

#[derive(Clone, Default, Serialize, Deserialize)]
pub struct Meta {
    pub title: String,
    pub artist: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub artist_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub thumb: Option<String>,
}

#[derive(Clone, Copy, Default, Serialize, Deserialize)]
pub struct Day {
    pub secs: f64,
    pub plays: u32,
}

#[derive(Default, Serialize, Deserialize)]
struct Data {
    /// Each song's title and artist, by video id.
    songs: HashMap<String, Meta>,
    /// Days since 1970 (UTC) → video id → time and plays that day.
    days: BTreeMap<u32, HashMap<String, Day>>,
    /// With a Friends profile: the day up to which the server has this device's totals.
    #[serde(default)]
    sent: u32,
}

/// The song being heard now: what's been counted of it since it started.
struct Current {
    generation: u64,
    id: String,
    secs: f64,
    /// Where in the song it was at the last tick, in seconds.
    pos: f64,
    counted: bool,
}

pub struct Stats {
    path: PathBuf,
    data: Data,
    current: Option<Current>,
    unsaved: f64,
}

/// A period the page sums over.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Period {
    Week,
    #[default]
    Month,
    All,
}

impl Period {
    pub const ALL: [Self; 3] = [Self::Week, Self::Month, Self::All];

    fn days(self) -> Option<u32> {
        match self {
            Self::Week => Some(7),
            Self::Month => Some(30),
            Self::All => None,
        }
    }
}

pub struct Ranked {
    /// The song's video id.
    pub id: String,
    pub meta: Meta,
    pub secs: f64,
    pub plays: u32,
}

#[derive(Default)]
pub struct Summary {
    pub secs: f64,
    pub plays: u32,
    pub songs: usize,
    pub artists: usize,
    pub days_listened: usize,
    pub top_songs: Vec<Ranked>,
    /// Artist name, seconds, plays, and one of their songs' covers.
    pub top_artists: Vec<(String, f64, u32, Option<String>)>,
    /// Seconds a day, oldest first, for the period's chart (the last 7 or 30 days).
    pub daily: Vec<f64>,
}

pub fn today() -> u32 {
    (crate::unix_secs() / 86_400) as u32
}

impl Stats {
    pub fn load(dir: &Path) -> Self {
        let path = dir.join(FILE);
        let data = std::fs::read(&path).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default();
        Self { path, data, current: None, unsaved: 0.0 }
    }

    /// `heard`: the song playing now, the play's generation and the position in it (s),
    /// or `None` while nothing plays (paused, buffering, stopped). `wall`: seconds since
    /// the last call. What counts is how far the song moved on, up to the time that
    /// passed: a seek ahead isn't listening, and a while asleep in the background is.
    /// True when this call counted the song as played.
    pub fn tick(&mut self, heard: Option<(u64, &crate::model::Track, f64)>, wall: f64) -> bool {
        let Some((generation, track, pos)) = heard else { return false };
        let fresh = self.current.as_ref().is_none_or(|c| c.generation != generation || c.id != track.id);
        if fresh {
            self.current = Some(Current { generation, id: track.id.clone(), secs: 0.0, pos, counted: false });
        }
        let current = self.current.as_mut().expect("set above");
        let dt = if fresh { 0.0 } else { (pos - current.pos).clamp(0.0, wall.max(0.0)) };
        current.pos = pos;
        if fresh {
            let meta = self.data.songs.entry(track.id.clone()).or_default();
            meta.title.clone_from(&track.title);
            meta.artist = track.artists.first().map(|a| a.name.clone()).unwrap_or_default();
            meta.artist_id = track.artists.first().and_then(|a| a.id.clone());
            if let Some(t) = track.thumbs.iter().min_by_key(|t| t.width.abs_diff(120)) {
                meta.thumb = Some(t.url.clone());
            }
        }
        if dt <= 0.0 {
            return false;
        }
        let current = self.current.as_mut().expect("set above");
        current.secs += dt;
        let day = self.data.days.entry(today()).or_default().entry(track.id.clone()).or_default();
        day.secs += dt;
        let played = !current.counted && current.secs >= PLAY_SECS;
        if played {
            current.counted = true;
            day.plays += 1;
        }
        self.unsaved += dt;
        if self.unsaved >= SAVE_EVERY {
            self.save();
        }
        played
    }

    pub fn save(&mut self) {
        if self.unsaved <= 0.0 {
            return;
        }
        self.unsaved = 0.0;
        let tmp = self.path.with_extension("json.tmp");
        let r = serde_json::to_vec(&self.data).map_err(anyhow::Error::from)
            .and_then(|b| std::fs::write(&tmp, b).map_err(Into::into))
            .and_then(|()| std::fs::rename(&tmp, &self.path).map_err(Into::into));
        if let Err(e) = r {
            log::warn!("stats: couldn't save: {e:#}");
        }
    }

    /// This device's totals the Friends server may not have yet: every day from the day
    /// before the last one sent (it may have grown since), as rows for
    /// `social_listens_put`, and the day they reach.
    pub fn unsent(&self) -> (Vec<serde_json::Value>, u32) {
        let from = self.data.sent.saturating_sub(1);
        let rows = self.data.days.range(from..).flat_map(|(day, songs)| {
            songs.iter().filter(|(_, d)| d.secs >= 1.0).map(move |(id, d)| {
                let meta = self.data.songs.get(id).cloned().unwrap_or_default();
                serde_json::json!({ "day": day, "song": id, "secs": (d.secs * 10.0).round() / 10.0, "plays": d.plays,
                    "title": meta.title, "artist": meta.artist, "artist_id": meta.artist_id, "thumb": meta.thumb })
            })
        }).collect();
        (rows, today())
    }

    /// The server has the totals up to `day`.
    pub fn sent(&mut self, day: u32) {
        if self.data.sent != day {
            self.data.sent = day;
            self.unsaved = self.unsaved.max(f64::MIN_POSITIVE);
            self.save();
        }
    }

    pub fn clear(&mut self) {
        self.data = Data::default();
        self.current = None;
        self.unsaved = 0.0;
        let _ = std::fs::remove_file(&self.path);
    }

    pub fn summary(&self, period: Period) -> Summary {
        let today = today();
        let from = period.days().map_or(0, |n| today.saturating_sub(n - 1));
        let mut songs: HashMap<&str, (f64, u32)> = HashMap::new();
        let mut out = Summary::default();
        for tracks in self.data.days.range(from..).map(|(_, t)| t) {
            let mut any = false;
            for (id, d) in tracks {
                let s = songs.entry(id).or_default();
                s.0 += d.secs;
                s.1 += d.plays;
                out.secs += d.secs;
                out.plays += d.plays;
                any |= d.secs >= 1.0;
            }
            out.days_listened += usize::from(any);
        }
        let chart = period.days().unwrap_or(30);
        out.daily = (0..chart).rev().map(|back| {
            self.data.days.get(&today.saturating_sub(back)).map_or(0.0, |t| t.values().map(|d| d.secs).sum())
        }).collect();
        let mut artists: HashMap<String, (f64, u32, Option<String>)> = HashMap::new();
        let mut ranked: Vec<Ranked> = songs.into_iter().filter(|(_, (secs, _))| *secs >= 1.0).map(|(id, (secs, plays))| {
            let meta = self.data.songs.get(id).cloned().unwrap_or_default();
            if !meta.artist.is_empty() {
                let a = artists.entry(meta.artist.clone()).or_default();
                a.0 += secs;
                a.1 += plays;
                if a.2.is_none() {
                    a.2.clone_from(&meta.thumb);
                }
            }
            Ranked { id: id.to_owned(), meta, secs, plays }
        }).collect();
        out.songs = ranked.len();
        out.artists = artists.len();
        ranked.sort_by(|a, b| b.plays.cmp(&a.plays).then(b.secs.total_cmp(&a.secs)));
        ranked.truncate(10);
        out.top_songs = ranked;
        let mut artists: Vec<_> = artists.into_iter().map(|(name, (secs, plays, thumb))| (name, secs, plays, thumb)).collect();
        artists.sort_by(|a, b| b.1.total_cmp(&a.1));
        artists.truncate(5);
        out.top_artists = artists;
        out
    }
}

/// "12 h 05 min", "35 min", "40 s".
pub fn duration_label(secs: f64) -> String {
    let secs = secs.max(0.0) as u64;
    let (h, m) = (secs / 3600, secs % 3600 / 60);
    if h > 0 {
        format!("{h} h {m:02} min")
    } else if m > 0 {
        format!("{m} min")
    } else {
        format!("{secs} s")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn track(id: &str, artist: &str) -> crate::model::Track {
        crate::model::Track {
            id: id.into(),
            title: format!("Song {id}"),
            artists: vec![crate::model::Link { name: artist.into(), id: None }],
            ..Default::default()
        }
    }

    #[test]
    fn time_plays_and_tops_add_up() {
        let dir = std::env::temp_dir().join(format!("ytm-stats-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let mut s = Stats::load(&dir);
        s.clear();
        let (a, b) = (track("a", "X"), track("b", "Y"));
        // 40 s of a (a play), then 10 s of b (not yet a play), then a again: a second play.
        for i in 0..=40 {
            s.tick(Some((1, &a, i as f64)), 1.0);
        }
        for i in 0..=10 {
            s.tick(Some((2, &b, i as f64)), 1.0);
        }
        // Paused: nothing counts.
        s.tick(None, 1.0);
        for i in 0..=31 {
            s.tick(Some((3, &a, i as f64)), 1.0);
        }
        let sum = s.summary(Period::Week);
        assert_eq!(sum.secs.round() as u32, 81);
        assert_eq!(sum.plays, 2);
        assert_eq!(sum.songs, 2);
        assert_eq!(sum.artists, 2);
        assert_eq!(sum.top_songs[0].meta.title, "Song a");
        assert_eq!(sum.top_artists[0].0, "X");
        assert_eq!(sum.daily.len(), 7);
        s.save();
        let again = Stats::load(&dir);
        assert_eq!(again.summary(Period::All).plays, 2);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_seek_ahead_is_not_listening_but_time_asleep_is() {
        let dir = std::env::temp_dir().join(format!("ytm-stats-gap-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let mut s = Stats::load(&dir);
        s.clear();
        let a = track("a", "X");
        s.tick(Some((1, &a, 0.0)), 0.0);
        // Seeked a minute ahead in a frame.
        s.tick(Some((1, &a, 60.0)), 0.016);
        assert!(s.summary(Period::All).secs < 0.1);
        // Two minutes in the background, the song two minutes on.
        s.tick(Some((1, &a, 180.0)), 120.0);
        assert_eq!(s.summary(Period::All).secs.round() as u32, 120);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn durations_read_naturally() {
        assert_eq!(duration_label(40.0), "40 s");
        assert_eq!(duration_label(35.0 * 60.0), "35 min");
        assert_eq!(duration_label(12.0 * 3600.0 + 5.0 * 60.0), "12 h 05 min");
    }
}
