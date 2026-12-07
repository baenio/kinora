//! Kinora's visual language: paper, ink, one clear accent, and a calm rhythm.

use std::collections::BTreeMap;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};

use eframe::egui::{
    self, Color32, FontData, FontDefinitions, FontFamily, FontId, Rounding, Shadow, Stroke,
    TextStyle, Visuals,
};

use kinora_core::{Palette, ProjectSettings, ThemeMode};

// ---------------------------------------------------------------------------
// Layout tokens. Every control uses the same heights and icon sizes so rows
// line up across the whole application.
// ---------------------------------------------------------------------------

pub const CONTROL_H: f32 = 32.0;
pub const INPUT_H: f32 = 32.0;
pub const ROW_H: f32 = 36.0;
pub const HEADER_H: f32 = 56.0;
pub const STATUS_H: f32 = 26.0;

pub const ICON_XS: f32 = 12.0;
pub const ICON_SM: f32 = 14.0;
pub const ICON_MD: f32 = 16.0;
pub const ICON_LG: f32 = 20.0;
pub const ICON_XL: f32 = 28.0;

pub const GAP_XS: f32 = 4.0;
pub const GAP_SM: f32 = 8.0;
pub const GAP_MD: f32 = 12.0;
pub const GAP_LG: f32 = 16.0;
pub const GAP_XL: f32 = 24.0;

pub const RADIUS_SM: f32 = 8.0;
pub const RADIUS_MD: f32 = 12.0;
pub const RADIUS_LG: f32 = 16.0;

static RADIUS_SCALE: AtomicU32 = AtomicU32::new(1.0_f32.to_bits());
static ANIMATIONS: AtomicBool = AtomicBool::new(true);
static ANIM_SPEED: AtomicU32 = AtomicU32::new(1.0_f32.to_bits());

pub fn set_round_scale(scale: f32) {
    RADIUS_SCALE.store(scale.clamp(0.0, 2.0).to_bits(), Ordering::Relaxed);
}

pub fn radius_scale() -> f32 {
    f32::from_bits(RADIUS_SCALE.load(Ordering::Relaxed))
}

/// The single source of truth for rounded corners. Views call this instead of
/// hard-coding a radius so the corner setting reaches every component.
pub fn round(base: f32) -> Rounding {
    Rounding::same((base * radius_scale()).max(0.0))
}

pub fn set_animation(settings: &ProjectSettings) {
    ANIMATIONS.store(settings.animations, Ordering::Relaxed);
    ANIM_SPEED.store(
        settings.animation_speed.clamp(0.5, 2.0).to_bits(),
        Ordering::Relaxed,
    );
}

pub fn animations() -> bool {
    ANIMATIONS.load(Ordering::Relaxed)
}

pub fn animation_speed() -> f32 {
    f32::from_bits(ANIM_SPEED.load(Ordering::Relaxed))
}

/// A short, responsive hover/selection animation shared by custom widgets.
pub fn anim(ctx: &egui::Context, id: egui::Id, target: bool) -> f32 {
    if !animations() {
        return if target { 1.0 } else { 0.0 };
    }
    ctx.animate_bool_with_time(id, target, 0.12 * animation_speed())
}

// ---------------------------------------------------------------------------
// Colour helpers
// ---------------------------------------------------------------------------

fn rgb(hex: u32) -> Color32 {
    Color32::from_rgb(
        ((hex >> 16) & 0xff) as u8,
        ((hex >> 8) & 0xff) as u8,
        (hex & 0xff) as u8,
    )
}

pub fn mix(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let lerp = |x: u8, y: u8| (x as f32 * (1.0 - t) + y as f32 * t).round() as u8;
    Color32::from_rgba_unmultiplied(
        lerp(a.r(), b.r()),
        lerp(a.g(), b.g()),
        lerp(a.b(), b.b()),
        lerp(a.a(), b.a()),
    )
}

pub fn alpha(color: Color32, a: u8) -> Color32 {
    Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), a)
}

fn channel_luminance(value: u8) -> f32 {
    let v = value as f32 / 255.0;
    if v <= 0.039_28 {
        v / 12.92
    } else {
        ((v + 0.055) / 1.055).powf(2.4)
    }
}

