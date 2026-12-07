use eframe::egui::{self, Align, Layout, RichText, ScrollArea, Sense, Vec2};
use kinora_core::reports::{filename, render_html, render_markdown};
use kinora_core::ReportKind;

use crate::app::KinoraApp;
use crate::theme::{self, Colors};
use crate::widgets;

pub fn show(app: &mut KinoraApp, ui: &mut egui::Ui, c: &Colors) {
    let focus = app
        .report_focus
        .clone()
        .or_else(|| app.selected.clone())
        .or_else(|| app.home_id());
    let focus_name = focus
        .as_ref()
        .and_then(|id| app.project.person(id))
        .map(|p| p.display_name())
        .unwrap_or_else(|| "Home person".to_string());
    let markdown = render_markdown(&app.project, app.report_kind, focus.as_deref());

    ui.horizontal(|ui| {
        widgets::page_title(
            ui,
            app.t("nav.reports"),
            "Readable summaries of the tree, ready to print or archive.",
            c,
        );
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if widgets::secondary_button(ui, "Export HTML").clicked() {
                let html = render_html(&markdown, &app.project.meta.title);
                let suggested = filename(&app.project, app.report_kind, focus.as_deref())
                    .replace(".md", ".html");
                if app
                    .platform
                    .save_file("Export report as HTML", &suggested, &html)
                    .is_some()
                {
                    app.toast("HTML report exported");
                }
            }
            if widgets::secondary_button(ui, "Save Markdown").clicked() {
                let suggested = filename(&app.project, app.report_kind, focus.as_deref());
                if app
                    .platform
                    .save_file("Save report as Markdown", &suggested, &markdown)
                    .is_some()
                {
                    app.toast("Report saved");
                }
            }
            if widgets::primary_button(ui, "Copy").clicked() {
                ui.ctx().copy_text(markdown.clone());
                app.toast("Report copied to clipboard");
            }
        });
    });
    ui.add_space(10.0);

    let left_width = 280.0_f32.min(ui.available_width() * 0.32);
    ui.horizontal_top(|ui| {
        ui.allocate_ui_with_layout(
            Vec2::new(left_width, 0.0),
            Layout::top_down(Align::LEFT),
            |ui| {
                for kind in ReportKind::ALL {
                    let active = app.report_kind == kind;
                    let response = egui::Frame::none()
                        .fill(if active { c.accent_soft } else { c.card })
                        .stroke(egui::Stroke::new(
                            1.0_f32,
                            if active { c.accent } else { c.border },
                        ))
                        .rounding(egui::Rounding::same(10.0))
                        .inner_margin(egui::Margin::same(11.0))
                        .show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            ui.label(
                                RichText::new(kind.label())
                                    .size(12.5)
                                    .family(theme::strong())
                                    .color(if active { c.accent } else { c.text }),
                            );
                            ui.label(RichText::new(kind.description()).size(10.0).color(c.muted));
                        })
                        .response
                        .interact(egui::Sense::click());
                    if response.clicked() {
                        app.report_kind = kind;
                    }
                    ui.add_space(5.0);
                }
                ui.add_space(8.0);
                widgets::label(ui, "FOCUS PERSON", c);
                egui::ComboBox::from_id_salt("report-focus")
                    .selected_text(RichText::new(focus_name).size(11.0))
                    .width(left_width - 12.0)
                    .show_ui(ui, |ui| {
                        for person in app.project.people_sorted() {
                            if ui
                                .selectable_label(
                                    app.report_focus.as_deref() == Some(person.id.as_str()),
                                    person.display_name(),
                                )
                                .clicked()
                            {
                                app.report_focus = Some(person.id.clone());
                            }
                        }
                    });
            },
        );
        ui.add_space(14.0);
        ui.allocate_ui_with_layout(
            Vec2::new((ui.available_width() - 14.0).max(0.0), 0.0),
            Layout::top_down(Align::LEFT),
            |ui| {
                widgets::card(ui, c, |ui| {
                    ui.set_width(ui.available_width());
                    ScrollArea::vertical()
                        .max_height(ui.available_height().max(420.0) - 40.0)
                        .show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            for line in markdown.lines() {
                                markdown_line(ui, c, line);
                            }
                        });
                });
            },
        );
    });
}

fn markdown_line(ui: &mut egui::Ui, c: &Colors, line: &str) {
    let trimmed = line.trim_end();
    if trimmed.starts_with("### ") {
        ui.add_space(6.0);
        ui.label(
            RichText::new(trimmed.trim_start_matches("### "))
                .size(16.0)
                .family(theme::serif())
                .color(c.accent),
        );
    } else if trimmed.starts_with("## ") {
        ui.add_space(10.0);
        ui.label(
            RichText::new(trimmed.trim_start_matches("## "))
                .size(21.0)
                .family(theme::serif())
                .color(c.text),
        );
    } else if trimmed.starts_with("# ") {
        ui.label(
            RichText::new(trimmed.trim_start_matches("# "))
                .size(30.0)
                .family(theme::serif())
                .color(c.text),
        );
    } else if trimmed == "---" {
        widgets::divider(ui, c);
    } else if trimmed.starts_with("| ") {
        ui.label(
            RichText::new(trimmed.replace('|', "  ·  "))
                .size(10.5)
                .monospace()
                .color(c.muted),
        );
    } else if let Some(rest) = trimmed.strip_prefix("- ") {
        ui.horizontal_top(|ui| {
            let (dot, _) = ui.allocate_exact_size(Vec2::splat(10.0), Sense::hover());
            ui.painter().circle_filled(dot.center(), 3.0, c.accent);
            ui.label(RichText::new(rest).size(11.5).color(c.text));
        });
    } else if trimmed.starts_with('_') && trimmed.ends_with('_') && trimmed.len() > 2 {
        ui.label(
            RichText::new(trimmed.trim_matches('_'))
                .size(11.0)
                .italics()
                .color(c.muted),
        );
    } else if trimmed.is_empty() {
        ui.add_space(4.0);
    } else {
        ui.label(RichText::new(trimmed).size(12.0).color(c.text));
    }
}
