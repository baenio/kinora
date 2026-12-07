use eframe::egui::{
    self, Align, Align2, Color32, Frame, Layout, Margin, Rect, Response, RichText, Rounding, Sense,
    Stroke, Ui, Vec2,
};

use crate::theme::{self, Colors};

pub const CARD_RADIUS: f32 = 14.0;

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

pub fn card<R>(ui: &mut Ui, c: &Colors, add: impl FnOnce(&mut Ui) -> R) -> egui::InnerResponse<R> {
    Frame::none()
        .fill(c.card)
        .stroke(Stroke::new(1.0_f32, c.border))
        .rounding(Rounding::same(CARD_RADIUS))
        .inner_margin(Margin::same(18.0))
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
        .rounding(Rounding::same(CARD_RADIUS))
        .inner_margin(Margin::same(16.0))
        .show(ui, add)
}

pub fn primary_button(ui: &mut Ui, text: &str) -> Response {
    let c = colors(ui);
    ui.add(
        egui::Button::new(
            RichText::new(text)
                .color(c.on_accent)
                .family(theme::strong())
                .size(13.5),
        )
        .fill(c.accent)
        .stroke(Stroke::NONE)
        .rounding(Rounding::same(9.0))
        .min_size(Vec2::new(0.0, 32.0)),
    )
}

pub fn accent_button(ui: &mut Ui, text: &str, c: &Colors) -> Response {
    ui.add(
        egui::Button::new(
            RichText::new(text)
                .color(c.on_accent)
                .family(theme::strong())
                .size(13.5),
        )
        .fill(c.accent)
        .stroke(Stroke::NONE)
        .rounding(Rounding::same(9.0))
        .min_size(Vec2::new(0.0, 32.0)),
    )
}

pub fn danger_button(ui: &mut Ui, text: &str, c: &Colors) -> Response {
    ui.add(
        egui::Button::new(
            RichText::new(text)
                .color(c.on_accent)
                .family(theme::strong())
                .size(13.5),
        )
        .fill(c.danger)
        .stroke(Stroke::NONE)
        .rounding(Rounding::same(9.0))
        .min_size(Vec2::new(0.0, 32.0)),
    )
}

pub fn secondary_button(ui: &mut Ui, text: &str) -> Response {
    ui.add(
        egui::Button::new(RichText::new(text).size(13.5))
            .rounding(Rounding::same(9.0))
            .min_size(Vec2::new(0.0, 32.0)),
    )
}

pub fn ghost_button(ui: &mut Ui, text: &str) -> Response {
    ui.add(
        egui::Button::new(RichText::new(text).size(13.5))
            .frame(false)
            .rounding(Rounding::same(8.0)),
    )
}

pub fn icon_button(ui: &mut Ui, name: &str, tooltip: &str) -> Response {
    let c = colors(ui);
    crate::lucide::button(ui, name, tooltip, &c)
}

pub fn primary_button_icon(ui: &mut Ui, icon: &str, text: &str) -> Response {
    let c = colors(ui);
    let galley =
        ui.painter()
            .layout_no_wrap(text.to_string(), theme::strong_font(13.5), c.on_accent);
    let width = galley.size().x + 52.0;
    let (rect, response) = ui.allocate_exact_size(Vec2::new(width, 32.0), Sense::click());
    let fill = if response.hovered() {
        c.accent_hover
    } else {
        c.accent
    };
    ui.painter().rect_filled(rect, Rounding::same(9.0), fill);
    crate::lucide::paint(
        ui.painter(),
        Rect::from_center_size(
            egui::pos2(rect.left() + 17.0, rect.center().y),
            Vec2::splat(14.0),
        ),
        icon,
        c.on_accent,
    );
    ui.painter().galley(
        egui::pos2(rect.left() + 31.0, rect.center().y - galley.size().y / 2.0),
        galley,
        c.on_accent,
    );
    response
}