pub fn luminance(color: Color32) -> f32 {
    0.2126 * channel_luminance(color.r())
        + 0.7152 * channel_luminance(color.g())
        + 0.0722 * channel_luminance(color.b())
}

pub fn contrast(a: Color32, b: Color32) -> f32 {
    let la = luminance(a);
    let lb = luminance(b);
    let (light, dark) = if la > lb { (la, lb) } else { (lb, la) };
    (light + 0.05) / (dark + 0.05)
}

fn best_on(background: Color32) -> Color32 {
    let light = rgb(0xfbfdf7);
    let dark = rgb(0x0b120d);
    if contrast(light, background) >= contrast(dark, background) {
        light
    } else {
        dark
    }
}

fn parse_hex(value: &str) -> Option<Color32> {
    let hex = value.trim().trim_start_matches('#');
    if hex.len() != 6 {
        return None;
    }
    u32::from_str_radix(hex, 16).ok().map(rgb)
}

pub fn color_to_hex(color: Color32) -> String {
    format!("#{:02x}{:02x}{:02x}", color.r(), color.g(), color.b())
}

// ---------------------------------------------------------------------------
// Palettes
// ---------------------------------------------------------------------------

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
    let (mut accent, gold) = palette_accent(settings.palette, dark);

    if let Some(value) = settings.accent.as_deref().and_then(parse_hex) {
        accent = value;
    }

    let on_accent = best_on(accent);
    let accent_hover = if dark {
        mix(accent, Color32::WHITE, 0.12)
    } else {
        mix(accent, Color32::BLACK, 0.12)
    };

    if dark {
        let bg = rgb(0x0d140f);
        let panel = rgb(0x121a14);
        let card = rgb(0x162019);
        let accent_soft = mix(card, accent, 0.2);
        Colors {
            dark,
            bg,
            panel,
            panel_alt: rgb(0x1a251d),
            card,
            border: rgb(0x2b3a2f),
            border_strong: rgb(0x455848),
            text: rgb(0xf0ecdf),
            muted: rgb(0xabb6a8),
            faint: rgb(0x9fad9f),
            accent,
            accent_hover,
            accent_soft,
            on_accent,
            gold: if settings.accent.is_some() {
                accent
            } else {
                gold
            },
            danger: rgb(0xef9a84),
            success: rgb(0xa6d489),
            chart: [
                accent,
                rgb(0xa8cd88),
                if settings.accent.is_some() {
                    accent
                } else {
                    gold
                },
                rgb(0x8db3c0),
                rgb(0xd0a6bb),
                rgb(0x9aac93),
            ],
        }
    } else {
        let bg = rgb(0xf4efe4);
        let card = rgb(0xfffdf8);
        let accent_soft = mix(card, accent, 0.11);
        Colors {
            dark,
            bg,
            panel: rgb(0xfaf6ed),
            panel_alt: rgb(0xeee6d6),
            card,
            border: rgb(0xd9cfbc),
            border_strong: rgb(0xbcae96),
            text: rgb(0x18221a),
            muted: rgb(0x55604f),
            faint: rgb(0x626c5b),
            accent,
            accent_hover,
            accent_soft,
            on_accent,
            gold: if settings.accent.is_some() {
                accent
            } else {
                gold
            },
            danger: rgb(0x9e3927),
            success: rgb(0x356d3a),
            chart: [
                accent,
                rgb(0x5f8f45),
                if settings.accent.is_some() {
                    accent
                } else {
                    gold
                },
                rgb(0x4b7180),
                rgb(0x8a5a6d),
                rgb(0x516349),
            ],
        }
    }
}

fn palette_accent(palette: Palette, dark: bool) -> (Color32, Color32) {
    match (palette, dark) {
        (Palette::Forest, false) => (rgb(0x1d5b38), rgb(0xa9771f)),
        (Palette::Forest, true) => (rgb(0x8cc26a), rgb(0xdcb56a)),
        (Palette::Parchment, false) => (rgb(0x86552a), rgb(0x3f6b4a)),
        (Palette::Parchment, true) => (rgb(0xdcb176), rgb(0xa6cd86)),
        (Palette::Slate, false) => (rgb(0x3b5674), rgb(0xa9771f)),
        (Palette::Slate, true) => (rgb(0xa2c0da), rgb(0xdcb56a)),
        (Palette::Ocean, false) => (rgb(0x0f5c65), rgb(0xa9771f)),
        (Palette::Ocean, true) => (rgb(0x78cfcc), rgb(0xdcb56a)),
        (Palette::Plum, false) => (rgb(0x60345b), rgb(0xa9771f)),
        (Palette::Plum, true) => (rgb(0xd0a3cb), rgb(0xdcb56a)),
    }
}

