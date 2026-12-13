use std::sync::Mutex;
use std::time::Duration;

use egui::{Align2, Color32, Rect, Sense, Stroke, Ui, pos2, vec2};

use crate::model::Chip;
use crate::theme::{self, icon};

use super::{Action, App, LibTab, NpTab, Page, widgets};

static SEARCH: Mutex<Option<String>> = Mutex::new(None);

pub(super) fn take_search(app: &mut App) {
    if let Some(query) = SEARCH.lock().unwrap().take() {
        app.search_text = query.clone();
        app.go(Page::Search(query));
    }
}

/// The system's search screen (Android); a window trying the phone layout out goes to
/// the search page instead.
#[cfg(not(target_os = "android"))]
pub(super) fn open_search(ctx: egui::Context) {
    *SEARCH.lock().unwrap() = Some(String::new());
    ctx.request_repaint();
}

#[cfg(target_os = "android")]
pub(super) fn open_search(ctx: egui::Context) {
    let light = theme::light();
    std::thread::spawn(move || {
        if let Ok(Some(query)) = crate::android::request("search", Some(light), Duration::from_secs(600)) {
            let query = query.trim();
            if !query.is_empty() {
                *SEARCH.lock().unwrap() = Some(query.to_owned());
                ctx.request_repaint();
            }
        }
    });
}

/// A tap that starts outside every open menu closes it when the finger lifts, the way
/// phone menus behave: a touch that moves a little, or lands on another control, isn't
/// always a click for the menus' own check. Runs before the frame's widgets, so a tap on
/// another item's ⋮ still opens that one's menu. A tap on the open menu's own button is
/// left to it, as it closes its menu itself.
#[cfg(target_os = "android")]
pub(super) fn close_menus_on_tap_outside(ctx: &egui::Context) {
    #[derive(Clone, Copy, Default)]
    struct Taps {
        was_open: bool,
        /// Where the touch that opened the menu started: its button.
        opened_at: Option<egui::Pos2>,
        last_start: Option<egui::Pos2>,
        /// The touch now down started outside the open menu and its button.
        outside: bool,
    }
    const NEAR: f32 = 24.0;
    let id = egui::Id::unique("mobile-tap-outside-menu");
    let mut t: Taps = ctx.data(|d| d.get_temp(id)).unwrap_or_default();
    let open = egui::Popup::is_any_open(ctx);
    if open && !t.was_open {
        t.opened_at = t.last_start;
    }
    let mut close = false;
    for event in ctx.input(|i| i.events.clone()) {
        let egui::Event::Touch { phase, pos, .. } = event else { continue };
        match phase {
            egui::TouchPhase::Start => {
                t.last_start = Some(pos);
                let on_menu = ctx.layer_id_at(pos).is_some_and(|l| matches!(l.order, egui::Order::Foreground | egui::Order::Tooltip | egui::Order::Debug));
                let on_button = t.opened_at.is_some_and(|at| at.distance(pos) < NEAR);
                t.outside = open && !on_menu && !on_button;
            }
            egui::TouchPhase::End => close |= std::mem::take(&mut t.outside),
            egui::TouchPhase::Cancel => t.outside = false,
            egui::TouchPhase::Move => {}
        }
    }
    if close && egui::Popup::is_any_open(ctx) {
        egui::Popup::close_all(ctx);
    }
    t.was_open = egui::Popup::is_any_open(ctx);
    ctx.data_mut(|d| d.insert_temp(id, t));
}

