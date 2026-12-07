//! Shared widgets. Heights, radii, paddings and icon sizes come from the
//! design tokens in `theme`, so every control lines up with its neighbours.

use eframe::egui::{
    self, Align, Align2, Color32, Frame, Layout, Margin, Rect, Response, RichText, Sense, Stroke,
    Ui, Vec2,
};

use crate::theme::{self, Colors};

pub const CARD_RADIUS: f32 = theme::RADIUS_LG;
pub const BUTTON_RADIUS: f32 = 9.0;
pub const BUTTON_HEIGHT: f32 = theme::CONTROL_H;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Icon {
    Search,
    Theme,
    Settings,
    Undo,
    Redo,
    Close,
    Plus,
    Person,
    ChevronLeft,
    ChevronRight,
    ChevronDown,
    Minimize,
    Maximize,
    Restore,
}

// ---------------------------------------------------------------------------
// Surfaces
// ---------------------------------------------------------------------------

pub fn card<R>(ui: &mut Ui, c: &Colors, add: impl FnOnce(&mut Ui) -> R) -> egui::InnerResponse<R> {
    Frame::none()
        .fill(c.card)
        .stroke(Stroke::new(1.0_f32, c.border))
        .rounding(theme::round(CARD_RADIUS))
        .inner_margin(Margin::same(theme::GAP_LG))
        .show(ui, add)
}

pub fn soft_card<R>(
    ui: &mut Ui,
    c: &Colors,
    add: impl FnOnce(&mut Ui) -> R,
) -> egui::InnerResponse<R> {
    Frame::none()
        .fill(c.panel_alt)
        .stroke(Stroke::new(1.0_f32, c.border))
        .rounding(theme::round(CARD_RADIUS))
        .inner_margin(Margin::same(theme::GAP_LG))
        .show(ui, add)
}

// ---------------------------------------------------------------------------
// Buttons
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Primary,
    Secondary,
    Ghost,
    Danger,
}

fn danger_foreground(c: &Colors) -> Color32 {
    if theme::contrast(c.danger, Color32::WHITE) >= theme::contrast(c.danger, c.bg) {
        Color32::WHITE
    } else {
        c.bg
    }
}

fn button(ui: &mut Ui, text: &str, icon: Option<&str>, kind: Kind, c: &Colors) -> Response {
    let galley = ui
        .painter()
        .layout_no_wrap(text.to_string(), theme::strong_font(13.0), c.text);
    let icon_space = if icon.is_some() {
        theme::ICON_SM + theme::GAP_SM
    } else {
        0.0
    };
    let width = galley.size().x + icon_space + 28.0;
    let (rect, response) = ui.allocate_exact_size(Vec2::new(width, BUTTON_HEIGHT), Sense::click());
    let hover = theme::anim(ui.ctx(), response.id, response.hovered());
    let focused = response.has_focus();

    let (fill, stroke, ink) = match kind {
        Kind::Primary => (
            theme::mix(c.accent, c.accent_hover, hover),
            Stroke::NONE,
            c.on_accent,
        ),
        Kind::Secondary => {
            let fill = theme::mix(c.card, c.panel_alt, hover);
            let stroke = if hover > 0.2 {
                Stroke::new(1.0_f32, theme::mix(c.border, c.border_strong, hover))
            } else {
                Stroke::new(1.0_f32, c.border)
            };
            (fill, stroke, c.text)
        }
        Kind::Ghost => (
            theme::alpha(c.panel_alt, (200.0 * hover) as u8),
            Stroke::NONE,
            theme::mix(c.muted, c.text, hover),
        ),
        Kind::Danger => (
            theme::mix(c.danger, theme::mix(c.danger, Color32::WHITE, 0.08), hover),
            Stroke::NONE,
            danger_foreground(c),
        ),
    };

    ui.painter()
        .rect(rect, theme::round(BUTTON_RADIUS), fill, stroke);
    if focused {
        ui.painter().rect_stroke(
            rect.expand(1.5),
            theme::round(BUTTON_RADIUS + 1.5),
            Stroke::new(2.0_f32, c.accent),
        );
    }

    let mut text_left = rect.left() + 14.0;
    if let Some(icon) = icon {
        crate::lucide::paint(
            ui.painter(),
            Rect::from_center_size(
                egui::pos2(text_left + theme::ICON_SM / 2.0, rect.center().y),
                Vec2::splat(theme::ICON_SM),
            ),
            icon,
            ink,
        );
        text_left += theme::ICON_SM + theme::GAP_SM;
    }
    ui.painter().galley(
        egui::pos2(text_left, rect.center().y - galley.size().y / 2.0),
        galley,
        ink,
    );
    response.on_hover_cursor(egui::CursorIcon::PointingHand)
}

