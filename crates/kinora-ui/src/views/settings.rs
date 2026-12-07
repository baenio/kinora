//! Settings, grouped so each choice has room to breathe.

use eframe::egui::{self, Align, Layout, RichText, Sense, Stroke, Vec2};
use kinora_core::{AutosaveMode, CornerStyle, Density, Palette, ThemeMode};

use crate::app::KinoraApp;
use crate::i18n::Language;
use crate::theme::{self, Colors, DISPLAY_FONTS, UI_FONTS};
use crate::widgets;

pub fn show(app: &mut KinoraApp, ui: &mut egui::Ui, c: &Colors) {
    ui.horizontal(|ui| {
        widgets::page_title(
            ui,
            app.t("nav.settings"),
            "Choose how Kinora looks, feels and saves your work.",
            c,
        );
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if widgets::ghost_button(ui, "Keyboard shortcuts").clicked() {
                app.modal = Some(crate::forms::Modal::Shortcuts);
            }
        });
    });
    ui.add_space(theme::GAP_LG);

    egui::ScrollArea::vertical()
        .auto_shrink([false, false])
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            let mut changed = false;

            section(app, ui, c, "settings.appearance", |app, ui| {
                row(ui, c, app.t("settings.theme"), |ui| {
                    for mode in ThemeMode::ALL {
                        if widgets::chip(ui, mode.label(), app.project.settings.theme == mode, c)
                            .clicked()
                        {
                            app.project.settings.theme = mode;
                            changed = true;
                        }
                    }
                });

                row(ui, c, app.t("settings.palette"), |ui| {
                    for palette in Palette::ALL {
                        let selected = app.project.settings.palette == palette;
                        let preview_settings = kinora_core::ProjectSettings {
                            palette,
                            accent: None,
                            ..app.project.settings.clone()
                        };
                        let preview =
                            theme::colors(&preview_settings, theme::EffectiveTheme::Light);
                        let (rect, response) =
                            ui.allocate_exact_size(Vec2::splat(28.0), Sense::click());
                        let hover = theme::anim(ui.ctx(), response.id, response.hovered());
                        ui.painter()
                            .circle_filled(rect.center(), 11.0 + hover, preview.accent);
                        if selected {
                            ui.painter().circle_stroke(
                                rect.center(),
                                14.0,
                                Stroke::new(2.0_f32, c.text),
                            );
                        }
                        if response.clicked() {
                            app.project.settings.palette = palette;
                            app.project.settings.accent = None;
                            changed = true;
                        }
                        response.on_hover_text(palette.label());
                    }
                });

                row(ui, c, app.t("settings.accent"), |ui| {
                    let mut color = c.accent;
                    if ui.color_edit_button_srgba(&mut color).changed() {
                        app.project.settings.accent = Some(theme::color_to_hex(color));
                        changed = true;
                    }
                    if widgets::ghost_button(ui, app.t("settings.reset")).clicked() {
                        app.project.settings.accent = None;
                        changed = true;
                    }
                });

                row(ui, c, app.t("settings.corners"), |ui| {
                    for corners in CornerStyle::ALL {
                        if widgets::chip(
                            ui,
                            corners.label(),
                            app.project.settings.corners == corners,
                            c,
                        )
                        .clicked()
                        {
                            app.project.settings.corners = corners;
                            changed = true;
                        }
                    }
                });

                row(ui, c, app.t("settings.density"), |ui| {
                    for density in Density::ALL {
                        if widgets::chip(
                            ui,
                            density.label(),
                            app.project.settings.density == density,
                            c,
                        )
                        .clicked()
                        {
                            app.project.settings.density = density;
                            changed = true;
                        }
                    }
                });
            });

            section(app, ui, c, "settings.type", |app, ui| {
                row(ui, c, app.t("settings.ui_font"), |ui| {
                    let selected = theme::ui_font_label(&app.project.settings.ui_font);
                    egui::ComboBox::from_id_salt("ui-font")
                        .selected_text(selected)
                        .width(200.0)
                        .show_ui(ui, |ui| {
                            for font in UI_FONTS {
                                if ui
                                    .selectable_value(
                                        &mut app.project.settings.ui_font,
                                        font.key.to_string(),
                                        font.label,
                                    )
                                    .clicked()
                                {
                                    changed = true;
                                }
                            }
                        });
                });

                row(ui, c, app.t("settings.display_font"), |ui| {
                    let selected = theme::display_font_label(&app.project.settings.display_font);
                    egui::ComboBox::from_id_salt("display-font")
                        .selected_text(selected)
                        .width(200.0)
                        .show_ui(ui, |ui| {
                            for font in DISPLAY_FONTS {
                                if ui
                                    .selectable_value(
                                        &mut app.project.settings.display_font,
                                        font.key.to_string(),
                                        font.label,
                                    )
                                    .clicked()
                                {
                                    changed = true;
                                }
                            }
                        });
                });

                row(ui, c, app.t("settings.text_size"), |ui| {
                    if ui
                        .add(
                            egui::Slider::new(&mut app.project.settings.font_scale, 0.85..=1.3)
                                .step_by(0.05)
                                .show_value(true),
                        )
                        .changed()
                    {
                        changed = true;
                    }
                });

                row(ui, c, app.t("settings.charts"), |ui| {
                    if ui
                        .add(
                            egui::Slider::new(&mut app.project.settings.chart_depth, 2..=6)
                                .suffix(" gen"),
                        )
                        .changed()
                    {
                        changed = true;
                    }
                });

                row(ui, c, app.t("settings.birth_years"), |ui| {
                    if widgets::toggle(ui, &mut app.project.settings.show_birth_years, c).clicked()
                    {
                        changed = true;
                    }
                });
            });

            section(app, ui, c, "settings.window", |app, ui| {
                row(ui, c, app.t("settings.sidebar"), |ui| {
                    if widgets::toggle(ui, &mut app.project.settings.sidebar_open, c).clicked() {
                        changed = true;
                    }
                });
                row(ui, c, app.t("settings.inspector"), |ui| {
                    if widgets::toggle(ui, &mut app.project.settings.inspector_open, c).clicked() {
                        app.inspector_open = app.project.settings.inspector_open;
                        changed = true;
                    }
                });
                if cfg!(not(target_arch = "wasm32")) {
                    row(ui, c, app.t("settings.controls_left"), |ui| {
                        if widgets::toggle(ui, &mut app.project.settings.window_controls_left, c)
                            .clicked()
                        {
                            changed = true;
                        }
                    });
                }
            });

            section(app, ui, c, "settings.motion", |app, ui| {
                row(ui, c, app.t("settings.animations"), |ui| {
                    if widgets::toggle(ui, &mut app.project.settings.animations, c).clicked() {
                        changed = true;
                    }
                });
                row(ui, c, app.t("settings.speed"), |ui| {
                    ui.add_enabled(
                        app.project.settings.animations,
                        egui::Slider::new(&mut app.project.settings.animation_speed, 0.6..=1.6)
                            .step_by(0.05),
                    );
                });
            });

            section(app, ui, c, "settings.saving", |app, ui| {
                row(ui, c, app.t("settings.autosave"), |ui| {
                    for mode in AutosaveMode::ALL {
                        if widgets::chip(ui, mode.label(), app.project.settings.autosave == mode, c)
                            .clicked()
                        {
                            app.project.settings.autosave = mode;
                            changed = true;
                        }
                    }
                });
                if app.project.settings.autosave == AutosaveMode::Interval {
                    row(ui, c, app.t("settings.interval"), |ui| {
                        if ui
                            .add(
                                egui::Slider::new(
                                    &mut app.project.settings.autosave_seconds,
                                    3..=120,
                                )
                                .suffix(" s"),
                            )
                            .changed()
                        {
                            changed = true;
                        }
                    });
                }
                ui.label(
                    RichText::new(app.t("settings.autosave_note"))
                        .size(11.0)
                        .color(c.faint),
                );
            });

            section(app, ui, c, "settings.privacy", |app, ui| {
                row(ui, c, "Living people", |ui| {
                    if widgets::toggle(ui, &mut app.project.settings.privacy_mode, c).clicked() {
                        changed = true;
                    }
                });
                ui.label(
                    RichText::new(app.t("settings.privacy_note"))
                        .size(11.0)
                        .color(c.faint),
                );
            });

            section(app, ui, c, "settings.language", |app, ui| {
                row(ui, c, app.t("settings.language"), |ui| {
                    for language in Language::ALL {
                        if widgets::chip(ui, language.native_label(), app.lang() == language, c)
                            .clicked()
                        {
                            app.set_language(language);
                        }
                    }
                });
            });

            section(app, ui, c, "settings.project_details", |app, ui| {
                project_field(ui, c, "Title", &mut app.project.meta.title, false);
                project_field(ui, c, "Subtitle", &mut app.project.meta.subtitle, false);
                project_field(ui, c, "Author", &mut app.project.meta.author, false);
                project_field(
                    ui,
                    c,
                    "Description",
                    &mut app.project.meta.description,
                    true,
                );
                ui.add_space(theme::GAP_XS);
                ui.label(
                    RichText::new(format!(
                        "Format {} · {} people · {} sources",
                        kinora_core::FORMAT,
                        app.project.people.len(),
                        app.project.sources.len()
                    ))
                    .size(11.0)
                    .color(c.faint),
                );
            });

            section(app, ui, c, "settings.about", |_app, ui| {
                ui.label(
                    RichText::new(format!(
                        "Kinora {} · MIT OR Apache-2.0 · open source",
                        kinora_core::VERSION
                    ))
                    .size(12.0)
                    .color(c.text),
                );
                ui.add_space(theme::GAP_XS);
                ui.label(
                    RichText::new(
                        "A local-first family tree workbench. Your files stay on this device.",
                    )
                    .size(11.0)
                    .color(c.muted),
                );
            });

            if changed {
                app.dirty = true;
            }
            ui.add_space(theme::GAP_XL);
        });
}

