//! The app's own look, drawn rather than shipped: the logo as shapes, the covers for
//! walls of them, and the small timing helpers their entrances use.

use egui::{Color32, Rect, vec2};

use super::App;

/// Seconds since `id` was first drawn, for an entrance; it keeps redrawing until `until`.
pub(super) fn since(ctx: &egui::Context, id: &str, until: f64) -> f64 {
    let key = egui::Id::unique(("since", id));
    let now = ctx.input(|i| i.time);
    let t0 = ctx.data_mut(|d| *d.get_temp_mut_or_insert_with(key, || now));
    let t = now - t0;
    if t < until {
        ctx.request_repaint();
    }
    t
}

/// 0 before `start`, then easing out to 1 over `len` seconds.
pub(super) fn ease(t: f64, start: f64, len: f64) -> f32 {
    let x = ((t - start) / len).clamp(0.0, 1.0) as f32;
    1.0 - (1.0 - x).powi(3)
}

/// The app's logo (the classic one, as on the launcher), drawn as shapes so it's sharp
/// at any size: `width` is the red shape's width, centred on `c`.
pub(super) fn logo(painter: &egui::Painter, c: egui::Pos2, width: f32, alpha: f32) {
    let k = width / 240.0;
    let at = |x: f32, y: f32| c + vec2((x - 128.0) * k, (y - 128.0) * k);
    let red = Color32::from_rgb(0xFF, 0x00, 0x00).gamma_multiply(alpha);
    let white = Color32::WHITE.gamma_multiply(alpha);
    painter.rect_filled(Rect::from_min_max(at(8.0, 43.0), at(248.0, 213.0)), 41.0 * k, red);
    for x in [94.5, 161.5] {
        painter.circle_filled(at(x, 97.5), 15.0 * k, white);
    }
    // The smile: an arc of the circle through its ends and its lowest point.
    let (centre, r) = ((128.0, 121.55), 48.95);
    let (a0, a1) = ((143.0_f32 - 121.55).atan2(172.0 - 128.0), (143.0_f32 - 121.55).atan2(84.0 - 128.0));
    let pts: Vec<_> = (0..=32).map(|i| {
        let a = a0 + (a1 - a0) * i as f32 / 32.0;
        at(centre.0 + r * a.cos(), centre.1 + r * a.sin())
    }).collect();
    let (first, last) = (pts[0], pts[pts.len() - 1]);
    painter.add(egui::Shape::line(pts, egui::Stroke::new(17.0 * k, white)));
    painter.circle_filled(first, 8.5 * k, white);
    painter.circle_filled(last, 8.5 * k, white);
}

/// Album and song covers from Home, for the walls of covers (the welcome's, the TV's): what the app already loads
/// (for a first start, Home's guest picks), never pictures shipped with it.
#[cfg_attr(not(target_os = "android"), allow(dead_code))]
pub(super) fn covers(app: &App, max: usize) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for shelf in app.home.iter().flat_map(|h| h.shelves.iter()) {
        match &shelf.kind {
            crate::model::ShelfKind::Cards(cards) => {
                out.extend(cards.iter().filter(|c| !c.round).filter_map(|c| crate::model::pick(&c.thumbs, 300)).map(str::to_owned));
            }
            crate::model::ShelfKind::Songs { tracks, .. } => {
                out.extend(tracks.iter().filter_map(|t| crate::model::pick(&t.thumbs, 300)).map(str::to_owned));
            }
        }
    }
    let mut seen = std::collections::HashSet::new();
    out.retain(|u| seen.insert(u.clone()));
    out.truncate(max);
    out
}

/// A colour for a tile still without a cover: deep reds, purples and blues, so the wall
/// is never empty while covers load.
pub(super) fn tile_colour(i: usize) -> Color32 {
    const COLOURS: [(u8, u8, u8); 6] = [(0x8E, 0x1B, 0x2A), (0x4B, 0x23, 0x7A), (0x1E, 0x3A, 0x6E), (0x7A, 0x2E, 0x5C), (0x2C, 0x55, 0x6B), (0x6B, 0x1F, 0x1F)];
    let (r, g, b) = COLOURS[i % COLOURS.len()];
    Color32::from_rgb(r, g, b)
}

/// A vertical gradient over `rect`, from `top` to `bottom`.
pub(super) fn gradient(painter: &egui::Painter, rect: Rect, top: Color32, bottom: Color32) {
    let mut mesh = egui::Mesh::default();
    mesh.colored_vertex(rect.left_top(), top);
    mesh.colored_vertex(rect.right_top(), top);
    mesh.colored_vertex(rect.left_bottom(), bottom);
    mesh.colored_vertex(rect.right_bottom(), bottom);
    mesh.add_triangle(0, 1, 2);
    mesh.add_triangle(1, 3, 2);
    painter.add(egui::Shape::mesh(mesh));
}

/// Covers from Home as square tiles: each picture's URL and the square of it to show
/// (the middle of a video's wide thumbnail). `YTM_TV_COVERS=<video id>,…` stands in for
/// Home, to try a wall of covers out where Home is empty.
pub(super) fn cover_tiles(app: &App, max: usize) -> Vec<(String, Rect)> {
    use crate::model::{Thumb, pick_thumb};
    if let Some(ids) = super::dev::dev_var("YTM_TV_COVERS") {
        let thumb = Thumb { url: String::new(), width: 320, height: 180 };
        return ids.split(',').filter(|id| !id.is_empty()).map(|id| (format!("https://i.ytimg.com/vi/{id}/mqdefault.jpg"), thumb.square_uv())).collect();
    }
    let mut out: Vec<(String, Rect)> = Vec::new();
    let mut add = |thumbs: &[Thumb]| {
        if let Some(t) = pick_thumb(thumbs, 300) {
            out.push((t.url.clone(), t.square_uv()));
        }
    };
    for shelf in app.home.iter().flat_map(|h| h.shelves.iter()) {
        match &shelf.kind {
            crate::model::ShelfKind::Cards(cards) => cards.iter().filter(|c| !c.round).for_each(|c| add(&c.thumbs)),
            crate::model::ShelfKind::Songs { tracks, .. } => tracks.iter().for_each(|t| add(&t.thumbs)),
        }
    }
    let mut seen = std::collections::HashSet::new();
    out.retain(|(u, _)| seen.insert(u.clone()));
    out.truncate(max);
    out
}
