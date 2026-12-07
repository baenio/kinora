//! The start screen: a small library of family trees.

use eframe::egui::{
    self, Align, Align2, Color32, Frame, Id, Layout, Margin, Order, RichText, Rounding, Sense,
    Stroke, Vec2,
};

use crate::app::{KinoraApp, WelcomeDialog};
use crate::i18n;
use crate::theme::{self, Colors};
use crate::widgets;

pub fn show(app: &mut KinoraApp, ctx: &egui::Context, c: &Colors) {
    draw_top(app, ctx, c);
    egui::CentralPanel::default()
        .frame(Frame::none().fill(c.bg))
        .show(ctx, |ui| {
            egui::ScrollArea::vertical()
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    let max = 1080.0;
                    let side = ((ui.available_width() - max) / 2.0).max(24.0);
                    ui.add_space(34.0);
                    ui.horizontal_top(|ui| {
                        ui.add_space(side);
                        ui.allocate_ui_with_layout(
                            Vec2::new(max.min(ui.available_width() - side), 0.0),
                            Layout::top_down(Align::LEFT),
                            |ui| body(app, ui, c),
                        );
                        ui.add_space(side);
                    });
                    ui.add_space(34.0);
                });
        });
    dialogs(app, ctx, c);
}

fn draw_top(app: &mut KinoraApp, ctx: &egui::Context, c: &Colors) {
    egui::TopBottomPanel::top("welcome-top")
        .exact_height(56.0)
        .frame(
            Frame::none()
                .fill(c.panel)
                .inner_margin(Margin::symmetric(14.0, 0.0)),
        )
        .show(ctx, |ui| {
            ui.set_width(ui.max_rect().width());
            if cfg!(not(target_arch = "wasm32")) {
                let bar = ui.max_rect();
                let drag_rect = egui::Rect::from_min_max(
                    bar.min,
                    egui::pos2((bar.right() - 220.0).max(bar.left() + 160.0), bar.bottom()),
                );
                let drag = ui.interact(
                    drag_rect,
                    Id::new("welcome-titlebar-drag"),
                    Sense::click_and_drag(),
                );
                if drag.drag_started() {
                    ctx.send_viewport_cmd(egui::ViewportCommand::StartDrag);
                }
                if drag.double_clicked() {
                    let maximized = ctx.input(|i| i.viewport().maximized.unwrap_or(false));
                    ctx.send_viewport_cmd(egui::ViewportCommand::Maximized(!maximized));
                }
            }
            ui.horizontal_centered(|ui| {
                let (rect, _) = ui.allocate_exact_size(Vec2::splat(32.0), Sense::hover());
                app.brand.paint_icon(ui.painter(), rect);
                ui.add_space(4.0);
                ui.label(
                    RichText::new("Kinora")
                        .family(theme::serif())
                        .size(20.0)
                        .color(c.text),
                );
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    crate::app::window_controls(ui, ctx, c);
                    let theme_icon = if c.dark { "sun" } else { "moon" };
                    if widgets::icon_button(ui, theme_icon, "Toggle theme").clicked() {
                        app.toggle_theme();
                    }
                    ui.menu_button(RichText::new(app.lang().native_label()).size(12.5), |ui| {
                        for language in crate::i18n::Language::ALL {
                            let selected = language == app.lang();
                            let text = if selected {
                                format!("✓  {}", language.native_label())
                            } else {
                                format!("    {}", language.native_label())
                            };
                            if ui.button(text).clicked() {
                                app.set_language(language);
                                ui.close_menu();
                            }
                        }
                    })
                    .response
                    .on_hover_text(i18n::tr(app.lang(), "welcome.language"));
                });
            });
        });
}