pub(super) fn nav(app: &mut App, ui: &mut Ui) {
    let full = ui.max_rect();
    // The bar's colour continues under the system's gesture or button bar.
    let viewport = ui.ctx().viewport_rect();
    if viewport.bottom() > full.bottom() {
        let below = Rect::from_min_max(pos2(viewport.left(), full.bottom()), viewport.right_bottom());
        ui.painter().with_clip_rect(viewport).rect_filled(below, 0.0, theme::panel(1.0));
    }
    let tabs = [
        (icon::HOUSE, crate::tr!("nav-home"), Page::Home),
        (icon::COMPASS, crate::tr!("nav-explore"), Page::Explore),
        (icon::LIBRARY, crate::tr!("nav-library"), Page::Library(LibTab::Playlists)),
        (icon::USERS, crate::tr!("nav-together"), Page::Jam),
        (icon::SETTINGS, crate::tr!("nav-settings"), Page::Settings),
    ];
    let width = full.width() / tabs.len() as f32;
    for (index, (glyph, label, page)) in tabs.into_iter().enumerate() {
        let left = full.left() + index as f32 * width;
        let slot = Rect::from_min_size(pos2(left, full.top()), vec2(width, full.height()));
        let selected = page == app.page || matches!((&page, &app.page), (Page::Library(_), Page::Library(_)));
        let response = ui.interact(slot, ui.scope_id().with(label), Sense::click());
        let color = if selected { app.accent_color() } else { theme::text_dim() };
        if selected {
            ui.painter().rect_filled(slot.shrink2(vec2(3.0, 5.0)), 12.0, theme::with_alpha(color, 0.10));
        }
        widgets::icon_at(ui, pos2(slot.center().x, slot.top() + 19.0), glyph, 19.0, color);
        ui.painter().text(pos2(slot.center().x, slot.bottom() - 7.0), Align2::CENTER_BOTTOM,
            label, theme::regular(11.0), color);
        if response.clicked() {
            app.actions.push(Action::Go(page));
        }
    }
}

pub(super) fn top_bar(app: &mut App, ui: &mut Ui) {
    let size = vec2(ui.available_width(), 46.0);
    let (full, _) = ui.allocate_exact_size(size, Sense::hover());
    let back = Rect::from_min_size(full.min, vec2(39.0, full.height()));
    if button(ui, back, icon::CHEVRON_LEFT, "Back", false) {
        app.nav_back(ui.ctx());
    }
    if app.page == Page::Settings {
        return;
    }
    let field = Rect::from_min_max(pos2(back.right() + 4.0, full.top() + 2.0), pos2(full.right() - 12.0, full.bottom() - 2.0));
    ui.painter().rect_filled(field, 12.0, theme::glass(0.10));
    widgets::icon_at(ui, field.left_center() + vec2(19.0, 0.0), icon::SEARCH, 17.0, theme::text_dim());
    let label = if app.search_text.is_empty() { crate::tr!("mobile-search-music") } else { &app.search_text };
    widgets::text_at(ui, field.min + vec2(36.0, 12.0), label, theme::regular(14.0), theme::text_dim(), field.width() - 48.0);
    if ui.interact(field, ui.scope_id().with("native-search"), Sense::click()).clicked() {
        open_search(ui.ctx().clone());
    }
}

pub(super) fn home_header(app: &mut App, ui: &mut Ui) {
    let (row, _) = ui.allocate_exact_size(vec2(ui.available_width(), 50.0), Sense::hover());
    let logo = Rect::from_center_size(row.left_center() + vec2(13.0, 0.0), vec2(26.0, 26.0));
    super::brand::logo(ui.painter(), logo.center(), 26.0, 1.0);
    super::brand::wordmark(ui.painter(), logo.right_center() + vec2(6.0, 0.0), 21.0, theme::text());

    let slot = |index: f32| Rect::from_center_size(row.right_center() - vec2((index + 0.5) * 46.0, 0.0), vec2(46.0, row.height()));
    let account = slot(0.0);
    let avatar = Rect::from_center_size(account.center(), vec2(25.0, 25.0));
    if let Some(url) = app.account_avatar.as_ref().filter(|_| app.logged_in) {
        widgets::paint_remote(ui, url, avatar, avatar.width() / 2.0,
            Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), Color32::WHITE);
    } else {
        ui.painter().circle_filled(avatar.center(), avatar.width() / 2.0, theme::glass(0.12));
        if let Some(initial) = app.account_name.as_deref().filter(|_| app.logged_in).and_then(|name| name.chars().next()) {
            ui.painter().text(avatar.center(), Align2::CENTER_CENTER, initial, theme::semibold(14.0), theme::text());
        } else {
            widgets::icon_at(ui, avatar.center(), icon::USER, 16.0, theme::text());
        }
    }
    if widgets::named(ui.interact(account, ui.scope_id().with("home-account"), Sense::click()), crate::tr!("settings-account")).clicked() {
        app.settings_tab = super::pages::SettingsTab::Account;
        app.actions.push(Action::Go(Page::Settings));
    }

    if button(ui, slot(1.0), icon::SEARCH, crate::tr!("mobile-search-music"), false) {
        open_search(ui.ctx().clone());
    }

    // Play on a TV on the same Wi-Fi.
    super::tv::cast_button(app, ui, slot(3.0).shrink(2.0), 21.0);

    let releases = slot(2.0);
    let center = releases.center();
    let stroke = Stroke::new(1.7, theme::text());
    let outline = [(-8.0, 4.0), (-6.0, 1.0), (-6.0, -2.0), (-5.0, -6.0), (-2.5, -8.0),
        (2.5, -8.0), (5.0, -6.0), (6.0, -2.0), (6.0, 1.0), (8.0, 4.0), (-8.0, 4.0)];
    ui.painter().add(egui::Shape::line(outline.into_iter().map(|(x, y)| center + vec2(x, y)).collect(), stroke));
    ui.painter().line_segment([center + vec2(-2.0, 7.0), center + vec2(2.0, 7.0)], stroke);
    if widgets::named(ui.interact(releases, ui.scope_id().with("home-releases"), Sense::click()), crate::tr!("mobile-new-releases")).clicked() {
        app.actions.push(Action::Go(Page::Explore));
    }
}