pub fn primary_button(ui: &mut Ui, text: &str) -> Response {
    let c = colors(ui);
    button(ui, text, None, Kind::Primary, &c)
}

pub fn accent_button(ui: &mut Ui, text: &str, c: &Colors) -> Response {
    button(ui, text, None, Kind::Primary, c)
}

pub fn danger_button(ui: &mut Ui, text: &str, c: &Colors) -> Response {
    button(ui, text, None, Kind::Danger, c)
}

pub fn secondary_button(ui: &mut Ui, text: &str) -> Response {
    let c = colors(ui);
    button(ui, text, None, Kind::Secondary, &c)
}

pub fn ghost_button(ui: &mut Ui, text: &str) -> Response {
    let c = colors(ui);
    button(ui, text, None, Kind::Ghost, &c)
}

pub fn icon_button(ui: &mut Ui, name: &str, tooltip: &str) -> Response {
    let c = colors(ui);
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(theme::CONTROL_H), Sense::click());
    let hover = theme::anim(ui.ctx(), response.id, response.hovered());
    if hover > 0.01 {
        ui.painter().rect_filled(
            rect,
            theme::round(BUTTON_RADIUS - 1.0),
            theme::alpha(c.panel_alt, (235.0 * hover) as u8),
        );
    }
    crate::lucide::paint(
        ui.painter(),
        Rect::from_center_size(rect.center(), Vec2::splat(theme::ICON_MD)),
        name,
        theme::mix(c.muted, c.text, hover),
    );
    if response.has_focus() {
        ui.painter().rect_stroke(
            rect.shrink(1.0),
            theme::round(BUTTON_RADIUS - 1.0),
            Stroke::new(2.0_f32, c.accent),
        );
    }
    response
        .on_hover_cursor(egui::CursorIcon::PointingHand)
        .on_hover_text(tooltip)
}

/// A square primary action for the icon rail.
pub fn primary_icon_button(ui: &mut Ui, icon: &str, tooltip: &str, c: &Colors) -> Response {
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(40.0), Sense::click());
    let hover = theme::anim(ui.ctx(), response.id, response.hovered());
    let fill = theme::mix(c.accent, c.accent_hover, hover);
    ui.painter().rect_filled(rect, theme::round(10.0), fill);
    if response.has_focus() {
        ui.painter().rect_stroke(
            rect.expand(1.5),
            theme::round(10.0),
            Stroke::new(2.0_f32, c.accent),
        );
    }
    crate::lucide::paint(
        ui.painter(),
        Rect::from_center_size(rect.center(), Vec2::splat(theme::ICON_LG)),
        icon,
        c.on_accent,
    );
    response
        .on_hover_cursor(egui::CursorIcon::PointingHand)
        .on_hover_text(tooltip)
}

