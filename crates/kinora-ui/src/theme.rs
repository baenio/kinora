//! Kinora's visual language: warm paper, deep green ink, a serif display face.

use std::collections::BTreeMap;

use eframe::egui::{
    self, Color32, FontData, FontDefinitions, FontFamily, FontId, Rounding, Shadow, Stroke,
    TextStyle, Visuals,
};

use kinora_core::{Palette, ProjectSettings, ThemeMode};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EffectiveTheme {
    Light,
    Dark,
}

#[derive(Clone, Copy, Debug)]
pub struct Colors {
    pub dark: bool,
    pub bg: Color32,
    pub panel: Color32,
    pub panel_alt: Color32,
    pub card: Color32,
    pub border: Color32,
    pub border_strong: Color32,
    pub text: Color32,
    pub muted: Color32,
    pub faint: Color32,
    pub accent: Color32,
    pub accent_hover: Color32,
    pub accent_soft: Color32,
    pub on_accent: Color32,
    pub gold: Color32,
    pub danger: Color32,
    pub success: Color32,
    pub chart: [Color32; 6],
}

fn rgb(hex: u32) -> Color32 {
    Color32::from_rgb(
        ((hex >> 16) & 0xff) as u8,
        ((hex >> 8) & 0xff) as u8,
        (hex & 0xff) as u8,
    )
}

fn mix(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let lerp = |x: u8, y: u8| (x as f32 * (1.0 - t) + y as f32 * t).round() as u8;
    Color32::from_rgba_unmultiplied(
        lerp(a.r(), b.r()),
        lerp(a.g(), b.g()),
        lerp(a.b(), b.b()),
        lerp(a.a(), b.a()),
    )
}

fn alpha(color: Color32, a: u8) -> Color32 {
    Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), a)
}

pub fn effective_theme(mode: ThemeMode, system_dark: bool) -> EffectiveTheme {
    match mode {
        ThemeMode::Light => EffectiveTheme::Light,
        ThemeMode::Dark => EffectiveTheme::Dark,
        ThemeMode::System => {
            if system_dark {
                EffectiveTheme::Dark
            } else {
                EffectiveTheme::Light
            }
        }
    }
}

pub fn colors(settings: &ProjectSettings, theme: EffectiveTheme) -> Colors {
    let dark = theme == EffectiveTheme::Dark;
    let (accent, accent_hover, gold) = palette_accent(settings.palette, dark);
    if dark {
        let accent_soft = mix(rgb(0x18251c), accent, 0.22);
        Colors {
            dark,
            bg: rgb(0x0e1510),
            panel: rgb(0x131b15),
            panel_alt: rgb(0x1a241c),
            card: rgb(0x172119),
            border: rgb(0x29362b),
            border_strong: rgb(0x3a4a3d),
            text: rgb(0xede8d9),
            muted: rgb(0x9aa697),
            faint: rgb(0x6f7c70),
            accent,
            accent_hover,
            accent_soft,
            on_accent: rgb(0x0c170e),
            gold,
            danger: rgb(0xe08a73),
            success: rgb(0x96c97a),
            chart: [
                accent,
                rgb(0x9bc37b),
                gold,
                rgb(0x7ea4b0),
                rgb(0xc39aae),
                rgb(0x8a9c84),
            ],
        }
    } else {
        let accent_soft = mix(rgb(0xf6f1e6), accent, 0.12);
        Colors {
            dark,
            bg: rgb(0xf4efe4),
            panel: rgb(0xfaf6ed),
            panel_alt: rgb(0xefe8da),
            card: rgb(0xfffdf8),
            border: rgb(0xe0d7c6),
            border_strong: rgb(0xcfc3ad),
            text: rgb(0x1a241c),
            muted: rgb(0x657063),
            faint: rgb(0x969f92),
            accent,
            accent_hover,
            accent_soft,
            on_accent: rgb(0xf9fbf4),
            gold,
            danger: rgb(0xa33f2b),
            success: rgb(0x3f7a43),
            chart: [
                accent,
                rgb(0x7fa95a),
                gold,
                rgb(0x5b7f8c),
                rgb(0x9a6b7e),
                rgb(0x5c6e5a),
            ],
        }
    }
}