pub(super) fn home_chips(ui: &mut Ui, chips: &[Chip], actions: &mut Vec<Action>) {
    use egui::scroll_area::{ScrollBarVisibility, ScrollSource};
    #[cfg(target_os = "android")]
    use egui::scroll_area::State;
    #[cfg(target_os = "android")]
    use super::touch_scroll;

    const GAP: f32 = 8.0;
    let font = theme::semibold(13.0);
    let widths: Vec<_> = chips.iter().map(|chip| {
        ui.painter().layout_no_wrap(chip.title.clone(), font.clone(), Color32::PLACEHOLDER).size().x + 24.0
    }).collect();
    let viewport = ui.available_width();
    let width = widths.iter().sum::<f32>() + GAP * chips.len().saturating_sub(1) as f32;
    let salt = egui::Id::unique("mobile-home-chips");
    let id = ui.make_persistent_id(egui::IdSalt::new(salt));
    #[cfg_attr(not(target_os = "android"), expect(unused_mut))]
    let mut area = egui::ScrollArea::horizontal().id_salt(salt)
        .scroll_source(ScrollSource::SCROLL_BAR | ScrollSource::MOUSE_WHEEL)
        .scroll_bar_visibility(ScrollBarVisibility::AlwaysHidden);
    // A finger drags the row sideways (Android hands the app touches, not wheel turns).
    #[cfg(target_os = "android")]
    if let Some(dx) = touch_scroll::take_delta(ui.ctx(), id) {
        let current = State::load(ui.ctx(), id).map_or(0.0, |state| state.clamped_offset().x);
        let next = (current - dx).clamp(0.0, (width - viewport).max(0.0));
        area = area.horizontal_scroll_offset(next);
    }
    let out = area.show(ui, |ui| ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = GAP;
        for (chip, width) in chips.iter().zip(widths) {
            let (rect, response) = ui.allocate_exact_size(vec2(width, 34.0), Sense::click());
            let response = widgets::named(response, &chip.title);
            let (fill, text) = if chip.selected {
                (theme::text(), theme::on_text())
            } else {
                (theme::glass(if response.hovered() { 0.15 } else { 0.10 }), theme::text())
            };
            ui.painter().rect_filled(rect, 7.0, fill);
            ui.painter().text(rect.center(), Align2::CENTER_CENTER, &chip.title, font.clone(), text);
            if response.clicked() {
                actions.push(Action::HomeChip(if chip.selected { None } else { chip.params.clone() }));
            }
        }
    }));
    #[cfg(target_os = "android")]
    if width > out.inner_rect.width() + 0.5 {
        touch_scroll::register(ui, id, out.inner_rect);
    }
    // Elsewhere (a window trying the phone layout out), the wheel scrolls it.
    #[cfg(not(target_os = "android"))]
    let _ = (out, id, viewport, width);
}

fn button(ui: &mut Ui, rect: Rect, glyph: char, name: &str, active: bool) -> bool {
    let response = widgets::named(ui.interact(rect, ui.scope_id().with(name), Sense::click()), name).on_hover_text(name);
    let color = if active { theme::text_dim() } else { theme::text() };
    widgets::icon_at(ui, rect.center(), glyph, 21.0, color);
    response.clicked()
}

