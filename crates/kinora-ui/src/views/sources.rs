use eframe::egui::{self, Align, Layout, RichText, Sense, Stroke};
use kinora_core::Source;

use crate::app::KinoraApp;
use crate::forms::{Modal, SourceForm};
use crate::theme::{self, Colors};
use crate::widgets;

pub fn show(app: &mut KinoraApp, ui: &mut egui::Ui, c: &Colors) {
    let counts = citation_counts(app);
    let mut sources: Vec<Source> = app.project.sources.values().cloned().collect();
    sources.sort_by_key(|s| s.title.to_lowercase());
    let selected = app
        .source_selected
        .clone()
        .filter(|id| app.project.sources.contains_key(id))
        .or_else(|| sources.first().map(|s| s.id.clone()));

    ui.horizontal(|ui| {
        widgets::page_title(
            ui,
            app.t("nav.sources"),
            "Every claim deserves a record. Keep citations and archived documents together.",
            c,
        );
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if widgets::primary_button_icon(ui, "plus", "Add source").clicked() {
                app.modal = Some(Modal::Source(SourceForm::default()));
            }
        });
    });
    ui.add_space(10.0);

    if sources.is_empty() {
        widgets::empty_state(
            ui,
            c,
            "quote",
            "No sources yet",
            "Add a parish register, census, letter or archive reference, then cite it from any event.",
            Some("Add the first source"),
        );
        return;
    }

    egui::ScrollArea::vertical()
        .auto_shrink([false, false])
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            let pairs = sources.chunks(2);
            for pair in pairs {
                ui.columns(2, |cols| {
                    for (index, source) in pair.iter().enumerate() {
                        let is_selected = selected.as_deref() == Some(source.id.as_str());
                        let citation_count = counts.get(&source.id).copied().unwrap_or(0);
                        let response = egui::Frame::none()
                            .fill(if is_selected { c.accent_soft } else { c.card })
                            .stroke(Stroke::new(
                                1.0_f32,
                                if is_selected { c.accent } else { c.border },
                            ))
                            .rounding(theme::round(13.0))
                            .inner_margin(egui::Margin::same(16.0))
                            .show(&mut cols[index], |ui| {
                                ui.set_width(ui.available_width());
                                ui.horizontal_top(|ui| {
                                    crate::lucide::icon(
                                        ui,
                                        "quote",
                                        theme::ICON_MD,
                                        if is_selected { c.accent } else { c.faint },
                                    );
                                    ui.vertical(|ui| {
                                        ui.label(
                                            RichText::new(&source.title)
                                                .size(15.0)
                                                .family(theme::serif())
                                                .color(c.text),
                                        );
                                        let detail =
                                            [source.author.clone(), source.publication.clone()]
                                                .into_iter()
                                                .filter(|s| !s.trim().is_empty())
                                                .collect::<Vec<_>>()
                                                .join(" · ");
                                        if !detail.is_empty() {
                                            ui.label(
                                                RichText::new(detail).size(10.5).color(c.muted),
                                            );
                                        }
                                        if !source.repository.is_empty() {
                                            ui.label(
                                                RichText::new(&source.repository)
                                                    .size(10.5)
                                                    .color(c.faint),
                                            );
                                        }
                                    });
                                });
                                ui.add_space(8.0);
                                ui.horizontal(|ui| {
                                    widgets::pill(
                                        ui,
                                        &format!("{citation_count} citations"),
                                        c.panel_alt,
                                        c.muted,
                                    );
                                    if !source.url.is_empty() {
                                        widgets::pill(ui, "link", c.panel_alt, c.accent);
                                    }
                                    if source.person.is_some() {
                                        widgets::pill(ui, "person", c.panel_alt, c.muted);
                                    }
                                });
                            })
                            .response
                            .interact(Sense::click());
                        if response.clicked() {
                            app.source_selected = Some(source.id.clone());
                        }
                    }
                });
                ui.add_space(6.0);
            }
            ui.add_space(10.0);
            if let Some(id) = selected {
                detail(app, ui, c, &id, counts.get(&id).copied().unwrap_or(0));
            }
            ui.add_space(20.0);
        });
}

fn citation_counts(app: &KinoraApp) -> std::collections::HashMap<String, usize> {
    let mut counts = std::collections::HashMap::new();
    for person in app.project.people.values() {
        for citation in &person.citations {
            *counts.entry(citation.source.clone()).or_insert(0) += 1;
        }
        for event in &person.events {
            for citation in &event.citations {
                *counts.entry(citation.source.clone()).or_insert(0) += 1;
            }
        }
    }
    for family in app.project.families.values() {
        for citation in &family.citations {
            *counts.entry(citation.source.clone()).or_insert(0) += 1;
        }
        for event in &family.events {
            for citation in &event.citations {
                *counts.entry(citation.source.clone()).or_insert(0) += 1;
            }
        }
    }
    counts
}

