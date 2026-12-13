//! The app's own look: the flowplay symbol and name, the covers for
//! walls of them, and the small timing helpers their entrances use.

use egui::{Color32, Pos2, Rect, Ui, pos2, vec2};

use crate::theme;

use super::App;

/// The brand's own colours, the same in every theme.
pub(super) const NAVY: Color32 = Color32::from_rgb(0x08, 0x11, 0x1F);
pub(super) const LIME: Color32 = Color32::from_rgb(0xC6, 0xFF, 0x3D);
pub(super) const CYAN: Color32 = Color32::from_rgb(0x16, 0xC6, 0xD0);
pub(super) const DIM: Color32 = Color32::from_rgb(0x9A, 0xA8, 0xBC);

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

/// The flowplay symbol, as on the launcher: `width` is its height and about its width, centred on `c`.
pub(super) fn logo(painter: &egui::Painter, c: egui::Pos2, width: f32, alpha: f32) {
    let tex = brand_texture(painter.ctx(), "flowplay-symbol", SYMBOL);
    let rect = Rect::from_center_size(c, vec2(width, width));
    painter.image(tex.id(), rect, FULL_UV, Color32::WHITE.gamma_multiply(alpha));
}

/// The lowercase "flowplay" name in the brand's lettering, `height` tall from `left` and tinted `color`
/// (white on dark pages, the text colour on light ones). Returns where it went.
pub(super) fn wordmark(painter: &egui::Painter, left: egui::Pos2, height: f32, color: Color32) -> Rect {
    let tex = brand_texture(painter.ctx(), "flowplay-wordmark", WORDMARK);
    let [w, h] = tex.size();
    let rect = Rect::from_min_size(left - vec2(0.0, height / 2.0), vec2(height * w as f32 / h as f32, height));
    painter.image(tex.id(), rect, FULL_UV, color);
    rect
}

const SYMBOL: &[u8] = include_bytes!("../../assets/brand/symbol.png");
pub(super) const WORDMARK: &[u8] = include_bytes!("../../assets/brand/wordmark.png");
const FULL_UV: Rect = Rect { min: egui::Pos2::ZERO, max: egui::pos2(1.0, 1.0) };

/// A brand picture, decoded once; mipmapped so it stays smooth when drawn small.
pub(super) fn brand_texture(ctx: &egui::Context, name: &'static str, png: &[u8]) -> egui::TextureHandle {
    let key = egui::Id::unique(("brand-texture", name));
    if let Some(tex) = ctx.data_mut(|d| d.get_temp::<egui::TextureHandle>(key)) {
        return tex;
    }
    let image = image::load_from_memory(png).map(|i| i.to_rgba8()).unwrap_or_default();
    let size = [image.width() as usize, image.height() as usize];
    let color = egui::ColorImage::from_rgba_unmultiplied(size, image.as_raw());
    let options = egui::TextureOptions::LINEAR.with_mipmap_mode(Some(egui::TextureFilter::Linear));
    let tex = ctx.load_texture(name, color, options);
    ctx.data_mut(|d| d.insert_temp(key, tex.clone()));
    tex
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
#[cfg_attr(not(target_os = "android"), allow(dead_code))]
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

/// Navy, with soft light and slow waves across the bottom: the brand's sheet.
pub(super) fn backdrop(ui: &Ui, screen: Rect, t: f32) {
    let p = ui.painter();
    p.rect_filled(screen, 0.0, NAVY);
    glow(ui, screen.right_top() + vec2(-screen.width() * 0.1, screen.height() * 0.05), screen.width().max(screen.height()) * 0.55, theme::with_alpha(CYAN, 0.14));
    glow(ui, screen.left_bottom() + vec2(screen.width() * 0.15, -screen.height() * 0.1), screen.width().max(screen.height()) * 0.5, theme::with_alpha(LIME, 0.07));
    for (k, (color, alpha)) in [(LIME, 0.16), (CYAN, 0.12), (Color32::WHITE, 0.05)].into_iter().enumerate() {
        let k = k as f32;
        let base = screen.bottom() - screen.height() * (0.16 + 0.05 * k);
        let pts: Vec<Pos2> = (0..=64)
            .map(|i| {
                let x = screen.left() + screen.width() * i as f32 / 64.0;
                let a = x / screen.width() * std::f32::consts::TAU * (1.2 + 0.3 * k) + t * (0.35 + 0.1 * k) + k;
                pos2(x, base + a.sin() * screen.height() * 0.025)
            })
            .collect();
        p.add(egui::Shape::line(pts, egui::Stroke::new(1.5, theme::with_alpha(color, alpha))));
    }
}

/// A soft round light: `color` in the middle, fading out to nothing at `radius`.
pub(super) fn glow(ui: &Ui, c: Pos2, radius: f32, color: Color32) {
    let mut mesh = egui::Mesh::default();
    mesh.colored_vertex(c, color);
    let n = 48;
    for ring in 1..=3 {
        let f = ring as f32 / 3.0;
        // Falls off smoothly: most of the light near the middle.
        let a = (1.0 - f).powi(2);
        for i in 0..n {
            let ang = i as f32 / n as f32 * std::f32::consts::TAU;
            mesh.colored_vertex(c + vec2(ang.cos(), ang.sin()) * radius * f, color.gamma_multiply(a));
        }
    }
    for i in 0..n as u32 {
        let j = (i + 1) % n as u32;
        mesh.add_triangle(0, 1 + i, 1 + j);
        for ring in 0..2u32 {
            let (a, b) = (1 + ring * n as u32, 1 + (ring + 1) * n as u32);
            mesh.add_triangle(a + i, a + j, b + i);
            mesh.add_triangle(a + j, b + j, b + i);
        }
    }
    ui.painter().add(egui::Shape::mesh(mesh));
}