pub(super) fn player(app: &mut App, ui: &mut Ui) {
    let full = ui.max_rect();
    let Some(track) = app.current().cloned() else { return };
    let start = full.left() + 8.0;
    let end = full.right() - 8.0;
    let audio = app.audio.status.clone();
    let total = audio.duration().map(|duration| duration.as_secs_f32())
        .or(track.duration.map(|seconds| seconds as f32)).unwrap_or_default();
    let pos = audio.position_smooth().as_secs_f32();
    let progress = Rect::from_min_max(pos2(start, full.top()), pos2(end, full.top() + 13.0));
    let response = ui.interact(progress, ui.scope_id().with("seek"), Sense::click_and_drag());
    let line_y = progress.center().y;
    ui.painter().hline(progress.x_range(), line_y, egui::Stroke::new(2.0, theme::glass(0.20)));
    if total > 0.0 {
        let fraction = (pos / total).clamp(0.0, 1.0);
        let until = egui::lerp(progress.x_range(), fraction);
        ui.painter().hline(start..=until, line_y, egui::Stroke::new(2.0, app.accent_color()));
        if (response.clicked() || response.drag_stopped()) && let Some(point) = response.interact_pointer_pos() {
            let fraction = ((point.x - start) / (end - start).max(1.0)).clamp(0.0, 1.0);
            app.seek_to(Duration::from_secs_f32(fraction * total));
        }
    }
    let row = Rect::from_min_max(pos2(start, progress.bottom()), pos2(end, full.bottom()));
    let height = row.height();
    let art = Rect::from_center_size(pos2(start + 20.0, row.center().y), vec2(39.0, 39.0));
    widgets::paint_cover(ui, art, &track.thumbs, 6.0, 1.0);
    let width = if full.width() < 330.0 { 37.0 } else { 43.0 };
    let transport = row.right() - 4.0 * width;
    let title = pos2(art.right() + 9.0, row.center().y - 16.0);
    let title_width = (transport - title.x - 3.0).max(0.0);
    widgets::title_at(ui, title, &track.title, track.explicit, theme::bold(13.0), theme::text(), title_width);
    widgets::text_at(ui, title + vec2(0.0, 17.0), &track.artist_line(), theme::regular(11.0), theme::text_dim(), title_width);
    let song = Rect::from_min_max(row.min, pos2(transport, row.bottom()));
    if ui.interact(song, ui.scope_id().with("mobile-now-playing"), Sense::click()).clicked() {
        app.np_tab = NpTab::Art;
        app.actions.push(Action::OpenNowPlaying(true));
    }
    let slot = |index: u32| Rect::from_min_size(pos2(transport + index as f32 * width, row.top()), vec2(width, height));
    if button(ui, slot(0), icon::SKIP_BACK, "Previous", false) { app.prev(); }
    let (glyph, label) = if app.shows_pause_control() { (icon::PAUSE, "Pause") } else { (icon::PLAY, "Play") };
    if button(ui, slot(1), glyph, label, false) { app.toggle(); }
    if button(ui, slot(2), icon::SKIP_FORWARD, "Next", false) { app.next(); }
    if button(ui, slot(3), icon::LIST_MUSIC, "Play queue", app.queue_open) {
        app.queue_open = !app.queue_open;
    }
}

#[cfg(target_os = "android")]
pub(super) fn system_back(app: &mut App, ctx: &egui::Context) {
    if egui::Popup::is_any_open(ctx) {
        egui::Popup::close_all(ctx);
    } else if super::tv_search::close(app, ctx) {
        // The TV's keyboard first.
    } else if std::mem::take(&mut app.tv.adding) {
        // The TV's "Add a profile": back to the profiles.
        super::dpad::start(ctx, ctx.content_rect().center());
    } else if app.tv.close_sheet() {
        // The TV sheet goes first.
    } else if app.notes_dialog.take().is_some() || app.dialog.take().is_some() {
        // Dismiss the top dialog before navigating the underlying page.
    } else if app.fullscreen {
        app.set_fullscreen(ctx, false);
    } else if app.np_open {
        app.np_open = false;
    } else if app.queue_open {
        app.queue_open = false;
    } else if app.selection.on(&app.page) {
        app.selection.clear();
    } else if !app.back.is_empty() {
        app.nav_back(ctx);
    } else {
        crate::android::background_from_back();
    }
}
