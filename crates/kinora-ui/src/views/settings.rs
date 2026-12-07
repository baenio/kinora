use eframe::egui::{self, Align, Layout, Response, RichText, Sense, Stroke, Vec2};
use kinora_core::{Density, Palette, ThemeMode};

use crate::app::KinoraApp;
use crate::i18n::Language;
use crate::theme::{self, Colors};
use crate::widgets;

pub fn show(app: &mut KinoraApp, ui: &mut egui::Ui, c: &Colors) {
    ui.horizontal(|ui| {
        widgets::page_title(
            ui,
            app.t("nav.settings"),
            "Appearance, project details and the local file behind it all.",
            c,
        );
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if widgets::ghost_button(ui, "Keyboard shortcuts").clicked() {
                app.modal = Some(crate::forms::Modal::Shortcuts);
            }
        });
    });
    ui.add_space(10.0);

    egui::ScrollArea::vertical()
        .auto_shrink([false, false])
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            let mut changed = false;

            widgets::card(ui, c, |ui| {
                ui.set_width(ui.available_width());
                ui.label(
                    RichText::new(app.t("settings.appearance"))
                        .text_style(egui::TextStyle::Name("Section".into()))
                        .color(c.text),
                );
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    ui.add_sized([120.0, 20.0], egui::Label::new(RichText::new(app.t("settings.theme")).size(12.0)));
                    for mode in ThemeMode::ALL {
                        if widgets::chip(
                            ui,
                            mode.label(),
                            app.project.settings.theme == mode,
                            c,
                        )
                        .clicked()
                        {
                            app.project.settings.theme = mode;
                            changed = true;
                        }
                    }
                });
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    ui.add_sized([120.0, 20.0], egui::Label::new(RichText::new(app.t("settings.palette")).size(12.0)));
                    for palette in Palette::ALL {
                        let selected = app.project.settings.palette == palette;
                        let (rect, response) =
                            ui.allocate_exact_size(Vec2::splat(26.0), Sense::click());
                        let preview_settings = kinora_core::ProjectSettings {
                            palette,
                            ..app.project.settings.clone()
                        };
                        let preview = theme::colors(
                            &preview_settings,
                            theme::EffectiveTheme::Light,
                        );
                        ui.painter()
                            .circle_filled(rect.center(), 11.0, preview.accent);
                        if selected {
                            ui.painter()
                                .circle_stroke(rect.center(), 13.5, Stroke::new(2.0_f32, c.text));
                        }
                        if response.clicked() {
                            app.project.settings.palette = palette;
                            changed = true;
                        }
                        response.on_hover_text(palette.label());
                    }
                });
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    ui.add_sized([120.0, 20.0], egui::Label::new(RichText::new(app.t("settings.density")).size(12.0)));
                    egui::ComboBox::from_id_salt("density")
                        .selected_text(app.project.settings.density.label())
                        .width(150.0)
                        .show_ui(ui, |ui| {
                            for density in Density::ALL {
                                if ui
                                    .selectable_value(
                                        &mut app.project.settings.density,
                                        density,
                                        density.label(),
                                    )
                                    .clicked()
                                {
                                    changed = true;
                                }
                            }
                        });
                });
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    ui.add_sized([120.0, 20.0], egui::Label::new(RichText::new(app.t("settings.text_size")).size(12.0)));
                    let response = ui.add(
                        egui::Slider::new(&mut app.project.settings.font_scale, 0.9..=1.2)
                            .step_by(0.05)
                            .show_value(true),
                    );
                    if response.changed() {
                        changed = true;
                    }
                });
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    ui.add_sized(
                        [120.0, 20.0],
                        egui::Label::new(
                            RichText::new(app.t("settings.language")).size(12.0),
                        ),
                    );
                    for language in Language::ALL {
                        if widgets::chip(
                            ui,
                            language.native_label(),
                            app.lang() == language,
                            c,
                        )
                        .clicked()
                        {
                            app.set_language(language);
                        }
                    }
                });
                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    ui.add_sized([120.0, 20.0], egui::Label::new(RichText::new(app.t("settings.charts")).size(12.0)));
                    let response = ui.add(
                        egui::Slider::new(&mut app.project.settings.chart_depth, 2..=6)
                            .text("generations"),
                    );
                    if response.changed() {
                        changed = true;
                    }
                });
                ui.add_space(4.0);
                if ui
                    .checkbox(
                        &mut app.project.settings.show_birth_years,
                        RichText::new("Show birth years in chart labels").size(12.0),
                    )
                    .changed()
                {
                    changed = true;
                }
                if ui
                    .checkbox(
                        &mut app.project.settings.privacy_mode,
                        RichText::new("Privacy mode (soften living people in reports)").size(12.0),
                    )
                    .changed()
                {
                    changed = true;
                }
            });
            ui.add_space(12.0);

            widgets::card(ui, c, |ui| {
                ui.set_width(ui.available_width());
                ui.label(
                    RichText::new(app.t("settings.project"))
                        .text_style(egui::TextStyle::Name("Section".into()))
                        .color(c.text),
                );
                ui.add_space(6.0);
                let mut title = app.project.meta.title.clone();
                let r = text_field(ui, c, "Title", &mut title, false);
                if r.gained_focus() {
                    app.history.checkpoint(&app.project);
                }
                if r.changed() {
                    app.project.meta.title = title;
                    changed = true;
                }
                let mut subtitle = app.project.meta.subtitle.clone();
                let r = text_field(ui, c, "Subtitle", &mut subtitle, false);
                if r.gained_focus() {
                    app.history.checkpoint(&app.project);
                }
                if r.changed() {
                    app.project.meta.subtitle = subtitle;
                    changed = true;
                }
                let mut author = app.project.meta.author.clone();
                let r = text_field(ui, c, "Author", &mut author, false);
                if r.gained_focus() {
                    app.history.checkpoint(&app.project);
                }
                if r.changed() {
                    app.project.meta.author = author;
                    changed = true;
                }
                let r = text_field(ui, c, "Description", &mut app.project.meta.description, true);
                if r.gained_focus() {
                    app.history.checkpoint(&app.project);
                }
                if r.changed() {
                    changed = true;
                }
                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    ui.label(RichText::new("Format").size(11.0).color(c.faint));
                    ui.label(
                        RichText::new(&app.project.format)
                            .size(11.0)
                            .family(theme::strong())
                            .color(c.text),
                    );
                    ui.label(RichText::new("·").color(c.faint));
                    ui.label(
                        RichText::new(format!("{} people", app.project.people.len()))
                            .size(11.0)
                            .color(c.muted),
                    );
                });
            });
            ui.add_space(12.0);

            widgets::card(ui, c, |ui| {
                ui.set_width(ui.available_width());
                ui.label(
                    RichText::new("Your file")
                        .text_style(egui::TextStyle::Name("Section".into()))
                        .color(c.text),
                );
                ui.label(
                    RichText::new(
                        "Kinora reads and writes a single portable JSON document. No account, no server, no sync.",
                    )
                    .size(11.5)
                    .color(c.muted),
                );
                ui.add_space(6.0);
                widgets::kv_row(
                    ui,
                    c,
                    "Location",
                    &app.path.clone().unwrap_or_else(|| {
                        "Not saved yet — autosaved in the app data folder".to_string()
                    }),
                );
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    if widgets::primary_button(ui, "Save").clicked() {
                        app.save_project(false);
                    }
                    if widgets::secondary_button(ui, "Save as…").clicked() {
                        app.save_project(true);
                    }
                    if widgets::secondary_button(ui, "Open…").clicked() {
                        app.open_dialog();
                    }
                    if widgets::secondary_button(ui, "Import GEDCOM").clicked() {
                        app.open_dialog();
                    }
                });
                ui.horizontal(|ui| {
                    if widgets::secondary_button(ui, "Export GEDCOM").clicked() {
                        app.modal = Some(crate::forms::Modal::ExportGedcom(
                            crate::forms::ExportGedcomForm::default(),
                        ));
                    }
                    if widgets::secondary_button(ui, "Export JSON").clicked() {
                        app.export_json();
                    }
                });
            });
            ui.add_space(12.0);

            widgets::card(ui, c, |ui| {
                ui.set_width(ui.available_width());
                ui.label(
                    RichText::new("About Kinora")
                        .text_style(egui::TextStyle::Name("Section".into()))
                        .color(c.text),
                );
                ui.label(
                    RichText::new(format!(
                        "Version {} · MIT OR Apache-2.0 · open source",
                        kinora_core::VERSION
                    ))
                    .size(11.5)
                    .color(c.muted),
                );
                ui.add_space(4.0);
                ui.label(
                    RichText::new(
                        "Built with Rust, egui and WebAssembly. Desktop builds for macOS, Windows and Linux share the same interface as the browser app.",
                    )
                    .size(10.5)
                    .color(c.faint),
                );
            });

            if changed {
                app.dirty = true;
            }
            ui.add_space(20.0);
        });
}

fn text_field(
    ui: &mut egui::Ui,
    c: &Colors,
    label: &str,
    value: &mut String,
    multiline: bool,
) -> Response {
    ui.horizontal_top(|ui| {
        ui.add_sized(
            [110.0, 22.0],
            egui::Label::new(RichText::new(label).size(11.5).color(c.faint)),
        );
        if multiline {
            ui.add(
                egui::TextEdit::multiline(value)
                    .desired_rows(3)
                    .desired_width(ui.available_width()),
            )
        } else {
            ui.add(egui::TextEdit::singleline(value).desired_width(ui.available_width()))
        }
    })
    .inner
}