fn palette_accent(palette: Palette, dark: bool) -> (Color32, Color32, Color32) {
    match (palette, dark) {
        (Palette::Forest, false) => (rgb(0x1d5b38), rgb(0x2a754a), rgb(0xb0812d)),
        (Palette::Forest, true) => (rgb(0x8cc26a), rgb(0xa6d486), rgb(0xd8b46a)),
        (Palette::Parchment, false) => (rgb(0x8a5a2b), rgb(0xa16d39), rgb(0x3f6b4a)),
        (Palette::Parchment, true) => (rgb(0xd9ae70), rgb(0xe6c28c), rgb(0x9cc57c)),
        (Palette::Slate, false) => (rgb(0x3e5a78), rgb(0x4f6f91), rgb(0xb0812d)),
        (Palette::Slate, true) => (rgb(0x9bbad6), rgb(0xb3cce3), rgb(0xd8b46a)),
        (Palette::Ocean, false) => (rgb(0x10616a), rgb(0x187b85), rgb(0xc08a32)),
        (Palette::Ocean, true) => (rgb(0x6fc7c4), rgb(0x91d9d5), rgb(0xd8b46a)),
        (Palette::Plum, false) => (rgb(0x63365e), rgb(0x7a4574), rgb(0xb0812d)),
        (Palette::Plum, true) => (rgb(0xc99ac4), rgb(0xd9b3d5), rgb(0xd8b46a)),
    }
}

pub const SERIF: &str = "Kinora Serif";
pub const SANS_STRONG: &str = "Kinora Strong";

pub fn serif() -> FontFamily {
    FontFamily::Name(SERIF.into())
}

pub fn strong() -> FontFamily {
    FontFamily::Name(SANS_STRONG.into())
}

pub fn font(size: f32) -> FontId {
    FontId::new(size, FontFamily::Proportional)
}

pub fn serif_font(size: f32) -> FontId {
    FontId::new(size, serif())
}

pub fn strong_font(size: f32) -> FontId {
    FontId::new(size, strong())
}

pub fn install_fonts(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::default();
    fonts.font_data.insert(
        "source-sans".to_owned(),
        FontData::from_static(include_bytes!(
            "../../../assets/fonts/SourceSans3-Regular.ttf"
        )),
    );
    fonts.font_data.insert(
        "source-sans-semibold".to_owned(),
        FontData::from_static(include_bytes!(
            "../../../assets/fonts/SourceSans3-Semibold.ttf"
        )),
    );
    fonts.font_data.insert(
        "source-serif-semibold".to_owned(),
        FontData::from_static(include_bytes!(
            "../../../assets/fonts/SourceSerif4-Semibold.ttf"
        )),
    );

    fonts
        .families
        .entry(FontFamily::Proportional)
        .or_default()
        .insert(0, "source-sans".to_owned());
    fonts
        .families
        .entry(FontFamily::Monospace)
        .or_default()
        .push("source-sans".to_owned());
    fonts.families.insert(
        serif(),
        vec!["source-serif-semibold".to_owned(), "source-sans".to_owned()],
    );
    fonts.families.insert(
        strong(),
        vec!["source-sans-semibold".to_owned(), "source-sans".to_owned()],
    );
    ctx.set_fonts(fonts);
}

pub fn apply(ctx: &egui::Context, settings: &ProjectSettings, system_dark: bool) {
    let theme = effective_theme(settings.theme, system_dark);
    let c = colors(settings, theme);
    let scale = settings.font_scale.clamp(0.85, 1.25) * settings.density.scale();

    let mut style = (*ctx.style()).clone();
    let mut text_styles: BTreeMap<TextStyle, FontId> = BTreeMap::new();
    text_styles.insert(TextStyle::Heading, serif_font(25.0 * scale));
    text_styles.insert(TextStyle::Body, font(14.5 * scale));
    text_styles.insert(TextStyle::Button, font(14.0 * scale));
    text_styles.insert(TextStyle::Small, font(12.0 * scale));
    text_styles.insert(TextStyle::Monospace, FontId::monospace(12.5 * scale));
    text_styles.insert(TextStyle::Name("Display".into()), serif_font(40.0 * scale));
    text_styles.insert(
        TextStyle::Name("PageTitle".into()),
        serif_font(30.0 * scale),
    );
    text_styles.insert(TextStyle::Name("Section".into()), serif_font(19.0 * scale));
    text_styles.insert(TextStyle::Name("Label".into()), strong_font(11.0 * scale));
    text_styles.insert(TextStyle::Name("Strong".into()), strong_font(14.0 * scale));
    text_styles.insert(
        TextStyle::Name("Code".into()),
        FontId::monospace(12.0 * scale),
    );
    style.text_styles = text_styles;

    style.spacing.item_spacing = egui::vec2(8.0 * scale, 8.0 * scale);
    style.spacing.button_padding = egui::vec2(12.0, 7.0);
    style.spacing.interact_size = egui::vec2(34.0, 30.0);
    style.spacing.indent = 18.0;
    style.spacing.scroll = egui::style::ScrollStyle::thin();
    style.animation_time = 0.12;
    style.visuals = visuals(&c);

    ctx.set_style(style);
}