/// A primary action that fills the available width, for the navigation rail.
pub fn primary_button_full(ui: &mut Ui, icon: &str, text: &str) -> Response {
    let c = colors(ui);
    let width = ui.available_width();
    let (rect, response) = ui.allocate_exact_size(Vec2::new(width, BUTTON_HEIGHT), Sense::click());
    let hover = theme::anim(ui.ctx(), response.id, response.hovered());
    ui.painter().rect_filled(
        rect,
        theme::round(BUTTON_RADIUS),
        theme::mix(c.accent, c.accent_hover, hover),
    );
    if response.has_focus() {
        ui.painter().rect_stroke(
            rect.expand(1.5),
            theme::round(BUTTON_RADIUS + 1.5),
            Stroke::new(2.0_f32, c.accent),
        );
    }
    let galley =
        ui.painter()
            .layout_no_wrap(text.to_string(), theme::strong_font(13.0), c.on_accent);
    let group = theme::ICON_SM + theme::GAP_SM + galley.size().x;
    let left = rect.center().x - group / 2.0;
    crate::lucide::paint(
        ui.painter(),
        Rect::from_center_size(
            egui::pos2(left + theme::ICON_SM / 2.0, rect.center().y),
            Vec2::splat(theme::ICON_SM),
        ),
        icon,
        c.on_accent,
    );
    ui.painter().galley(
        egui::pos2(
            left + theme::ICON_SM + theme::GAP_SM,
            rect.center().y - galley.size().y / 2.0,
        ),
        galley,
        c.on_accent,
    );
    response.on_hover_cursor(egui::CursorIcon::PointingHand)
}

pub fn primary_button_icon(ui: &mut Ui, icon: &str, text: &str) -> Response {
    let c = colors(ui);
    button(ui, text, Some(icon), Kind::Primary, &c)
}

pub fn secondary_button_icon(ui: &mut Ui, icon: &str, text: &str) -> Response {
    let c = colors(ui);
    button(ui, text, Some(icon), Kind::Secondary, &c)
}

pub fn painted_icon_button(ui: &mut Ui, icon: Icon, tooltip: &str) -> Response {
    let name = icon_name(icon);
    let response = icon_button(ui, name, tooltip);
    let c = colors(ui);
    let hover = theme::anim(ui.ctx(), response.id, response.hovered());
    crate::lucide::paint(
        ui.painter(),
        Rect::from_center_size(response.rect.center(), Vec2::splat(theme::ICON_MD)),
        name,
        theme::mix(c.muted, c.text, hover),
    );
    response
}

pub fn painted_icon_button_enabled(
    ui: &mut Ui,
    icon: Icon,
    tooltip: &str,
    enabled: bool,
) -> Response {
    let c = colors(ui);
    let name = icon_name(icon);
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(theme::CONTROL_H), Sense::click());
    let hover = if enabled {
        theme::anim(ui.ctx(), response.id, response.hovered())
    } else {
        0.0
    };
    if hover > 0.01 {
        ui.painter().rect_filled(
            rect,
            theme::round(BUTTON_RADIUS - 1.0),
            theme::alpha(c.panel_alt, (235.0 * hover) as u8),
        );
    }
    crate::lucide::paint(
        ui.painter(),
        Rect::from_center_size(rect.center(), Vec2::splat(theme::ICON_MD)),
        name,
        if enabled {
            theme::mix(c.muted, c.text, hover)
        } else {
            c.faint
        },
    );
    if enabled {
        response
            .on_hover_cursor(egui::CursorIcon::PointingHand)
            .on_hover_text(tooltip)
    } else {
        response
    }
}

fn icon_name(icon: Icon) -> &'static str {
    match icon {
        Icon::Search => "search",
        Icon::Theme => "sun",
        Icon::Settings => "settings",
        Icon::Undo => "undo-2",
        Icon::Redo => "redo-2",
        Icon::Close => "x",
        Icon::Plus => "plus",
        Icon::Person => "users",
        Icon::ChevronLeft => "chevron-left",
        Icon::ChevronRight => "chevron-right",
        Icon::ChevronDown => "chevron-down",
        Icon::Minimize => "minus",
        Icon::Maximize => "square",
        Icon::Restore => "copy",
    }
}

pub fn paint_icon(painter: &egui::Painter, rect: egui::Rect, icon: Icon, color: Color32) {
    crate::lucide::paint(painter, rect, icon_name(icon), color);
}

// ---------------------------------------------------------------------------
// Small elements
// ---------------------------------------------------------------------------