// ---------------------------------------------------------------------------
// Type
// ---------------------------------------------------------------------------

#[derive(Clone, Copy)]
pub struct FontChoice {
    pub key: &'static str,
    pub label: &'static str,
    pub regular: &'static [u8],
    pub strong: &'static [u8],
}

pub const UI_FONTS: [FontChoice; 4] = [
    FontChoice {
        key: "source-sans",
        label: "Source Sans 3",
        regular: include_bytes!("../../../assets/fonts/SourceSans3-Regular.ttf"),
        strong: include_bytes!("../../../assets/fonts/SourceSans3-Semibold.ttf"),
    },
    FontChoice {
        key: "inter",
        label: "Inter",
        regular: include_bytes!("../../../assets/fonts/extra/Inter-Regular.ttf"),
        strong: include_bytes!("../../../assets/fonts/extra/Inter-SemiBold.ttf"),
    },
    FontChoice {
        key: "plex",
        label: "IBM Plex Sans",
        regular: include_bytes!("../../../assets/fonts/extra/IBMPlexSans-Regular.ttf"),
        strong: include_bytes!("../../../assets/fonts/extra/IBMPlexSans-SemiBold.ttf"),
    },
    FontChoice {
        key: "atkinson",
        label: "Atkinson Hyperlegible",
        regular: include_bytes!("../../../assets/fonts/extra/AtkinsonHyperlegible-Regular.ttf"),
        strong: include_bytes!("../../../assets/fonts/extra/AtkinsonHyperlegible-Bold.ttf"),
    },
];

pub const DISPLAY_FONTS: [FontChoice; 3] = [
    FontChoice {
        key: "source-serif",
        label: "Source Serif 4",
        regular: include_bytes!("../../../assets/fonts/SourceSerif4-Semibold.ttf"),
        strong: include_bytes!("../../../assets/fonts/SourceSerif4-Semibold.ttf"),
    },
    FontChoice {
        key: "spectral",
        label: "Spectral",
        regular: include_bytes!("../../../assets/fonts/extra/Spectral-Regular.ttf"),
        strong: include_bytes!("../../../assets/fonts/extra/Spectral-SemiBold.ttf"),
    },
    FontChoice {
        key: "libre",
        label: "Libre Baskerville",
        regular: include_bytes!("../../../assets/fonts/extra/LibreBaskerville.ttf"),
        strong: include_bytes!("../../../assets/fonts/extra/LibreBaskerville.ttf"),
    },
];

pub fn ui_font_label(key: &str) -> &'static str {
    UI_FONTS
        .iter()
        .find(|font| font.key == key)
        .map(|font| font.label)
        .unwrap_or(UI_FONTS[0].label)
}

pub fn display_font_label(key: &str) -> &'static str {
    DISPLAY_FONTS
        .iter()
        .find(|font| font.key == key)
        .map(|font| font.label)
        .unwrap_or(DISPLAY_FONTS[0].label)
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

fn font_choice<'a>(choices: &'a [FontChoice], key: &str) -> &'a FontChoice {
    choices
        .iter()
        .find(|font| font.key == key)
        .unwrap_or(&choices[0])
}