pub fn secondary_button_icon(ui: &mut Ui, icon: &str, text: &str) -> Response {
    let c = colors(ui);
    let galley = ui
        .painter()
        .layout_no_wrap(text.to_string(), theme::strong_font(13.0), c.text);
    let (rect, response) =
        ui.allocate_exact_size(Vec2::new(galley.size().x + 46.0, 32.0), Sense::click());
    let fill = if response.hovered() {
        c.panel_alt
    } else {
        c.card
    };
    let stroke = if response.hovered() {
        Stroke::new(1.0_f32, c.border_strong)
    } else {
        Stroke::new(1.0_f32, c.border)
    };
    ui.painter().rect(rect, Rounding::same(9.0), fill, stroke);
    crate::lucide::paint(
        ui.painter(),
        Rect::from_center_size(
            egui::pos2(rect.left() + 17.0, rect.center().y),
            Vec2::splat(13.0),
        ),
        icon,
        c.muted,
    );
    ui.painter().galley(
        egui::pos2(rect.left() + 30.0, rect.center().y - galley.size().y / 2.0),
        galley,
        c.text,
    );
    response
}

pub fn painted_icon_button(ui: &mut Ui, icon: Icon, tooltip: &str) -> Response {
    let c = colors(ui);
    let (rect, response) = ui.allocate_exact_size(Vec2::new(30.0, 30.0), Sense::click());
    if response.hovered() {
        ui.painter()
            .rect_filled(rect, Rounding::same(8.0), c.panel_alt);
    }
    paint_icon(ui.painter(), rect.shrink(7.0), icon, c.text);
    response.on_hover_text(tooltip)
}

pub fn painted_icon_button_enabled(
    ui: &mut Ui,
    icon: Icon,
    tooltip: &str,
    enabled: bool,
) -> Response {
    let c = colors(ui);
    let (rect, response) = ui.allocate_exact_size(Vec2::new(30.0, 30.0), Sense::click());
    if response.hovered() && enabled {
        ui.painter()
            .rect_filled(rect, Rounding::same(8.0), c.panel_alt);
    }
    paint_icon(
        ui.painter(),
        rect.shrink(7.0),
        icon,
        if enabled { c.text } else { c.faint },
    );
    if enabled {
        response.on_hover_text(tooltip)
    } else {
        response
    }
}

pub fn paint_icon(painter: &egui::Painter, rect: egui::Rect, icon: Icon, color: Color32) {
    let name = match icon {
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
    };
    crate::lucide::paint(painter, rect, name, color);
}

pub fn pill(ui: &mut Ui, text: &str, fill: Color32, text_color: Color32) -> Response {
    Frame::none()
        .fill(fill)
        .rounding(Rounding::same(99.0))
        .inner_margin(Margin::symmetric(9.0, 3.0))
        .show(ui, |ui| {
            ui.label(
                RichText::new(text)
                    .size(11.0)
                    .family(theme::strong())
                    .color(text_color),
            )
        })
        .response
}

pub fn chip_with_icon(ui: &mut Ui, icon: &str, text: &str, selected: bool, c: &Colors) -> Response {
    let fill = if selected { c.accent } else { c.card };
    let text_color = if selected { c.on_accent } else { c.muted };
    let galley =
        ui.painter()
            .layout_no_wrap(text.to_string(), theme::strong_font(12.0), text_color);
    let (rect, response) =
        ui.allocate_exact_size(Vec2::new(galley.size().x + 36.0, 26.0), Sense::click());
    let stroke = if selected {
        Stroke::NONE
    } else if response.hovered() {
        Stroke::new(1.0_f32, c.border_strong)
    } else {
        Stroke::new(1.0_f32, c.border)
    };
    ui.painter().rect(rect, Rounding::same(13.0), fill, stroke);
    crate::lucide::paint(
        ui.painter(),
        Rect::from_center_size(
            egui::pos2(rect.left() + 14.0, rect.center().y),
            Vec2::splat(13.0),
        ),
        icon,
        text_color,
    );
    ui.painter().galley(
        egui::pos2(rect.left() + 26.0, rect.center().y - galley.size().y / 2.0),
        galley,
        text_color,
    );
    response
}

pub fn chip(ui: &mut Ui, text: &str, selected: bool, c: &Colors) -> Response {
    let fill = if selected { c.accent } else { c.card };
    let text_color = if selected { c.on_accent } else { c.muted };
    let stroke = if selected {
        Stroke::NONE
    } else {
        Stroke::new(1.0_f32, c.border)
    };
    ui.add(
        egui::Button::new(
            RichText::new(text)
                .size(12.0)
                .family(theme::strong())
                .color(text_color),
        )
        .fill(fill)
        .stroke(stroke)
        .rounding(Rounding::same(99.0))
        .min_size(Vec2::new(0.0, 26.0)),
    )
}