pub fn pill(ui: &mut Ui, text: &str, fill: Color32, text_color: Color32) -> Response {
    Frame::none()
        .fill(fill)
        .rounding(theme::round(999.0))
        .inner_margin(Margin::symmetric(9.0, 3.0))
        .show(ui, |ui| {
            ui.label(
                RichText::new(text)
                    .size(10.5)
                    .family(theme::strong())
                    .color(text_color),
            );
        })
        .response
}

pub fn chip(ui: &mut Ui, text: &str, selected: bool, c: &Colors) -> Response {
    chip_impl(ui, text, None, selected, c)
}

pub fn chip_with_icon(ui: &mut Ui, icon: &str, text: &str, selected: bool, c: &Colors) -> Response {
    chip_impl(ui, text, Some(icon), selected, c)
}

fn chip_impl(ui: &mut Ui, text: &str, icon: Option<&str>, selected: bool, c: &Colors) -> Response {
    let galley = ui.painter().layout_no_wrap(
        text.to_string(),
        theme::strong_font(11.5),
        if selected { c.on_accent } else { c.text },
    );
    let icon_space = if icon.is_some() {
        theme::ICON_XS + 6.0
    } else {
        0.0
    };
    let (rect, response) = ui.allocate_exact_size(
        Vec2::new(galley.size().x + icon_space + 22.0, 28.0),
        Sense::click(),
    );
    let hover = theme::anim(ui.ctx(), response.id, response.hovered());
    let (fill, stroke, ink) = if selected {
        (c.accent, Stroke::NONE, c.on_accent)
    } else {
        (
            theme::mix(c.card, c.panel_alt, hover),
            Stroke::new(
                1.0_f32,
                theme::mix(c.border, c.border_strong, hover.max(0.2)),
            ),
            theme::mix(c.text, c.accent, hover),
        )
    };
    ui.painter().rect(rect, theme::round(999.0), fill, stroke);
    let mut left = rect.left() + 11.0;
    if let Some(icon) = icon {
        crate::lucide::paint(
            ui.painter(),
            Rect::from_center_size(
                egui::pos2(left + theme::ICON_XS / 2.0, rect.center().y),
                Vec2::splat(theme::ICON_XS),
            ),
            icon,
            ink,
        );
        left += theme::ICON_XS + 6.0;
    }
    ui.painter().galley(
        egui::pos2(left, rect.center().y - galley.size().y / 2.0),
        galley,
        ink,
    );
    response.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// A small animated switch. The caller owns the value; `clicked()` reports a change.
pub fn toggle(ui: &mut Ui, value: &mut bool, c: &Colors) -> Response {
    let (rect, response) = ui.allocate_exact_size(Vec2::new(38.0, 22.0), Sense::click());
    let t = theme::anim(ui.ctx(), response.id, *value);
    let fill = theme::mix(c.panel_alt, c.accent, t);
    let stroke = Stroke::new(1.0_f32, theme::mix(c.border, c.accent, t));
    ui.painter().rect(rect, theme::round(999.0), fill, stroke);
    let knob_x = rect.left() + 11.0 + (rect.width() - 22.0) * t;
    ui.painter()
        .circle_filled(egui::pos2(knob_x, rect.center().y), 8.0, c.on_accent);
    if response.has_focus() {
        ui.painter().rect_stroke(
            rect.expand(1.5),
            theme::round(999.0),
            Stroke::new(2.0_f32, c.accent),
        );
    }
    if response.clicked() {
        *value = !*value;
    }
    response
        .on_hover_cursor(egui::CursorIcon::PointingHand)
        .on_hover_text(if *value { "On" } else { "Off" })
}

pub fn avatar(ui: &mut Ui, initials: &str, size: f32, seed: &str, c: &Colors) -> Response {
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(size), Sense::hover());
    let fill = theme::identity_color(seed, c);
    ui.painter()
        .rect_filled(rect, theme::round(size * 0.28), fill);
    ui.painter().text(
        rect.center(),
        Align2::CENTER_CENTER,
        initials,
        theme::strong_font(size * 0.34),
        theme::identity_text(c),
    );
    response
}

