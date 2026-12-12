//! "Play X" from a voice assistant (`crate::voice`): its search opens, as if typed, and
//! its best match plays, on the TV when this phone is connected to one.

use crate::backend::SearchResults;
use crate::model::{Card, Target};
use crate::voice::{Ask, Kind};

use super::{Action, App, Page};

/// A request handed over since the last frame: search for it, or play what's there.
pub(super) fn take(app: &mut App, ctx: &egui::Context) {
    let Some(ask) = crate::voice::take() else { return };
    if app.tv.receiving() && !app.tv.browsing {
        super::tv::enter(app, ctx);
    }
    if ask.query.is_empty() {
        if !app.playing() {
            app.apply(Action::TogglePlay);
        }
        return;
    }
    app.search_text = ask.query.clone();
    app.go(Page::Search(ask.query.clone()));
    // Searched for already: its results won't come again.
    if let Some(r) = app.search.take() {
        if r.query == ask.query {
            play(app, &ask, &r);
            app.search = Some(r);
            return;
        }
        app.search = Some(r);
    }
    app.asked = Some(ask);
}

/// A search's results came: play the best match, if they're for the request waiting.
pub(super) fn found(app: &mut App, r: &SearchResults) {
    if app.asked.as_ref().is_some_and(|a| a.query == r.query)
        && let Some(ask) = app.asked.take()
    {
        play(app, &ask, r);
    }
}

fn play(app: &mut App, ask: &Ask, r: &SearchResults) {
    let first = |cards: &[Card]| cards.first().map(|c| (c.title.clone(), c.target.clone()));
    let collection = match ask.kind {
        // One of your own first: "my playlist Workout" means that one, not a stranger's.
        Kind::Playlist => mine(app, &ask.query).or_else(|| first(&r.playlists)).or_else(|| first(&r.community)),
        Kind::Album => first(&r.albums),
        Kind::Artist => first(&r.artists),
        Kind::Song => None,
    };
    if let Some((title, target)) = collection {
        app.toast(crate::tr!("voice-playing", name = title.as_str()));
        app.apply(Action::PlayCollection(target, ask.kind == Kind::Artist));
    } else if let Some(t) = r.tracks.first().or(r.videos.first()) {
        app.toast(crate::tr!("voice-playing", name = t.title.as_str()));
        app.apply(Action::Radio(t.clone()));
    } else {
        app.toast(crate::tr!("voice-nothing", query = ask.query.as_str()));
    }
}

/// The library's playlist of that name, or else the first whose name holds it.
fn mine(app: &App, query: &str) -> Option<(String, Target)> {
    let lists = &app.library.as_ref()?.playlists;
    let query = query.to_lowercase();
    let pick = lists.iter().find(|c| c.title.to_lowercase() == query)
        .or_else(|| lists.iter().find(|c| c.title.to_lowercase().contains(&query)))?;
    Some((pick.title.clone(), pick.target.clone()))
}
