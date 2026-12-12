//! "Play X": a request spoken to an assistant (Google Assistant's "play X on ytm-rs",
//! a car's or a TV's voice search), handed over by Android as a query and, at times,
//! what kind of thing was asked for. The UI searches for it and plays the best match.
//!
//! The handover queues the request here and wakes the UI, which drains it with
//! `take()` (the same pattern as `deeplink.rs`).

#![cfg_attr(not(target_os = "android"), allow(dead_code))]

use std::sync::Mutex;

/// What was asked for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// A song, or anything else: the top song, then a radio from it.
    Song,
    Playlist,
    Album,
    /// Their songs, shuffled.
    Artist,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Ask {
    pub kind: Kind,
    /// What to search for. Empty: "play some music", so play what's there.
    pub query: String,
}

static PENDING: Mutex<Option<Ask>> = Mutex::new(None);

/// Queue a request for the UI; a newer one replaces one not yet taken.
pub fn push(ask: Ask) {
    *PENDING.lock().unwrap() = Some(ask);
}

/// The request received since the last call, if any.
pub fn take() -> Option<Ask> {
    PENDING.lock().unwrap().take()
}

/// Words a request may open with, before what to play.
const VERBS: &[&str] = &[
    "play", "put on", "listen to", "shuffle",
    "toca", "toque", "tocar", "coloca", "coloque", "colocar", "põe", "poe", "ponha", "pôr",
    "ouvir", "escutar", "quero ouvir", "reproduz", "reproduzir",
];

/// Words that name the kind, right before the name, longest first where they overlap.
const KINDS: &[(&str, Kind)] = &[
    ("the playlist", Kind::Playlist), ("my playlist", Kind::Playlist), ("playlist", Kind::Playlist),
    ("a playlist", Kind::Playlist), ("minha playlist", Kind::Playlist), ("lista", Kind::Playlist),
    ("the album", Kind::Album), ("album", Kind::Album),
    ("o álbum", Kind::Album), ("o album", Kind::Album), ("álbum", Kind::Album), ("disco", Kind::Album), ("o disco", Kind::Album),
    ("songs by", Kind::Artist), ("music by", Kind::Artist), ("the artist", Kind::Artist), ("artist", Kind::Artist),
    ("músicas de", Kind::Artist), ("musicas de", Kind::Artist), ("músicas do", Kind::Artist), ("músicas da", Kind::Artist),
    ("musicas do", Kind::Artist), ("musicas da", Kind::Artist), ("o artista", Kind::Artist), ("a artista", Kind::Artist),
    ("artista", Kind::Artist), ("a banda", Kind::Artist), ("banda", Kind::Artist),
];

/// The app's own name at the end ("… on ytm-rs"), which an assistant may leave in.
const TAILS: &[&str] = &[
    "on ytm-rs", "on ytm rs", "in ytm-rs", "in ytm rs",
    "no ytm-rs", "no ytm rs", "pelo ytm-rs", "pelo ytm rs", "do ytm-rs", "do ytm rs",
];

/// `text` without `word` and the space after it, if it opens with that whole word.
fn strip_word<'a>(text: &'a str, word: &str) -> Option<&'a str> {
    let head = text.get(..word.len())?;
    let rest = &text[word.len()..];
    (head.to_lowercase() == word && (rest.is_empty() || rest.starts_with(' '))).then(|| rest.trim_start())
}

/// A spoken request. `focus` is Android's hint of the kind (`MediaStore.EXTRA_MEDIA_FOCUS`),
/// when the assistant gave one; the words decide otherwise.
pub fn parse(query: &str, focus: Option<&str>) -> Ask {
    let mut text = query.trim().trim_end_matches(['.', '!', '?']).trim();
    for tail in TAILS {
        let n = text.len();
        if n >= tail.len() && text.is_char_boundary(n - tail.len()) && text[n - tail.len()..].eq_ignore_ascii_case(tail) {
            text = text[..n - tail.len()].trim_end();
            break;
        }
    }
    for verb in VERBS {
        if let Some(rest) = strip_word(text, verb) {
            text = rest;
            break;
        }
    }
    let mut kind = match focus.unwrap_or_default() {
        "vnd.android.cursor.item/playlist" => Some(Kind::Playlist),
        "vnd.android.cursor.item/album" => Some(Kind::Album),
        "vnd.android.cursor.item/artist" => Some(Kind::Artist),
        _ => None,
    };
    let mut best: Option<(&str, Kind)> = None;
    for &(word, k) in KINDS {
        if strip_word(text, word).is_some() && best.is_none_or(|(w, _)| word.len() > w.len()) {
            best = Some((word, k));
        }
    }
    if let Some((word, k)) = best
        && let Some(rest) = strip_word(text, word)
        // "Playlist" alone is the name of something, not a kind without one.
        && !rest.is_empty()
    {
        text = rest;
        kind = kind.or(Some(k));
    }
    Ask { kind: kind.unwrap_or(Kind::Song), query: text.to_owned() }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ask(kind: Kind, query: &str) -> Ask {
        Ask { kind, query: query.to_owned() }
    }

    #[test]
    fn a_song_is_the_words_without_the_verb_or_the_app() {
        assert_eq!(parse("Bohemian Rhapsody", None), ask(Kind::Song, "Bohemian Rhapsody"));
        assert_eq!(parse("toca Evidências", None), ask(Kind::Song, "Evidências"));
        assert_eq!(parse("play Yellow on ytm-rs", None), ask(Kind::Song, "Yellow"));
        assert_eq!(parse("Toca Garota de Ipanema no ytm-rs.", None), ask(Kind::Song, "Garota de Ipanema"));
    }

    #[test]
    fn a_word_that_only_starts_like_a_verb_stays() {
        assert_eq!(parse("Players", None), ask(Kind::Song, "Players"));
        assert_eq!(parse("Tocando em Frente", None), ask(Kind::Song, "Tocando em Frente"));
    }

    #[test]
    fn the_kind_comes_from_its_word() {
        assert_eq!(parse("toca a playlist Treino", None), ask(Kind::Playlist, "Treino"));
        assert_eq!(parse("play the album Abbey Road", None), ask(Kind::Album, "Abbey Road"));
        assert_eq!(parse("coloca o álbum Acústico MTV", None), ask(Kind::Album, "Acústico MTV"));
        assert_eq!(parse("toca músicas do Legião Urbana", None), ask(Kind::Artist, "Legião Urbana"));
        assert_eq!(parse("songs by Coldplay", None), ask(Kind::Artist, "Coldplay"));
    }

    #[test]
    fn the_assistants_hint_wins_and_a_lone_kind_word_is_a_name() {
        assert_eq!(parse("Coldplay", Some("vnd.android.cursor.item/artist")), ask(Kind::Artist, "Coldplay"));
        assert_eq!(parse("Playlist", None), ask(Kind::Song, "Playlist"));
        assert_eq!(parse("", None), ask(Kind::Song, ""));
        assert_eq!(parse("toca", None), ask(Kind::Song, ""));
    }
}