fn section(
    app: &mut KinoraApp,
    ui: &mut egui::Ui,
    c: &Colors,
    title_key: &str,
    add: impl FnOnce(&mut KinoraApp, &mut egui::Ui),
) {
    let title = app.t(title_key);
    ui.label(
        RichText::new(title)
            .text_style(egui::TextStyle::Name("Section".into()))
            .color(c.text),
    );
    ui.add_space(theme::GAP_SM);
    widgets::card(ui, c, |ui| {
        ui.set_width(ui.available_width());
        add(app, ui);
    });
    ui.add_space(theme::GAP_XL);
}

fn row(ui: &mut egui::Ui, c: &Colors, label: &str, add: impl FnOnce(&mut egui::Ui)) {
    ui.horizontal(|ui| {
        ui.add_sized(
            [150.0, theme::CONTROL_H],
            egui::Label::new(RichText::new(label).size(12.0).color(c.muted)),
        );
        ui.allocate_ui_with_layout(
            Vec2::new(ui.available_width(), theme::CONTROL_H),
            Layout::left_to_right(Align::Center),
            |ui| add(ui),
        );
    });
    ui.add_space(theme::GAP_SM);
}

fn project_field(ui: &mut egui::Ui, c: &Colors, label: &str, value: &mut String, multiline: bool) {
    ui.horizontal_top(|ui| {
        ui.add_sized(
            [150.0, 22.0],
            egui::Label::new(RichText::new(label).size(12.0).color(c.muted)),
        );
        if multiline {
            ui.add(
                egui::TextEdit::multiline(value)
                    .desired_rows(3)
                    .desired_width(ui.available_width()),
            );
        } else {
            ui.add(egui::TextEdit::singleline(value).desired_width(ui.available_width()));
        }
    });
    ui.add_space(theme::GAP_SM);
}