pub fn install_fonts(ctx: &egui::Context, settings: &ProjectSettings) {
    let ui = font_choice(&UI_FONTS, &settings.ui_font);
    let display = font_choice(&DISPLAY_FONTS, &settings.display_font);
    let mut fonts = FontDefinitions::default();
    fonts
        .font_data
        .insert("kinora-ui".to_owned(), FontData::from_static(ui.regular));
    fonts.font_data.insert(
        "kinora-ui-strong".to_owned(),
        FontData::from_static(ui.strong),
    );
    fonts.font_data.insert(
        "kinora-display".to_owned(),
        FontData::from_static(display.strong),
    );
    fonts.font_data.insert(
        "kinora-fallback".to_owned(),
        FontData::from_static(include_bytes!(
            "../../../assets/fonts/SourceSans3-Regular.ttf"
        )),
    );

    fonts
        .families
        .entry(FontFamily::Proportional)
        .or_default()
        .insert(0, "kinora-ui".to_owned());
    fonts
        .families
        .entry(FontFamily::Proportional)
        .or_default()
        .insert(1, "kinora-fallback".to_owned());
    fonts.families.insert(
        serif(),
        vec![
            "kinora-display".to_owned(),
            "kinora-ui".to_owned(),
            "kinora-fallback".to_owned(),
        ],
    );
    fonts.families.insert(
        strong(),
        vec![
            "kinora-ui-strong".to_owned(),
            "kinora-ui".to_owned(),
            "kinora-fallback".to_owned(),
        ],
    );
    ctx.set_fonts(fonts);
    ctx.data_mut(|data| {
        data.insert_temp(
            egui::Id::new("kinora-font-key"),
            format!("{}|{}", ui.key, display.key),
        );
    });
}

fn ensure_fonts(ctx: &egui::Context, settings: &ProjectSettings) {
    let key = format!("{}|{}", settings.ui_font, settings.display_font);
    let current = ctx.data(|data| data.get_temp::<String>(egui::Id::new("kinora-font-key")));
    if current.as_deref() != Some(key.as_str()) {
        install_fonts(ctx, settings);
    }
}

// ---------------------------------------------------------------------------
// Style
// ---------------------------------------------------------------------------

pub fn apply(ctx: &egui::Context, settings: &ProjectSettings, system_dark: bool) {
    let theme = effective_theme(settings.theme, system_dark);
    let c = colors(settings, theme);
    let scale = settings.font_scale.clamp(0.8, 1.35) * settings.density.scale();

    set_round_scale(settings.corners.scale());
    set_animation(settings);
    crate::window_frame::set_rounded(settings.corners.scale() > 0.0);
    ctx.data_mut(|data| data.insert_temp(egui::Id::new("kinora-colors"), c));
    ensure_fonts(ctx, settings);

    let mut style = (*ctx.style()).clone();
    let mut text_styles: BTreeMap<TextStyle, FontId> = BTreeMap::new();
    text_styles.insert(TextStyle::Heading, serif_font(25.0 * scale));
    text_styles.insert(TextStyle::Body, font(14.5 * scale));
    text_styles.insert(TextStyle::Button, font(13.5 * scale));
    text_styles.insert(TextStyle::Small, font(12.0 * scale));
    text_styles.insert(TextStyle::Monospace, FontId::monospace(12.5 * scale));
    text_styles.insert(TextStyle::Name("Display".into()), serif_font(40.0 * scale));
    text_styles.insert(
        TextStyle::Name("PageTitle".into()),
        serif_font(30.0 * scale),
    );
    text_styles.insert(TextStyle::Name("Section".into()), serif_font(19.0 * scale));
    text_styles.insert(TextStyle::Name("Label".into()), strong_font(11.0 * scale));
    text_styles.insert(TextStyle::Name("Strong".into()), strong_font(13.5 * scale));
    text_styles.insert(
        TextStyle::Name("Code".into()),
        FontId::monospace(12.0 * scale),
    );
    style.text_styles = text_styles;

    let unit = scale;
    style.spacing.item_spacing = egui::vec2(GAP_SM * unit, GAP_SM * unit);
    style.spacing.button_padding = egui::vec2(12.0, 6.0);
    style.spacing.interact_size = egui::vec2(34.0, CONTROL_H * unit);
    style.spacing.indent = 18.0;
    style.spacing.slider_width = 150.0;
    style.spacing.scroll = egui::style::ScrollStyle::thin();
    style.animation_time = if settings.animations {
        0.12 * settings.animation_speed.clamp(0.5, 2.0)
    } else {
        0.0
    };
    style.visuals = visuals(&c, settings.animations);

    ctx.set_style(style);
}

