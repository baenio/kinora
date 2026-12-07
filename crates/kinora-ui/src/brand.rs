//! The brand mark, decoded once from the supplied source asset.

use eframe::egui::{self, Rect, TextureHandle, Vec2};

pub struct Brand {
    pub icon: TextureHandle,
    pub mark: TextureHandle,
}

fn texture(ctx: &egui::Context, name: &str, bytes: &[u8]) -> Option<TextureHandle> {
    let image = image::load_from_memory(bytes).ok()?.to_rgba8();
    let size = [image.width() as usize, image.height() as usize];
    let color = egui::ColorImage::from_rgba_unmultiplied(size, image.as_raw());
    Some(ctx.load_texture(name, color, egui::TextureOptions::LINEAR))
}

impl Brand {
    pub fn load(ctx: &egui::Context) -> Self {
        let icon = texture(
            ctx,
            "kinora-brand-icon",
            include_bytes!("../../../assets/brand/icon.png"),
        )
        .expect("brand icon");
        let mark = texture(
            ctx,
            "kinora-brand-mark",
            include_bytes!("../../../assets/brand/mark.png"),
        )
        .expect("brand mark");
        Self { icon, mark }
    }

    pub fn paint_icon(&self, painter: &egui::Painter, rect: Rect) {
        let uv = Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0));
        painter.image(self.icon.id(), rect, uv, egui::Color32::WHITE);
    }

    pub fn paint_mark(&self, painter: &egui::Painter, rect: Rect) {
        let uv = Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0));
        painter.image(self.mark.id(), rect, uv, egui::Color32::WHITE);
    }
}

pub fn icon_data() -> Option<egui::IconData> {
    let image = image::load_from_memory(include_bytes!("../../../assets/brand/icon.png"))
        .ok()?
        .to_rgba8();
    Some(egui::IconData {
        rgba: image.as_raw().clone(),
        width: image.width(),
        height: image.height(),
    })
}

pub fn logo_texture_size(ctx: &egui::Context) -> Vec2 {
    let _ = ctx;
    Vec2::splat(30.0)
}