fn body(app: &mut KinoraApp, ui: &mut egui::Ui, c: &Colors) {
    let entries = app.library.entries.clone();
    let people_word = app.t("welcome.people");

    ui.label(
        RichText::new(app.t("welcome.title"))
            .text_style(egui::TextStyle::Name("Display".into()))
            .color(c.text),
    );
    ui.add_space(4.0);
    ui.label(
        RichText::new(app.t("welcome.subtitle"))
            .size(13.0)
            .color(c.muted),
    );
    ui.add_space(20.0);

    if entries.is_empty() {
        let width = ui.available_width().min(660.0);
        ui.horizontal(|ui| {
            ui.add_space((ui.available_width() - width) / 2.0);
            ui.allocate_ui_with_layout(
                Vec2::new(width, 0.0),
                Layout::top_down(Align::LEFT),
                |ui| empty_state(app, ui, c),
            );
        });
        return;
    }

    let right_width = 300.0;
    let gap = 22.0;
    let left_width = (ui.available_width() - right_width - gap).max(340.0);
    ui.horizontal_top(|ui| {
        ui.allocate_ui_with_layout(
            Vec2::new(left_width, 0.0),
            Layout::top_down(Align::LEFT),
            |ui| {
                for entry in &entries {
                    project_card(app, ui, c, entry, people_word);
                    ui.add_space(10.0);
                }
            },
        );
        ui.add_space(gap);
        ui.allocate_ui_with_layout(
            Vec2::new(right_width.max(0.0), 0.0),
            Layout::top_down(Align::LEFT),
            |ui| actions(app, ui, c),
        );
    });
}

fn empty_state(app: &mut KinoraApp, ui: &mut egui::Ui, c: &Colors) {
    Frame::none()
        .fill(c.card)
        .stroke(Stroke::new(1.0_f32, c.border))
        .rounding(Rounding::same(18.0))
        .inner_margin(Margin::same(36.0))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.vertical_centered(|ui| {
                let (rect, _) = ui.allocate_exact_size(Vec2::splat(76.0), Sense::hover());
                app.brand.paint_icon(ui.painter(), rect);
                ui.add_space(14.0);
                ui.label(
                    RichText::new(app.t("welcome.empty_title"))
                        .text_style(egui::TextStyle::Name("Section".into()))
                        .color(c.text),
                );
                ui.add_space(6.0);
                ui.allocate_ui_with_layout(
                    Vec2::new(500.0, 0.0),
                    Layout::top_down(Align::Center),
                    |ui| {
                        ui.label(
                            RichText::new(app.t("welcome.empty_body"))
                                .size(12.5)
                                .color(c.muted),
                        );
                    },
                );
                ui.add_space(18.0);
                ui.horizontal(|ui| {
                    let row = 356.0;
                    ui.add_space((ui.available_width() - row).max(0.0) / 2.0);
                    if widgets::primary_button_icon(ui, "plus", app.t("welcome.new")).clicked() {
                        app.welcome_dialog = Some(WelcomeDialog::NewTree {
                            title: String::new(),
                            sample: false,
                        });
                    }
                    if widgets::secondary_button(ui, app.t("welcome.new_sample")).clicked() {
                        app.welcome_dialog = Some(WelcomeDialog::NewTree {
                            title: String::new(),
                            sample: true,
                        });
                    }
                });
                ui.add_space(10.0);
                ui.horizontal(|ui| {
                    let row = 220.0;
                    ui.add_space((ui.available_width() - row).max(0.0) / 2.0);
                    if widgets::ghost_button(ui, app.t("welcome.import")).clicked() {
                        app.open_dialog();
                    }
                    if widgets::ghost_button(ui, app.t("welcome.open_file")).clicked() {
                        app.open_dialog();
                    }
                });
            });
        });
}