pub fn visuals(c: &Colors, animations: bool) -> Visuals {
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
    v.window_rounding = round(RADIUS_LG);
    v.menu_rounding = round(RADIUS_MD);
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
        bg_fill: alpha(c.accent, if c.dark { 90 } else { 52 }),
        stroke: Stroke::new(1.0_f32, c.accent),
    };

    let inactive_fill = c.panel_alt;
    let hover_fill = mix(c.panel_alt, c.accent_soft, 0.55);
    v.widgets.noninteractive = egui::style::WidgetVisuals {
        bg_fill: c.panel,
        weak_bg_fill: c.panel,
        bg_stroke: Stroke::new(1.0_f32, c.border),
        rounding: round(RADIUS_SM),
        fg_stroke: Stroke::new(1.0_f32, c.text),
        expansion: 0.0,
    };
    v.widgets.inactive = egui::style::WidgetVisuals {
        bg_fill: inactive_fill,
        weak_bg_fill: c.card,
        bg_stroke: Stroke::new(1.0_f32, c.border),
        rounding: round(RADIUS_SM),
        fg_stroke: Stroke::new(1.0_f32, c.text),
        expansion: 0.0,
    };
    v.widgets.hovered = egui::style::WidgetVisuals {
        bg_fill: hover_fill,
        weak_bg_fill: hover_fill,
        bg_stroke: Stroke::new(1.0_f32, mix(c.border, c.accent, 0.5)),
        rounding: round(RADIUS_SM),
        fg_stroke: Stroke::new(1.0_f32, c.text),
        expansion: if animations { 0.5 } else { 0.0 },
    };
    v.widgets.active = egui::style::WidgetVisuals {
        bg_fill: c.accent_soft,
        weak_bg_fill: c.accent_soft,
        bg_stroke: Stroke::new(1.0_f32, c.accent),
        rounding: round(RADIUS_SM),
        fg_stroke: Stroke::new(1.0_f32, c.text),
        expansion: 0.0,
    };
    v.widgets.open = egui::style::WidgetVisuals {
        bg_fill: c.panel_alt,
        weak_bg_fill: c.panel_alt,
        bg_stroke: Stroke::new(1.0_f32, c.border_strong),
        rounding: round(RADIUS_SM),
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

#[cfg(test)]
mod tests {
    use super::*;

    fn settings(palette: Palette, theme: ThemeMode) -> ProjectSettings {
        ProjectSettings {
            palette,
            theme,
            ..ProjectSettings::default()
        }
    }

    #[test]
    fn body_text_has_sufficient_contrast() {
        for palette in Palette::ALL {
            for theme in [ThemeMode::Light, ThemeMode::Dark] {
                let c = colors(&settings(palette, theme), effective_theme(theme, false));
                assert!(
                    contrast(c.text, c.bg) >= 7.0,
                    "{palette:?} {theme:?} text on background: {}",
                    contrast(c.text, c.bg)
                );
                assert!(
                    contrast(c.text, c.card) >= 7.0,
                    "{palette:?} {theme:?} text on card: {}",
                    contrast(c.text, c.card)
                );
                assert!(
                    contrast(c.text, c.panel) >= 7.0,
                    "{palette:?} {theme:?} text on panel: {}",
                    contrast(c.text, c.panel)
                );
                assert!(
                    contrast(c.muted, c.bg) >= 4.5,
                    "{palette:?} {theme:?} muted on background: {}",
                    contrast(c.muted, c.bg)
                );
                assert!(
                    contrast(c.faint, c.card) >= 4.5,
                    "{palette:?} {theme:?} faint on card: {}",
                    contrast(c.faint, c.card)
                );
                assert!(
                    contrast(c.accent, c.bg) >= 3.0,
                    "{palette:?} {theme:?} accent on background: {}",
                    contrast(c.accent, c.bg)
                );
                assert!(
                    contrast(c.on_accent, c.accent) >= 4.5,
                    "{palette:?} {theme:?} on-accent: {}",
                    contrast(c.on_accent, c.accent)
                );
            }
        }
    }

    #[test]
    fn custom_accents_pick_a_readable_foreground() {
        for hex in ["#ffd400", "#101010", "#d03030", "#4f6f91", "#ffffff"] {
            let s = ProjectSettings {
                accent: Some(hex.to_string()),
                ..ProjectSettings::default()
            };
            let c = colors(&s, EffectiveTheme::Dark);
            assert!(contrast(c.on_accent, c.accent) >= 4.5, "{hex}");
        }
    }

    #[test]
    fn corner_styles_scale_from_tokens() {
        assert_eq!(kinora_core::CornerStyle::Sharp.scale(), 0.0);
        assert!(kinora_core::CornerStyle::Extra.scale() > 1.0);
    }
}