pub fn avatar_bordered(
    ui: &mut Ui,
    initials: &str,
    size: f32,
    seed: &str,
    c: &Colors,
    border: Color32,
) -> Response {
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(size), Sense::hover());
    let fill = theme::identity_color(seed, c);
    ui.painter()
        .rect_filled(rect, theme::round(size * 0.28), fill);
    ui.painter().rect_stroke(
        rect,
        theme::round(size * 0.28),
        Stroke::new(2.0_f32, border),
    );
    ui.painter().text(
        rect.center(),
        Align2::CENTER_CENTER,
        initials,
        theme::strong_font(size * 0.34),
        theme::identity_text(c),
    );
    response
}

pub fn label(ui: &mut Ui, text: &str, c: &Colors) {
    ui.label(
        RichText::new(text)
            .size(10.5)
            .family(theme::strong())
            .color(c.faint)
            .text_style(egui::TextStyle::Name("Label".into())),
    );
}

pub fn section_title(ui: &mut Ui, text: &str, c: &Colors) {
    ui.label(
        RichText::new(text)
            .size(18.0)
            .family(theme::serif())
            .color(c.text),
    );
}

pub fn page_title(ui: &mut Ui, title: &str, subtitle: &str, c: &Colors) {
    let width = (ui.available_width() - 240.0).max(280.0);
    ui.vertical(|ui| {
        ui.set_max_width(width);
        ui.label(
            RichText::new(title)
                .text_style(egui::TextStyle::Name("PageTitle".into()))
                .color(c.text),
        );
        if !subtitle.is_empty() {
            ui.add(egui::Label::new(RichText::new(subtitle).size(12.5).color(c.muted)).wrap());
        }
    });
}

pub fn divider(ui: &mut Ui, c: &Colors) {
    ui.add_space(theme::GAP_SM);
    let width = ui.available_width();
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, 1.0), Sense::hover());
    ui.painter().hline(
        rect.x_range(),
        rect.center().y,
        Stroke::new(1.0_f32, c.border),
    );
    ui.add_space(theme::GAP_SM);
}

pub fn stat_card(ui: &mut Ui, c: &Colors, label_text: &str, value: &str, hint: &str) -> Response {
    Frame::none()
        .fill(c.card)
        .stroke(Stroke::new(1.0_f32, c.border))
        .rounding(theme::round(theme::RADIUS_MD))
        .inner_margin(Margin::same(theme::GAP_LG))
        .show(ui, |ui| {
            ui.set_width(ui.available_width().max(90.0));
            ui.label(
                RichText::new(label_text.to_uppercase())
                    .size(10.0)
                    .family(theme::strong())
                    .color(c.faint),
            );
            ui.add_space(theme::GAP_XS);
            ui.label(
                RichText::new(value)
                    .size(27.0)
                    .family(theme::serif())
                    .color(c.accent),
            );
            if !hint.is_empty() {
                ui.add(egui::Label::new(RichText::new(hint).size(11.0).color(c.muted)).truncate());
            }
        })
        .response
}

pub fn empty_state(
    ui: &mut Ui,
    c: &Colors,
    glyph: &str,
    title: &str,
    body: &str,
    action: Option<&str>,
) -> bool {
    let mut clicked = false;
    ui.add_space(theme::GAP_XL);
    ui.vertical_centered(|ui| {
        let (rect, _) = ui.allocate_exact_size(Vec2::splat(56.0), Sense::hover());
        ui.painter()
            .circle_filled(rect.center(), 28.0, c.accent_soft);
        crate::lucide::paint(ui.painter(), rect.shrink(14.0), glyph, c.accent);
        ui.add_space(theme::GAP_MD);
        ui.label(
            RichText::new(title)
                .size(21.0)
                .family(theme::serif())
                .color(c.text),
        );
        ui.add_space(theme::GAP_XS);
        ui.label(
            RichText::new(body)
                .size(13.0)
                .color(c.muted)
                .text_style(egui::TextStyle::Body),
        );
        if let Some(action) = action {
            ui.add_space(theme::GAP_MD);
            clicked = primary_button(ui, action).clicked();
        }
    });
    ui.add_space(theme::GAP_XL);
    clicked
}