fn detail(app: &mut KinoraApp, ui: &mut egui::Ui, c: &Colors, id: &str, count: usize) {
    let Some(source) = app.project.sources.get(id).cloned() else {
        return;
    };
    let mut edit = false;
    widgets::card(ui, c, |ui| {
        ui.set_width(ui.available_width());
        ui.horizontal_top(|ui| {
            ui.vertical(|ui| {
                ui.label(
                    RichText::new(&source.title)
                        .text_style(egui::TextStyle::Name("Section".into()))
                        .color(c.text),
                );
                for (label, value) in [
                    ("Author", source.author.as_str()),
                    ("Published", source.publication.as_str()),
                    ("Repository", source.repository.as_str()),
                ] {
                    if !value.trim().is_empty() {
                        widgets::kv_row(ui, c, label, value);
                    }
                }
                if !source.url.is_empty() {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new("Link").size(11.0).color(c.faint));
                        let response = ui.add(
                            egui::Label::new(RichText::new(&source.url).size(11.5).color(c.accent))
                                .sense(Sense::click()),
                        );
                        if response.clicked() {
                            let url = source.url.clone();
                            app.platform.open_url(&url);
                        }
                    });
                }
                if let Some(person) = &source.person {
                    if let Some(p) = app.project.person(person) {
                        let response = ui
                            .horizontal(|ui| {
                                ui.label(RichText::new("About").size(11.0).color(c.faint));
                                ui.label(RichText::new(p.display_name()).size(11.5).color(c.text));
                            })
                            .response
                            .interact(Sense::click());
                        if response.clicked() {
                            let id = p.id.clone();
                            app.open_person(id, true);
                        }
                    }
                }
                if !source.notes.trim().is_empty() {
                    ui.add_space(4.0);
                    ui.label(RichText::new(&source.notes).size(11.5).color(c.muted));
                }
            });
            ui.with_layout(Layout::right_to_left(Align::TOP), |ui| {
                if widgets::secondary_button(ui, "Edit").clicked() {
                    edit = true;
                }
                widgets::pill(ui, &format!("{count} citations"), c.accent_soft, c.accent);
            });
        });
        ui.add_space(6.0);
        widgets::label(ui, "CITED ON", c);
        let mut rows = Vec::new();
        for person in app.project.people.values() {
            for citation in &person.citations {
                if citation.source == source.id {
                    rows.push((
                        person.display_name(),
                        "Person".to_string(),
                        citation.page.clone(),
                        Some(person.id.clone()),
                    ));
                }
            }
            for event in &person.events {
                for citation in &event.citations {
                    if citation.source == source.id {
                        rows.push((
                            person.display_name(),
                            event.label().to_string(),
                            citation.page.clone(),
                            Some(person.id.clone()),
                        ));
                    }
                }
            }
        }
        for family in app.project.families.values() {
            for event in &family.events {
                for citation in &event.citations {
                    if citation.source == source.id {
                        let names = family
                            .partners
                            .iter()
                            .filter_map(|p| app.project.person(p).map(|x| x.display_name()))
                            .collect::<Vec<_>>()
                            .join(" & ");
                        rows.push((
                            names,
                            event.label().to_string(),
                            citation.page.clone(),
                            None,
                        ));
                    }
                }
            }
        }
        if rows.is_empty() {
            ui.label(
                RichText::new("This source is not cited yet.")
                    .size(11.0)
                    .color(c.muted),
            );
        }
        for (who, what, page, person) in rows.into_iter().take(10) {
            let response = ui
                .horizontal(|ui| {
                    ui.label(
                        RichText::new(what)
                            .size(10.5)
                            .family(theme::strong())
                            .color(c.accent),
                    );
                    ui.label(RichText::new(who).size(11.0).color(c.text));
                    if !page.is_empty() {
                        ui.label(RichText::new(page).size(10.0).color(c.faint));
                    }
                })
                .response
                .interact(Sense::click());
            if response.clicked() {
                if let Some(person) = person {
                    app.open_person(person, true);
                }
            }
        }
    });
    if edit {
        app.modal = Some(Modal::Source(SourceForm::from_source(&source)));
    }
}