pub fn avatar(ui: &mut Ui, initials: &str, size: f32, seed: &str, c: &Colors) -> Response {
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(size), Sense::hover());
    let fill = theme::identity_color(seed, c);
    ui.painter()
        .rect_filled(rect, Rounding::same(size * 0.3), fill);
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
        .rect_filled(rect, Rounding::same(size * 0.3), fill);
    ui.painter().rect_stroke(
        rect,
        Rounding::same(size * 0.3),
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
            .size(11.0)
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
    ui.vertical(|ui| {
        ui.label(
            RichText::new(title)
                .text_style(egui::TextStyle::Name("PageTitle".into()))
                .color(c.text),
        );
        if !subtitle.is_empty() {
            ui.label(RichText::new(subtitle).size(12.5).color(c.muted));
        }
    });
}

pub fn divider(ui: &mut Ui, c: &Colors) {
    ui.add_space(6.0);
    let width = ui.available_width();
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, 1.0), Sense::hover());
    ui.painter().hline(
        rect.x_range(),
        rect.center().y,
        Stroke::new(1.0_f32, c.border),
    );
    ui.add_space(6.0);
}

pub fn stat_card(ui: &mut Ui, c: &Colors, label_text: &str, value: &str, hint: &str) -> Response {
    Frame::none()
        .fill(c.card)
        .stroke(Stroke::new(1.0_f32, c.border))
        .rounding(Rounding::same(12.0))
        .inner_margin(Margin::same(15.0))
        .show(ui, |ui| {
            ui.set_width(ui.available_width().max(90.0));
            ui.label(
                RichText::new(label_text.to_uppercase())
                    .size(10.0)
                    .family(theme::strong())
                    .color(c.faint),
            );
            ui.add_space(2.0);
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
    ui.add_space(28.0);
    ui.vertical_centered(|ui| {
        let (rect, _) = ui.allocate_exact_size(Vec2::splat(56.0), Sense::hover());
        ui.painter()
            .circle_filled(rect.center(), 28.0, c.accent_soft);
        crate::lucide::paint(ui.painter(), rect.shrink(16.0), glyph, c.accent);
        ui.add_space(12.0);
        ui.label(
            RichText::new(title)
                .size(21.0)
                .family(theme::serif())
                .color(c.text),
        );
        ui.add_space(4.0);
        ui.label(
            RichText::new(body)
                .size(13.0)
                .color(c.muted)
                .text_style(egui::TextStyle::Body),
        );
        if let Some(action) = action {
            ui.add_space(14.0);
            clicked = primary_button(ui, action).clicked();
        }
    });
    ui.add_space(24.0);
    clicked
}

/// A full-width hoverable row with a child UI.
pub fn interactive_row<R>(
    ui: &mut Ui,
    c: &Colors,
    height: f32,
    id: impl std::hash::Hash,
    add: impl FnOnce(&mut Ui) -> R,
) -> (Response, R) {
    let width = ui.available_width();
    let (rect, response) = ui.allocate_exact_size(Vec2::new(width, height), Sense::click());
    let response = response.on_hover_cursor(egui::CursorIcon::PointingHand);
    if response.hovered() || response.has_focus() {
        ui.painter().rect_filled(
            rect,
            Rounding::same(10.0),
            if response.is_pointer_button_down_on() {
                c.accent_soft
            } else {
                c.panel_alt
            },
        );
    }
    let _ = id;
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
        let (rect, response) = ui.allocate_exact_size(Vec2::new(width * 0.58, 9.0), Sense::hover());
        ui.painter()
            .rect_filled(rect, Rounding::same(5.0), c.panel_alt);
        let fraction = if max > 0.0 {
            (value / max).clamp(0.0, 1.0)
        } else {
            0.0
        };
        let filled =
            egui::Rect::from_min_size(rect.min, Vec2::new(rect.width() * fraction, rect.height()));
        ui.painter().rect_filled(filled, Rounding::same(5.0), color);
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
            ui.add_space(4.0);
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
        .rounding(Rounding::same(5.0))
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

/// A label that wraps at the available width, without adding a frame.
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
        [width, 30.0],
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
            [86.0, 18.0],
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

/// The Lucide icon used for a life event.
pub fn event_mark(kind: kinora_core::EventKind) -> &'static str {
    crate::lucide::event_icon(kind)
}