pub fn interactive_row<R>(
    ui: &mut Ui,
    c: &Colors,
    height: f32,
    id: impl std::hash::Hash,
    add: impl FnOnce(&mut Ui) -> R,
) -> (Response, R) {
    let _ = id;
    let width = ui.available_width();
    let (rect, response) = ui.allocate_exact_size(Vec2::new(width, height), Sense::click());
    let response = response.on_hover_cursor(egui::CursorIcon::PointingHand);
    let hover = theme::anim(ui.ctx(), response.id, response.hovered());
    if hover > 0.01 || response.has_focus() {
        ui.painter().rect_filled(
            rect,
            theme::round(10.0),
            theme::mix(
                c.panel_alt,
                c.accent_soft,
                if response.is_pointer_button_down_on() {
                    0.8
                } else {
                    hover
                },
            ),
        );
    }
    if response.has_focus() {
        ui.painter()
            .rect_stroke(rect, theme::round(10.0), Stroke::new(2.0_f32, c.accent));
    }
    let inner = ui.allocate_new_ui(
        egui::UiBuilder::new().max_rect(rect.shrink2(Vec2::new(10.0, 0.0))),
        |ui| {
            ui.set_height(height);
            ui.horizontal(add)
        },
    );
    (response, inner.inner.inner)
}

pub fn bar_row(
    ui: &mut Ui,
    c: &Colors,
    label: &str,
    value: f32,
    max: f32,
    color: Color32,
) -> Response {
    let width = ui.available_width();
    ui.horizontal(|ui| {
        ui.add_sized(
            [width * 0.32, 18.0],
            egui::Label::new(RichText::new(label).size(12.5).color(c.text)).truncate(),
        );
        let (rect, response) = ui.allocate_exact_size(Vec2::new(width * 0.58, 8.0), Sense::hover());
        ui.painter()
            .rect_filled(rect, theme::round(4.0), c.panel_alt);
        let fraction = if max > 0.0 {
            (value / max).clamp(0.0, 1.0)
        } else {
            0.0
        };
        let filled =
            Rect::from_min_size(rect.min, Vec2::new(rect.width() * fraction, rect.height()));
        ui.painter().rect_filled(filled, theme::round(4.0), color);
        ui.label(
            RichText::new(format!("{}", value as i64))
                .size(11.5)
                .color(c.muted),
        );
        response
    })
    .inner
}

pub fn progress_ring(
    ui: &mut Ui,
    c: &Colors,
    fraction: f32,
    size: f32,
    center_text: &str,
) -> Response {
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(size), Sense::hover());
    let center = rect.center();
    let radius = size * 0.42;
    ui.painter()
        .circle_stroke(center, radius, Stroke::new(6.0_f32, c.panel_alt));
    let fraction = fraction.clamp(0.0, 1.0);
    let steps = 48;
    let points: Vec<egui::Pos2> = (0..=steps)
        .map(|i| {
            let angle = -std::f32::consts::FRAC_PI_2
                + (i as f32 / steps as f32) * fraction * std::f32::consts::TAU;
            center + Vec2::new(angle.cos(), angle.sin()) * radius
        })
        .collect();
    if points.len() > 1 {
        ui.painter()
            .add(egui::Shape::line(points, Stroke::new(6.0_f32, c.accent)));
    }
    ui.painter().text(
        center,
        Align2::CENTER_CENTER,
        center_text,
        theme::serif_font(size * 0.2),
        c.text,
    );
    response
}

pub fn mini_person(
    ui: &mut Ui,
    c: &Colors,
    initials: &str,
    seed: &str,
    name: &str,
    detail: &str,
) -> Response {
    let response = ui
        .horizontal(|ui| {
            avatar(ui, initials, 28.0, seed, c);
            ui.add_space(theme::GAP_XS);
            ui.vertical(|ui| {
                ui.label(
                    RichText::new(name)
                        .size(13.0)
                        .family(theme::strong())
                        .color(c.text),
                );
                ui.label(RichText::new(detail).size(11.0).color(c.muted));
            });
        })
        .response;
    response.interact(Sense::click())
}

