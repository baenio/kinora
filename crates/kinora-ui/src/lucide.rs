//! Lucide icons, vendored as SVGs and rasterised to small textures at startup.

use eframe::egui::{self, Align2, Color32, Rect, Response, Sense, Ui, Vec2};

pub mod data {
    include!("icons_data.rs");
}

pub use data::NAMES;

const KEY: &str = "kinora-lucide";

fn texture(ctx: &egui::Context, name: &str) -> Option<egui::TextureHandle> {
    ctx.data(|data| data.get_temp::<egui::TextureHandle>(egui::Id::new((KEY, name))))
}

pub fn install(ctx: &egui::Context) {
    for name in NAMES {
        let Some(bytes) = data::icon_png(name) else {
            continue;
        };
        let Ok(image) = image::load_from_memory(bytes) else {
            continue;
        };
        let rgba = image.to_rgba8();
        let size = [rgba.width() as usize, rgba.height() as usize];
        let color_image = egui::ColorImage::from_rgba_unmultiplied(size, rgba.as_raw());
        let handle = ctx.load_texture(
            format!("lucide-{name}"),
            color_image,
            egui::TextureOptions::LINEAR,
        );
        ctx.data_mut(|data| {
            data.insert_temp(egui::Id::new((KEY, name)), handle);
        });
    }
}

/// Paint a white Lucide texture tinted with `color`.
pub fn paint(painter: &egui::Painter, rect: Rect, name: &str, color: Color32) {
    let ctx = painter.ctx();
    if let Some(handle) = texture(ctx, name) {
        let uv = Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0));
        painter.image(handle.id(), rect, uv, color);
    } else {
        // A visible, harmless fallback if an icon asset is missing.
        painter.circle_stroke(
            rect.center(),
            rect.width() * 0.35,
            egui::Stroke::new(1.5_f32, color),
        );
    }
}

pub fn icon(ui: &mut Ui, name: &str, size: f32, color: Color32) -> Response {
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(size), Sense::hover());
    paint(ui.painter(), rect, name, color);
    response
}

pub fn button(ui: &mut Ui, name: &str, tooltip: &str, c: &crate::theme::Colors) -> Response {
    button_sized(ui, name, tooltip, c, 30.0)
}

pub fn button_sized(
    ui: &mut Ui,
    name: &str,
    tooltip: &str,
    c: &crate::theme::Colors,
    size: f32,
) -> Response {
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(size), Sense::click());
    if response.hovered() {
        ui.painter()
            .rect_filled(rect, egui::Rounding::same(8.0), c.panel_alt);
    }
    paint(ui.painter(), rect.shrink(size * 0.22), name, c.text);
    response.on_hover_text(tooltip)
}

pub fn button_enabled(
    ui: &mut Ui,
    name: &str,
    tooltip: &str,
    enabled: bool,
    c: &crate::theme::Colors,
) -> Response {
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(30.0), Sense::click());
    if response.hovered() && enabled {
        ui.painter()
            .rect_filled(rect, egui::Rounding::same(8.0), c.panel_alt);
    }
    paint(
        ui.painter(),
        rect.shrink(6.5),
        name,
        if enabled { c.text } else { c.faint },
    );
    if enabled {
        response.on_hover_text(tooltip)
    } else {
        response
    }
}

/// Centered icon with a label, used by empty states and metric cards.
pub fn centered(ui: &mut Ui, name: &str, size: f32, color: Color32) {
    ui.vertical_centered(|ui| {
        let (rect, _) = ui.allocate_exact_size(Vec2::splat(size), Sense::hover());
        paint(ui.painter(), rect, name, color);
    });
}

pub fn event_icon(kind: kinora_core::EventKind) -> &'static str {
    use kinora_core::EventKind::*;
    match kind {
        Birth => "baby",
        Death => "cross",
        Burial | Cremation => "flower-2",
        Baptism | Christening => "droplets",
        Marriage | Engagement => "heart",
        Divorce => "heart-crack",
        Residence => "house",
        Occupation => "briefcase",
        Education | Graduation => "graduation-cap",
        Military => "shield",
        Immigration | Emigration => "plane",
        Census => "clipboard-list",
        Confirmation => "badge-check",
        Retirement => "armchair",
        Will | Probate => "scroll-text",
        Award => "award",
        Religion => "church",
        Nationality => "flag",
        Other => "circle-dot",
    }
}

pub fn media_icon(kind: kinora_core::MediaKind) -> &'static str {
    use kinora_core::MediaKind::*;
    match kind {
        Photo => "image",
        Document => "file-text",
        Audio => "music",
        Video => "video",
        Other => "file",
    }
}

pub fn mention_icon() -> &'static str {
    "circle-dot"
}

pub fn close_button(ui: &mut Ui, c: &crate::theme::Colors) -> Response {
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(30.0), Sense::click());
    if response.hovered() {
        ui.painter()
            .rect_filled(rect, egui::Rounding::same(8.0), c.panel_alt);
    }
    paint(ui.painter(), rect.shrink(7.0), "x", c.muted);
    response
}

pub fn dialog_close(ui: &mut Ui, c: &crate::theme::Colors) -> Response {
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(28.0), Sense::click());
    if response.hovered() {
        ui.painter()
            .rect_filled(rect, egui::Rounding::same(7.0), c.panel_alt);
    }
    paint(ui.painter(), rect.shrink(7.0), "x", c.muted);
    response
}

pub fn label_with_icon(ui: &mut Ui, name: &str, text: &str, color: Color32) {
    ui.horizontal(|ui| {
        icon(ui, name, 14.0, color);
        ui.label(egui::RichText::new(text).color(color).size(11.0));
    });
}

pub fn arrow(ui: &mut Ui, name: &str, color: Color32) {
    let _ = Align2::CENTER_CENTER;
    icon(ui, name, 13.0, color);
}