fn project_card(
    app: &mut KinoraApp,
    ui: &mut egui::Ui,
    c: &Colors,
    entry: &crate::library::ProjectEntry,
    people_word: &str,
) {
    let mut open = false;
    let mut rename = false;
    let mut delete = false;
    let card = Frame::none()
        .fill(c.card)
        .stroke(Stroke::new(1.0_f32, c.border))
        .rounding(Rounding::same(14.0))
        .inner_margin(Margin::symmetric(16.0, 12.0))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                let (rect, _) = ui.allocate_exact_size(Vec2::splat(44.0), Sense::hover());
                ui.painter()
                    .rect_filled(rect, Rounding::same(11.0), c.accent_soft);
                crate::lucide::paint(ui.painter(), rect.shrink(11.0), "trees", c.accent);

                ui.add_space(8.0);
                let buttons = 178.0;
                let text_width = (ui.available_width() - buttons).max(140.0);
                ui.allocate_ui_with_layout(
                    Vec2::new(text_width, 0.0),
                    Layout::top_down(Align::LEFT),
                    |ui| {
                        ui.add(
                            egui::Label::new(
                                RichText::new(&entry.title)
                                    .size(14.5)
                                    .family(theme::strong())
                                    .color(c.text),
                            )
                            .truncate(),
                        );
                        ui.label(
                            RichText::new(format!(
                                "{} {people_word}  ·  {} {}",
                                entry.people,
                                app.t("welcome.updated"),
                                short_date(&entry.updated)
                            ))
                            .size(10.5)
                            .color(c.faint),
                        );
                    },
                );
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if widgets::primary_button(ui, app.t("welcome.open")).clicked() {
                        open = true;
                    }
                    if widgets::icon_button(ui, "trash-2", app.t("welcome.delete")).clicked() {
                        delete = true;
                    }
                    if widgets::icon_button(ui, "pencil", app.t("welcome.rename")).clicked() {
                        rename = true;
                    }
                });
            });
        })
        .response;
    // Keep the text area clickable, but leave the action buttons free.
    let hit = egui::Rect::from_min_max(
        card.rect.min,
        egui::pos2(
            (card.rect.right() - 190.0).max(card.rect.left() + 120.0),
            card.rect.bottom(),
        ),
    );
    let response = ui.interact(hit, Id::new(("library", &entry.id)), Sense::click());
    if response.clicked() {
        open = true;
    }
    if open {
        app.open_library_project(&entry.id);
    } else if rename {
        app.welcome_dialog = Some(WelcomeDialog::Rename {
            id: entry.id.clone(),
            title: entry.title.clone(),
        });
    } else if delete {
        app.welcome_dialog = Some(WelcomeDialog::Delete {
            id: entry.id.clone(),
        });
    }
}

fn actions(app: &mut KinoraApp, ui: &mut egui::Ui, c: &Colors) {
    Frame::none()
        .fill(c.panel_alt)
        .stroke(Stroke::new(1.0_f32, c.border))
        .rounding(Rounding::same(14.0))
        .inner_margin(Margin::same(18.0))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(
                RichText::new(app.t("welcome.new"))
                    .size(13.0)
                    .family(theme::strong())
                    .color(c.text),
            );
            ui.add_space(10.0);
            if widgets::primary_button_icon(ui, "plus", app.t("welcome.new")).clicked() {
                app.welcome_dialog = Some(WelcomeDialog::NewTree {
                    title: String::new(),
                    sample: false,
                });
            }
            ui.add_space(6.0);
            if widgets::secondary_button_icon(ui, "sparkles", app.t("welcome.new_sample")).clicked()
            {
                app.welcome_dialog = Some(WelcomeDialog::NewTree {
                    title: String::new(),
                    sample: true,
                });
            }
            ui.add_space(10.0);
            widgets::divider(ui, c);
            ui.add_space(10.0);
            if widgets::secondary_button_icon(ui, "upload", app.t("welcome.import")).clicked() {
                app.open_dialog();
            }
            ui.add_space(6.0);
            if widgets::secondary_button_icon(ui, "folder-open", app.t("welcome.open_file"))
                .clicked()
            {
                app.open_dialog();
            }
            ui.add_space(14.0);
            ui.label(
                RichText::new(app.t("welcome.recent_hint"))
                    .size(10.5)
                    .color(c.muted),
            );
        });
}

enum DialogResult {
    None,
    Close,
    Create(String, bool),
    Rename(String, String),
    Delete(String),
}