pub fn check_row(ui: &mut Ui, c: &Colors, selected: bool, text: &str) -> Response {
    ui.selectable_label(
        selected,
        RichText::new(text)
            .size(13.0)
            .color(if selected { c.accent } else { c.text }),
    )
}

pub fn shortcut_hint(ui: &mut Ui, c: &Colors, text: &str) {
    Frame::none()
        .fill(c.panel_alt)
        .rounding(theme::round(6.0))
        .inner_margin(Margin::symmetric(6.0, 2.0))
        .show(ui, |ui| {
            ui.label(
                RichText::new(text)
                    .size(10.0)
                    .family(theme::strong())
                    .color(c.faint),
            );
        });
}

pub fn colors(ui: &Ui) -> Colors {
    if let Some(c) = ui.data(|d| d.get_temp::<Colors>(egui::Id::new("kinora-colors"))) {
        return c;
    }
    let dark = ui.visuals().dark_mode;
    let palette = ui
        .data(|d| d.get_temp::<PaletteHolder>(egui::Id::new("kinora-palette")))
        .map(|p| p.0)
        .unwrap_or(kinora_core::Palette::Forest);
    let settings = kinora_core::ProjectSettings {
        palette,
        ..kinora_core::ProjectSettings::default()
    };
    theme::colors(
        &settings,
        if dark {
            theme::EffectiveTheme::Dark
        } else {
            theme::EffectiveTheme::Light
        },
    )
}

#[derive(Clone, Copy)]
struct PaletteHolder(kinora_core::Palette);

pub fn set_palette(ctx: &egui::Context, palette: kinora_core::Palette) {
    ctx.data_mut(|d| d.insert_temp(egui::Id::new("kinora-palette"), PaletteHolder(palette)));
}

pub fn wrapped(ui: &mut Ui, text: &str, size: f32, color: Color32) {
    ui.add(
        egui::Label::new(RichText::new(text).size(size).color(color))
            .wrap()
            .selectable(false),
    );
}

pub fn right_aligned(ui: &mut Ui, add: impl FnOnce(&mut Ui)) {
    ui.with_layout(Layout::right_to_left(Align::Center), add);
}

pub fn centered(ui: &mut Ui, add: impl FnOnce(&mut Ui)) {
    ui.with_layout(Layout::top_down(Align::Center), add);
}

pub fn small_input(ui: &mut Ui, text: &mut String, hint: &str, width: f32) -> Response {
    ui.add_sized(
        [width, theme::INPUT_H],
        egui::TextEdit::singleline(text)
            .hint_text(RichText::new(hint).size(12.5))
            .desired_width(width),
    )
}

pub fn multiline(ui: &mut Ui, text: &mut String, hint: &str, rows: usize) -> Response {
    ui.add(
        egui::TextEdit::multiline(text)
            .hint_text(RichText::new(hint).size(12.5))
            .desired_rows(rows)
            .desired_width(ui.available_width()),
    )
}

pub fn kv_row(ui: &mut Ui, c: &Colors, key: &str, value: &str) {
    ui.horizontal_top(|ui| {
        ui.add_sized(
            [96.0, 18.0],
            egui::Label::new(RichText::new(key).size(11.5).color(c.faint)),
        );
        let width = (ui.available_width() - 2.0).max(48.0);
        ui.add_sized(
            [width, 18.0],
            egui::Label::new(RichText::new(value).size(12.5).color(c.text)).truncate(),
        )
        .on_hover_text(value);
    });
}

pub fn sex_dot(sex: kinora_core::Sex) -> &'static str {
    match sex {
        kinora_core::Sex::Male => "M",
        kinora_core::Sex::Female => "F",
        _ => "?",
    }
}

pub fn event_mark(kind: kinora_core::EventKind) -> &'static str {
    crate::lucide::event_icon(kind)
}