pub fn visuals(c: &Colors) -> Visuals {
    let mut v = if c.dark {
        Visuals::dark()
    } else {
        Visuals::light()
    };
    v.dark_mode = c.dark;
    v.override_text_color = Some(c.text);
    v.panel_fill = c.bg;
    v.window_fill = c.panel;
    v.window_stroke = Stroke::new(1.0_f32, c.border);
    v.window_rounding = Rounding::same(14.0);
    v.menu_rounding = Rounding::same(10.0);
    v.window_shadow = Shadow {
        offset: egui::vec2(0.0, 12.0),
        blur: 34.0,
        spread: 0.0,
        color: Color32::from_black_alpha(if c.dark { 90 } else { 38 }),
    };
    v.popup_shadow = Shadow {
        offset: egui::vec2(0.0, 8.0),
        blur: 22.0,
        spread: 0.0,
        color: Color32::from_black_alpha(if c.dark { 80 } else { 30 }),
    };
    v.faint_bg_color = c.panel_alt;
    v.extreme_bg_color = c.panel_alt;
    v.code_bg_color = c.panel_alt;
    v.warn_fg_color = c.gold;
    v.error_fg_color = c.danger;
    v.hyperlink_color = c.accent;
    v.selection = egui::style::Selection {
        bg_fill: alpha(c.accent, if c.dark { 80 } else { 46 }),
        stroke: Stroke::new(1.0_f32, c.accent),
    };
    v.widgets.noninteractive = egui::style::WidgetVisuals {
        bg_fill: c.panel,
        weak_bg_fill: c.panel,
        bg_stroke: Stroke::new(1.0_f32, c.border),
        rounding: Rounding::same(8.0),
        fg_stroke: Stroke::new(1.0_f32, c.text),
        expansion: 0.0,
    };
    v.widgets.inactive = egui::style::WidgetVisuals {
        bg_fill: c.panel_alt,
        weak_bg_fill: c.card,
        bg_stroke: Stroke::new(1.0_f32, c.border),
        rounding: Rounding::same(9.0),
        fg_stroke: Stroke::new(1.0_f32, c.text),
        expansion: 0.0,
    };
    v.widgets.hovered = egui::style::WidgetVisuals {
        bg_fill: mix(c.card, c.accent_soft, 0.7),
        weak_bg_fill: mix(c.card, c.accent_soft, 0.7),
        bg_stroke: Stroke::new(1.0_f32, mix(c.border, c.accent, 0.45)),
        rounding: Rounding::same(9.0),
        fg_stroke: Stroke::new(1.0_f32, c.text),
        expansion: 0.0,
    };
    v.widgets.active = egui::style::WidgetVisuals {
        bg_fill: c.accent_soft,
        weak_bg_fill: c.accent_soft,
        bg_stroke: Stroke::new(1.0_f32, c.accent),
        rounding: Rounding::same(9.0),
        fg_stroke: Stroke::new(1.0_f32, c.accent),
        expansion: 0.0,
    };
    v.widgets.open = egui::style::WidgetVisuals {
        bg_fill: c.panel_alt,
        weak_bg_fill: c.panel_alt,
        bg_stroke: Stroke::new(1.0_f32, c.border_strong),
        rounding: Rounding::same(9.0),
        fg_stroke: Stroke::new(1.0_f32, c.text),
        expansion: 0.0,
    };
    v.button_frame = true;
    v.striped = false;
    v.interact_cursor = Some(egui::CursorIcon::PointingHand);
    v
}

/// A soft, deterministic colour for a person's initials.
pub fn identity_color(seed: &str, c: &Colors) -> Color32 {
    let mut hash = 0u32;
    for byte in seed.bytes() {
        hash = hash.wrapping_mul(31).wrapping_add(byte as u32);
    }
    let idx = (hash as usize) % c.chart.len();
    mix(c.chart[idx], c.card, if c.dark { 0.35 } else { 0.2 })
}

/// The colour used for a person's initials tile.
pub fn identity_text(c: &Colors) -> Color32 {
    if c.dark {
        c.text
    } else {
        c.card
    }
}