fn dialogs(app: &mut KinoraApp, ctx: &egui::Context, c: &Colors) {
    if app.welcome_dialog.is_none() {
        return;
    }
    let lang = app.lang();
    let tr = |key: &str| i18n::tr(lang, key);
    let screen = ctx.screen_rect();
    let mut backdrop = false;
    egui::Area::new(Id::new("welcome-backdrop"))
        .fixed_pos(screen.min)
        .order(Order::Middle)
        .show(ctx, |ui| {
            ui.allocate_space(screen.size());
            backdrop = ui
                .interact(screen, Id::new("welcome-backdrop-hit"), Sense::click())
                .clicked();
            ui.painter()
                .rect_filled(screen, Rounding::same(0.0), Color32::from_black_alpha(110));
        });

    let mut result = DialogResult::None;
    match app.welcome_dialog.as_mut() {
        Some(WelcomeDialog::NewTree { title, sample }) => {
            window(ctx, c, tr("welcome.new"), |ui| {
                ui.label(RichText::new(tr("welcome.name")).size(11.0).color(c.muted));
                let edit = ui.add(
                    egui::TextEdit::singleline(title)
                        .hint_text("Lindqvist family")
                        .desired_width(f32::INFINITY),
                );
                edit.request_focus();
                ui.add_space(8.0);
                ui.checkbox(sample, tr("welcome.new_sample"));
                ui.add_space(14.0);
                ui.horizontal(|ui| {
                    if widgets::secondary_button(ui, tr("welcome.cancel")).clicked() {
                        result = DialogResult::Close;
                    }
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if widgets::primary_button(ui, tr("welcome.create")).clicked() {
                            result = DialogResult::Create(title.clone(), *sample);
                        }
                    });
                });
                if ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                    result = DialogResult::Create(title.clone(), *sample);
                }
            });
        }
        Some(WelcomeDialog::Rename { id, title }) => {
            let id = id.clone();
            window(ctx, c, tr("welcome.rename"), |ui| {
                let edit = ui.add(
                    egui::TextEdit::singleline(title)
                        .hint_text("Lindqvist family")
                        .desired_width(f32::INFINITY),
                );
                edit.request_focus();
                ui.add_space(14.0);
                ui.horizontal(|ui| {
                    if widgets::secondary_button(ui, tr("welcome.cancel")).clicked() {
                        result = DialogResult::Close;
                    }
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if widgets::primary_button(ui, tr("welcome.rename")).clicked() {
                            result = DialogResult::Rename(id.clone(), title.clone());
                        }
                    });
                });
                if ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                    result = DialogResult::Rename(id.clone(), title.clone());
                }
            });
        }
        Some(WelcomeDialog::Delete { id }) => {
            let id = id.clone();
            window(ctx, c, tr("welcome.delete_title"), |ui| {
                ui.label(
                    RichText::new(tr("welcome.delete_body"))
                        .size(12.0)
                        .color(c.muted),
                );
                ui.add_space(16.0);
                ui.horizontal(|ui| {
                    if widgets::secondary_button(ui, tr("welcome.cancel")).clicked() {
                        result = DialogResult::Close;
                    }
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if widgets::danger_button(ui, tr("welcome.delete"), c).clicked() {
                            result = DialogResult::Delete(id.clone());
                        }
                    });
                });
            });
        }
        None => {}
    }

    if backdrop || matches!(result, DialogResult::Close) {
        app.welcome_dialog = None;
    } else {
        match result {
            DialogResult::Create(title, sample) => {
                if title.trim().is_empty() {
                    app.toast(tr("welcome.name"));
                } else {
                    app.create_library_project(&title, sample);
                }
            }
            DialogResult::Rename(id, title) => app.rename_library_project(&id, &title),
            DialogResult::Delete(id) => app.delete_library_project(&id),
            DialogResult::None | DialogResult::Close => {}
        }
    }
}

fn window(ctx: &egui::Context, c: &Colors, title: &str, add: impl FnOnce(&mut egui::Ui)) {
    egui::Window::new(title)
        .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
        .collapsible(false)
        .resizable(false)
        .title_bar(false)
        .frame(
            Frame::none()
                .fill(c.panel)
                .stroke(Stroke::new(1.0_f32, c.border_strong))
                .rounding(Rounding::same(14.0))
                .inner_margin(Margin::same(20.0)),
        )
        .show(ctx, |ui| {
            ui.set_width(360.0);
            ui.label(
                RichText::new(title)
                    .text_style(egui::TextStyle::Name("Section".into()))
                    .color(c.text),
            );
            ui.add_space(12.0);
            add(ui);
        });
}

fn short_date(value: &str) -> String {
    let date = value.split('T').next().unwrap_or(value);
    date.to_string()
}
