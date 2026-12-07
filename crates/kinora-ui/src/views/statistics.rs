use eframe::egui::{self, Align, Layout, RichText, Sense, Vec2};
use kinora_core::{Severity, Sex};

use crate::app::KinoraApp;
use crate::theme::{self, Colors};
use crate::widgets;

pub fn show(app: &mut KinoraApp, ui: &mut egui::Ui, c: &Colors) {
    let stats = app.project.stats();
    let issues = app.project.validate();
    ui.horizontal(|ui| {
        widgets::page_title(
            ui,
            app.t("nav.statistics"),
            "A quiet, honest look at the shape of the evidence.",
            c,
        );
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            widgets::pill(
                ui,
                &format!("{} findings", issues.len()),
                if issues.iter().any(|i| i.severity == Severity::Error) {
                    egui::Color32::from_rgba_unmultiplied(
                        c.danger.r(),
                        c.danger.g(),
                        c.danger.b(),
                        32,
                    )
                } else {
                    c.panel_alt
                },
                c.text,
            );
        });
    });
    ui.add_space(10.0);

    egui::ScrollArea::vertical()
        .auto_shrink([false, false])
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                let width = (ui.available_width() - 4.0 * 8.0) / 5.0;
                for (label, value, hint) in [
                    (
                        "People",
                        stats.people.to_string(),
                        format!("{} living", stats.living),
                    ),
                    (
                        "Families",
                        stats.families.to_string(),
                        format!("{} generations", stats.generations),
                    ),
                    (
                        "Birth span",
                        match (stats.earliest_birth, stats.latest_birth) {
                            (Some(a), Some(b)) => format!("{a}–{b}"),
                            _ => "—".to_string(),
                        },
                        "recorded dates".to_string(),
                    ),
                    (
                        "Avg. lifespan",
                        stats
                            .average_lifespan
                            .map(|v| format!("{v:.1}"))
                            .unwrap_or_else(|| "—".to_string()),
                        "years".to_string(),
                    ),
                    (
                        "Sources",
                        stats.sources.to_string(),
                        format!("{} people cited", stats.sourced_people),
                    ),
                ] {
                    ui.allocate_ui_with_layout(
                        Vec2::new(width, 84.0),
                        Layout::top_down(Align::LEFT),
                        |ui| {
                            widgets::stat_card(ui, c, label, &value, &hint);
                        },
                    );
                }
            });
            ui.add_space(14.0);

            ui.horizontal_top(|ui| {
                let left = (ui.available_width() * 0.32).max(240.0);
                ui.allocate_ui_with_layout(
                    Vec2::new(left, 0.0),
                    Layout::top_down(Align::LEFT),
                    |ui| {
                        widgets::card(ui, c, |ui| {
                            ui.set_width(ui.available_width());
                            ui.label(
                                RichText::new("Record completeness")
                                    .text_style(egui::TextStyle::Name("Section".into()))
                                    .color(c.text),
                            );
                            ui.add_space(4.0);
                            ui.vertical_centered(|ui| {
                                widgets::progress_ring(
                                    ui,
                                    c,
                                    stats.completeness as f32 / 100.0,
                                    140.0,
                                    &format!("{}%", stats.completeness),
                                );
                            });
                            ui.add_space(4.0);
                            for (label, count) in [
                                ("Birth dates", stats.birth_records),
                                ("Death dates", stats.death_records),
                                ("Places", stats.place_records),
                                ("With sources", stats.sourced_people),
                            ] {
                                let pct = count
                                    .saturating_mul(100)
                                    .checked_div(stats.people)
                                    .unwrap_or(0);
                                ui.horizontal(|ui| {
                                    ui.label(RichText::new(label).size(10.5).color(c.muted));
                                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                        ui.label(
                                            RichText::new(format!("{count} · {pct}%"))
                                                .size(10.5)
                                                .family(theme::strong())
                                                .color(c.text),
                                        );
                                    });
                                });
                            }
                        });
                        ui.add_space(12.0);
                        widgets::card(ui, c, |ui| {
                            ui.set_width(ui.available_width());
                            ui.label(
                                RichText::new("Sex recorded")
                                    .text_style(egui::TextStyle::Name("Section".into()))
                                    .color(c.text),
                            );
                            let total = stats.people.max(1) as f32;
                            for (label, value, sex) in [
                                ("Male", stats.males, Sex::Male),
                                ("Female", stats.females, Sex::Female),
                                ("Unknown", stats.unknown_sex, Sex::Unknown),
                            ] {
                                let color = match sex {
                                    Sex::Male => c.chart[3],
                                    Sex::Female => c.chart[4],
                                    _ => c.faint,
                                };
                                widgets::bar_row(ui, c, label, value as f32, total, color);
                            }
                            ui.add_space(6.0);
                            ui.label(
                                RichText::new(format!(
                                    "{} deceased · {} living · {} private",
                                    stats.deceased, stats.living, stats.private
                                ))
                                .size(10.0)
                                .color(c.faint),
                            );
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
                            ui.label(
                                RichText::new("Most common surnames")
                                    .text_style(egui::TextStyle::Name("Section".into()))
                                    .color(c.text),
                            );
                            ui.add_space(4.0);
                            let max =
                                stats.surnames.iter().map(|s| s.count).max().unwrap_or(1) as f32;
                            if stats.surnames.is_empty() {
                                ui.label(
                                    RichText::new("No surnames recorded.")
                                        .size(11.0)
                                        .color(c.muted),
                                );
                            }
                            for (index, surname) in stats.surnames.iter().take(10).enumerate() {
                                widgets::bar_row(
                                    ui,
                                    c,
                                    &surname.key,
                                    surname.count as f32,
                                    max,
                                    c.chart[index % c.chart.len()],
                                );
                            }
                        });
                        ui.add_space(12.0);
                        widgets::card(ui, c, |ui| {
                            ui.set_width(ui.available_width());
                            ui.label(
                                RichText::new("Births by decade")
                                    .text_style(egui::TextStyle::Name("Section".into()))
                                    .color(c.text),
                            );
                            ui.add_space(4.0);
                            let max =
                                stats.decades.iter().map(|d| d.count).max().unwrap_or(1) as f32;
                            if stats.decades.is_empty() {
                                ui.label(
                                    RichText::new("No dated births yet.")
                                        .size(11.0)
                                        .color(c.muted),
                                );
                            }
                            for (index, decade) in stats.decades.iter().enumerate() {
                                widgets::bar_row(
                                    ui,
                                    c,
                                    &format!("{}s", decade.key),
                                    decade.count as f32,
                                    max,
                                    c.chart[index % c.chart.len()],
                                );
                            }
                        });
                        ui.add_space(12.0);
                        widgets::card(ui, c, |ui| {
                            ui.set_width(ui.available_width());
                            ui.label(
                                RichText::new("Places by country")
                                    .text_style(egui::TextStyle::Name("Section".into()))
                                    .color(c.text),
                            );
                            ui.add_space(4.0);
                            let max =
                                stats.countries.iter().map(|d| d.count).max().unwrap_or(1) as f32;
                            for (index, country) in stats.countries.iter().take(8).enumerate() {
                                widgets::bar_row(
                                    ui,
                                    c,
                                    &country.key,
                                    country.count as f32,
                                    max,
                                    c.chart[(index + 2) % c.chart.len()],
                                );
                            }
                        });
                    },
                );
            });

            ui.add_space(14.0);
            widgets::card(ui, c, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("Data health")
                            .text_style(egui::TextStyle::Name("Section".into()))
                            .color(c.text),
                    );
                    widgets::pill(
                        ui,
                        &format!("{} findings", issues.len()),
                        c.panel_alt,
                        c.muted,
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.label(
                            RichText::new("Errors first · click a finding to open the record")
                                .size(9.5)
                                .color(c.faint),
                        );
                    });
                });
                ui.add_space(4.0);
                if issues.is_empty() {
                    ui.label(
                        RichText::new("No issues detected. The tree is internally consistent.")
                            .size(11.5)
                            .color(c.success),
                    );
                }
                let mut open: Option<String> = None;
                for issue in issues.iter().take(12) {
                    let (fill, text_color) = match issue.severity {
                        Severity::Error => (
                            egui::Color32::from_rgba_unmultiplied(
                                c.danger.r(),
                                c.danger.g(),
                                c.danger.b(),
                                30,
                            ),
                            c.danger,
                        ),
                        Severity::Warning => (
                            egui::Color32::from_rgba_unmultiplied(
                                c.gold.r(),
                                c.gold.g(),
                                c.gold.b(),
                                30,
                            ),
                            c.gold,
                        ),
                        Severity::Info => (c.panel_alt, c.muted),
                    };
                    let response = ui
                        .horizontal(|ui| {
                            widgets::pill(ui, issue.severity.label(), fill, text_color);
                            ui.label(RichText::new(&issue.message).size(11.5).color(c.text));
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                if let Some(person) = app.project.person(&issue.subject) {
                                    ui.label(
                                        RichText::new(person.display_name())
                                            .size(10.0)
                                            .color(c.faint),
                                    );
                                }
                            });
                        })
                        .response
                        .interact(Sense::click());
                    if response.clicked() && app.project.people.contains_key(&issue.subject) {
                        open = Some(issue.subject.clone());
                    }
                }
                if issues.len() > 12 {
                    ui.label(
                        RichText::new(format!("+ {} more findings", issues.len() - 12))
                            .size(10.0)
                            .color(c.faint),
                    );
                }
                if let Some(id) = open {
                    app.open_person(id, true);
                }
            });
            ui.add_space(20.0);
        });
}
