use eframe::egui::{self, Align, Layout, RichText, Sense, Stroke, Vec2};
use kinora_core::{relation::relation, EventKind, Person, TaskStatus};

use crate::app::{KinoraApp, View};
use crate::forms::{EventForm, MediaForm, Modal, RelativeForm, RelativeKind, TaskForm};
use crate::theme::{self, Colors};
use crate::widgets;

pub fn show(app: &mut KinoraApp, ui: &mut egui::Ui, c: &Colors) {
    let Some(id) = app.selected.clone() else {
        widgets::empty_state(
            ui,
            c,
            "user-round",
            "Choose a person",
            "Select someone from People, a chart, or the inspector.",
            Some("Go to People"),
        );
        if widgets::primary_button(ui, "People").clicked() {
            app.view = View::People;
        }
        return;
    };
    let Some(person) = app.project.person(&id).cloned() else {
        app.selected = None;
        return;
    };

    header(app, ui, c, &person);
    ui.add_space(12.0);
    egui::ScrollArea::vertical()
        .auto_shrink([false, false])
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            let left_width = (ui.available_width() * 0.62).max(320.0);
            ui.horizontal_top(|ui| {
                ui.allocate_ui_with_layout(
                    Vec2::new(left_width, 0.0),
                    Layout::top_down(Align::LEFT),
                    |ui| {
                        timeline(app, ui, c, &person);
                        ui.add_space(14.0);
                        notes(app, ui, c, &person);
                        ui.add_space(14.0);
                        sources(app, ui, c, &person);
                        ui.add_space(14.0);
                        media(app, ui, c, &person);
                    },
                );
                ui.add_space(16.0);
                ui.allocate_ui_with_layout(
                    Vec2::new((ui.available_width() - 46.0).max(0.0), 0.0),
                    Layout::top_down(Align::LEFT),
                    |ui| {
                        family(app, ui, c, &person);
                        ui.add_space(14.0);
                        details(app, ui, c, &person);
                        ui.add_space(14.0);
                        research(app, ui, c, &person);
                        ui.add_space(14.0);
                        danger(app, ui, c, &person);
                    },
                );
            });
            ui.add_space(24.0);
        });
}

fn header(app: &mut KinoraApp, ui: &mut egui::Ui, c: &Colors, person: &Person) {
    let mut edit = false;
    let mut add_event = false;
    let mut add_relative: Option<RelativeKind> = None;
    let mut set_home = false;
    let home = app.home_id();
    let relationship = home
        .as_ref()
        .filter(|h| **h != person.id)
        .map(|h| relation(&app.project, &person.id, h));
    let is_home = home.as_deref() == Some(person.id.as_str());

    egui::Frame::none()
        .fill(c.card)
        .stroke(Stroke::new(1.0_f32, c.border))
        .rounding(theme::round(16.0))
        .inner_margin(egui::Margin::same(20.0))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal_top(|ui| {
                widgets::avatar_bordered(
                    ui,
                    &person.initials(),
                    82.0,
                    &person.id,
                    c,
                    if is_home { c.accent } else { c.border },
                );
                ui.add_space(8.0);
                ui.vertical(|ui| {
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new(person.display_name())
                                .text_style(egui::TextStyle::Name("PageTitle".into()))
                                .color(c.text),
                        );
                        if is_home {
                            widgets::pill(ui, "HOME", c.accent_soft, c.accent);
                        }
                        if person.private {
                            widgets::pill(ui, "PRIVATE", c.panel_alt, c.muted);
                        }
                    });
                    ui.horizontal_wrapped(|ui| {
                        if !person.lifespan().is_empty() {
                            ui.label(RichText::new(person.lifespan()).size(14.0).color(c.muted));
                            ui.label(RichText::new("·").color(c.faint));
                        }
                        ui.label(RichText::new(person.sex.label()).size(12.0).color(c.muted));
                        if let Some(rel) = &relationship {
                            if rel.related {
                                ui.label(RichText::new("·").color(c.faint));
                                ui.label(
                                    RichText::new(format!("{} of home", rel.label))
                                        .size(12.0)
                                        .color(c.accent),
                                );
                            }
                        }
                        if let Some(age) = person.age() {
                            ui.label(RichText::new("·").color(c.faint));
                            ui.label(
                                RichText::new(if person.is_living() {
                                    format!("age {age}")
                                } else {
                                    format!("died at {age}")
                                })
                                .size(12.0)
                                .color(c.muted),
                            );
                        }
                    });
                    if !person.tags.is_empty() {
                        ui.add_space(4.0);
                        ui.horizontal_wrapped(|ui| {
                            for tag in &person.tags {
                                widgets::pill(ui, tag, c.panel_alt, c.muted);
                            }
                        });
                    }
                });
                ui.with_layout(Layout::right_to_left(Align::TOP), |ui| {
                    if widgets::secondary_button(ui, "Edit").clicked() {
                        edit = true;
                    }
                    if widgets::primary_button(ui, "Add event").clicked() {
                        add_event = true;
                    }
                    ui.menu_button("Add relative", |ui| {
                        for (kind, label) in [
                            (RelativeKind::Parent, "Parent"),
                            (RelativeKind::Partner, "Partner"),
                            (RelativeKind::Child, "Child"),
                            (RelativeKind::Sibling, "Sibling"),
                        ] {
                            if ui.button(label).clicked() {
                                add_relative = Some(kind);
                                ui.close_menu();
                            }
                        }
                    });
                    if widgets::ghost_button(ui, "Set home").clicked() {
                        set_home = true;
                    }
                });
            });
        });
    if edit {
        app.modal = Some(Modal::Person(crate::forms::PersonForm::from_person(
            person,
            &app.project,
        )));
    }
    if add_event {
        app.modal = Some(Modal::Event(EventForm::new(person.id.clone(), false)));
    }
    if let Some(kind) = add_relative {
        app.modal = Some(Modal::Relative(RelativeForm::new(
            person.id.clone(),
            kind,
            kinora_core::Sex::Unknown,
        )));
    }
    if set_home {
        app.set_home(person.id.clone());
    }
}

fn timeline(app: &mut KinoraApp, ui: &mut egui::Ui, c: &Colors, person: &Person) {
    let mut edit: Option<kinora_core::Event> = None;
    let mut remove: Option<String> = None;
    ui.horizontal(|ui| {
        ui.label(
            RichText::new("Life timeline")
                .text_style(egui::TextStyle::Name("Section".into()))
                .color(c.text),
        );
        widgets::pill(
            ui,
            &format!("{} events", person.events.len()),
            c.panel_alt,
            c.muted,
        );
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if widgets::ghost_button(ui, "Add").clicked() {
                app.modal = Some(Modal::Event(EventForm::new(person.id.clone(), false)));
            }
        });
    });
    ui.add_space(6.0);
    widgets::card(ui, c, |ui| {
        ui.set_width(ui.available_width());
        if person.events.is_empty() {
            widgets::empty_state(
                ui,
                c,
                "calendar-plus",
                "No events recorded",
                "Add a birth, marriage, residence, occupation or any custom fact.",
                Some("Add the first event"),
            );
            return;
        }
        let mut events: Vec<&kinora_core::Event> = person.events.iter().collect();
        events.sort_by_key(|e| e.date.sort_key());
        for event in events {
            let place = event
                .place
                .as_deref()
                .and_then(|id| app.project.places.get(id))
                .map(|p| p.display())
                .unwrap_or_default();
            ui.horizontal_top(|ui| {
                ui.allocate_ui_with_layout(
                    Vec2::new(70.0, 34.0),
                    Layout::top_down(Align::LEFT),
                    |ui| {
                        ui.label(
                            RichText::new(event.date.short())
                                .size(20.0)
                                .family(theme::serif())
                                .color(c.accent),
                        );
                        ui.label(
                            RichText::new(if event.date.year.is_some() {
                                event.date.display()
                            } else {
                                "date unknown".to_string()
                            })
                            .size(9.0)
                            .color(c.faint),
                        );
                    },
                );
                let (rect, _) = ui.allocate_exact_size(Vec2::new(26.0, 34.0), Sense::hover());
                ui.painter()
                    .circle_filled(rect.center(), 13.0, c.accent_soft);
                crate::lucide::paint(
                    ui.painter(),
                    rect.shrink(8.0),
                    crate::lucide::event_icon(event.kind),
                    c.accent,
                );
                ui.vertical(|ui| {
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new(event.label())
                                .size(13.0)
                                .family(theme::strong())
                                .color(c.text),
                        );
                        if !event.citations.is_empty() {
                            widgets::pill(
                                ui,
                                &format!("{} src", event.citations.len()),
                                c.accent_soft,
                                c.accent,
                            );
                        }
                    });
                    if !place.is_empty() {
                        ui.label(RichText::new(place).size(11.0).color(c.muted));
                    }
                    if !event.description.is_empty() {
                        ui.label(RichText::new(&event.description).size(11.5).color(c.muted));
                    }
                });
                ui.with_layout(Layout::right_to_left(Align::TOP), |ui| {
                    if widgets::icon_button(ui, "x", "Delete event").clicked() {
                        remove = Some(event.id.clone());
                    }
                    if widgets::icon_button(ui, "pencil", "Edit event").clicked() {
                        edit = Some(event.clone());
                    }
                });
            });
            ui.add_space(2.0);
        }
    });
    if let Some(event) = edit {
        app.modal = Some(Modal::Event(EventForm::from_event(
            &person.id,
            false,
            &event,
            &app.project,
        )));
    }
    if let Some(event_id) = remove {
        app.mutate(|project| {
            project.delete_event(&event_id);
        });
        app.toast("Event deleted");
    }
}

fn notes(app: &mut KinoraApp, ui: &mut egui::Ui, c: &Colors, person: &Person) {
    ui.label(
        RichText::new("Notes")
            .text_style(egui::TextStyle::Name("Section".into()))
            .color(c.text),
    );
    ui.add_space(4.0);
    widgets::card(ui, c, |ui| {
        ui.set_width(ui.available_width());
        let mut focused = false;
        let mut changed = false;
        if let Some(p) = app.project.person_mut(&person.id) {
            let response = ui.add(
                egui::TextEdit::multiline(&mut p.notes)
                    .hint_text("Research notes, stories, transcription…")
                    .desired_rows(4)
                    .desired_width(ui.available_width()),
            );
            focused = response.gained_focus();
            changed = response.changed();
        }
        if focused {
            app.checkpoint();
        }
        if changed {
            app.dirty = true;
        }
    });
}

fn sources(app: &mut KinoraApp, ui: &mut egui::Ui, c: &Colors, person: &Person) {
    let mut counts: std::collections::BTreeMap<String, usize> = std::collections::BTreeMap::new();
    for citation in &person.citations {
        *counts.entry(citation.source.clone()).or_insert(0) += 1;
    }
    for event in &person.events {
        for citation in &event.citations {
            *counts.entry(citation.source.clone()).or_insert(0) += 1;
        }
    }
    ui.horizontal(|ui| {
        ui.label(
            RichText::new("Sources")
                .text_style(egui::TextStyle::Name("Section".into()))
                .color(c.text),
        );
        widgets::pill(ui, &format!("{}", counts.len()), c.panel_alt, c.muted);
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if widgets::ghost_button(ui, "Cite source").clicked() {
                app.modal = Some(Modal::Source(crate::forms::SourceForm {
                    person: Some(person.id.clone()),
                    ..Default::default()
                }));
            }
        });
    });
    ui.add_space(4.0);
    widgets::card(ui, c, |ui| {
        ui.set_width(ui.available_width());
        if counts.is_empty() {
            ui.label(
                RichText::new("No sources cited yet. Every good genealogy claim starts with one.")
                    .size(11.5)
                    .color(c.muted),
            );
            return;
        }
        for (source_id, count) in counts {
            if let Some(source) = app.project.sources.get(&source_id) {
                let response = ui
                    .horizontal(|ui| {
                        crate::lucide::icon(ui, "quote", theme::ICON_SM, c.accent);
                        ui.vertical(|ui| {
                            ui.label(
                                RichText::new(&source.title)
                                    .size(12.0)
                                    .family(theme::strong())
                                    .color(c.text),
                            );
                            let detail = [
                                source.author.clone(),
                                source.publication.clone(),
                                source.repository.clone(),
                            ]
                            .into_iter()
                            .filter(|s| !s.trim().is_empty())
                            .collect::<Vec<_>>()
                            .join(" · ");
                            ui.label(RichText::new(detail).size(10.5).color(c.muted));
                        });
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            widgets::pill(ui, &format!("{count}"), c.panel_alt, c.muted);
                        });
                    })
                    .response
                    .interact(Sense::click());
                if response.clicked() {
                    app.source_selected = Some(source_id.clone());
                    app.view = View::Sources;
                }
                ui.add_space(2.0);
            }
        }
    });
}

fn media(app: &mut KinoraApp, ui: &mut egui::Ui, c: &Colors, person: &Person) {
    ui.horizontal(|ui| {
        ui.label(
            RichText::new("Media")
                .text_style(egui::TextStyle::Name("Section".into()))
                .color(c.text),
        );
        widgets::pill(ui, &format!("{}", person.media.len()), c.panel_alt, c.muted);
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if widgets::ghost_button(ui, "Add").clicked() {
                app.modal = Some(Modal::Media(MediaForm {
                    people: vec![person.id.clone()],
                    ..Default::default()
                }));
            }
        });
    });
    ui.add_space(4.0);
    widgets::card(ui, c, |ui| {
        ui.set_width(ui.available_width());
        if person.media.is_empty() {
            ui.label(
                RichText::new("No photos or documents linked.")
                    .size(11.5)
                    .color(c.muted),
            );
            return;
        }
        ui.horizontal_wrapped(|ui| {
            for media_id in &person.media {
                if let Some(media) = app.project.media.get(media_id) {
                    let response = ui
                        .allocate_ui_with_layout(
                            Vec2::new(126.0, 92.0),
                            Layout::top_down(Align::LEFT),
                            |ui| {
                                egui::Frame::none()
                                    .fill(theme::identity_color(media_id, c))
                                    .rounding(theme::round(10.0))
                                    .inner_margin(egui::Margin::same(8.0))
                                    .show(ui, |ui| {
                                        ui.set_width(110.0);
                                        let (icon_rect, _) = ui
                                            .allocate_exact_size(Vec2::splat(18.0), Sense::hover());
                                        crate::lucide::paint(
                                            ui.painter(),
                                            icon_rect,
                                            crate::lucide::media_icon(media.kind),
                                            c.card,
                                        );
                                        ui.add_sized(
                                            [108.0, 28.0],
                                            egui::Label::new(
                                                RichText::new(media.display())
                                                    .size(10.5)
                                                    .color(c.card),
                                            )
                                            .wrap(),
                                        );
                                    });
                            },
                        )
                        .response
                        .interact(Sense::click());
                    if response.clicked() {
                        app.media_selected = Some(media_id.clone());
                        app.view = View::Media;
                    }
                }
            }
        });
    });
}

fn family(app: &mut KinoraApp, ui: &mut egui::Ui, c: &Colors, person: &Person) {
    let parents = app.project.parents(&person.id);
    let partners = app.project.partners(&person.id);
    let children = app.project.children(&person.id);
    let mut open: Option<String> = None;
    let mut add: Option<RelativeKind> = None;
    let mut marriage = None;
    if let Some(partner) = partners.first() {
        if let Some(family) = app.project.find_union(&person.id, partner) {
            if let Some(event) = family.marriage() {
                marriage = Some((
                    event.date.display(),
                    event
                        .place
                        .as_deref()
                        .and_then(|id| app.project.places.get(id))
                        .map(|p| p.display())
                        .unwrap_or_default(),
                ));
            }
        }
    }
    ui.horizontal(|ui| {
        ui.label(
            RichText::new("Family")
                .text_style(egui::TextStyle::Name("Section".into()))
                .color(c.text),
        );
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.menu_button("Add", |ui| {
                for (kind, label) in [
                    (RelativeKind::Parent, "Parent"),
                    (RelativeKind::Partner, "Partner"),
                    (RelativeKind::Child, "Child"),
                    (RelativeKind::Sibling, "Sibling"),
                ] {
                    if ui.button(label).clicked() {
                        add = Some(kind);
                        ui.close_menu();
                    }
                }
            });
        });
    });
    ui.add_space(4.0);
    widgets::card(ui, c, |ui| {
        ui.set_width(ui.available_width());
        if let Some((date, place)) = marriage {
            ui.horizontal(|ui| {
                crate::lucide::icon(ui, "heart", 14.0, c.accent);
                ui.label(
                    RichText::new(format!(
                        "Married {date}{}",
                        if place.is_empty() {
                            String::new()
                        } else {
                            format!(" · {place}")
                        }
                    ))
                    .size(11.5)
                    .color(c.muted),
                );
            });
            widgets::divider(ui, c);
        }
        if !parents.is_empty() {
            widgets::label(ui, "PARENTS", c);
            for id in &parents {
                if let Some(p) = app.project.person(id) {
                    if family_person(ui, c, p).clicked() {
                        open = Some(p.id.clone());
                    }
                }
            }
            ui.add_space(4.0);
        }
        if !partners.is_empty() {
            widgets::label(ui, "PARTNERS", c);
            for id in &partners {
                if let Some(p) = app.project.person(id) {
                    if family_person(ui, c, p).clicked() {
                        open = Some(p.id.clone());
                    }
                }
            }
            ui.add_space(4.0);
        }
        if !children.is_empty() {
            widgets::label(ui, &format!("CHILDREN ({})", children.len()), c);
            for id in children.iter().take(10) {
                if let Some(p) = app.project.person(id) {
                    if family_person(ui, c, p).clicked() {
                        open = Some(p.id.clone());
                    }
                }
            }
            if children.len() > 10 {
                ui.label(
                    RichText::new(format!("+ {} more", children.len() - 10))
                        .size(10.5)
                        .color(c.faint),
                );
            }
        }
        if parents.is_empty() && partners.is_empty() && children.is_empty() {
            ui.label(
                RichText::new("No relationships yet.")
                    .size(11.5)
                    .color(c.muted),
            );
        }
    });
    if let Some(id) = open {
        app.open_person(id, true);
    }
    if let Some(kind) = add {
        app.modal = Some(Modal::Relative(RelativeForm::new(
            person.id.clone(),
            kind,
            kinora_core::Sex::Unknown,
        )));
    }
}

fn family_person(ui: &mut egui::Ui, c: &Colors, person: &Person) -> egui::Response {
    let response = ui
        .horizontal(|ui| {
            widgets::avatar(ui, &person.initials(), 28.0, &person.id, c);
            ui.vertical(|ui| {
                ui.label(
                    RichText::new(person.display_name())
                        .size(12.0)
                        .family(theme::strong())
                        .color(c.text),
                );
                ui.label(RichText::new(person.lifespan()).size(10.0).color(c.muted));
            });
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                crate::lucide::icon(ui, "chevron-right", 14.0, c.faint);
            });
        })
        .response;
    response.interact(Sense::click())
}

fn details(app: &mut KinoraApp, ui: &mut egui::Ui, c: &Colors, person: &Person) {
    ui.label(
        RichText::new("Details")
            .text_style(egui::TextStyle::Name("Section".into()))
            .color(c.text),
    );
    ui.add_space(4.0);
    widgets::card(ui, c, |ui| {
        ui.set_width(ui.available_width());
        widgets::kv_row(ui, c, "Record", &format!("Person {}", person.id));
        widgets::kv_row(ui, c, "Sex", person.sex.label());
        if let Some(birth) = person.birth() {
            widgets::kv_row(
                ui,
                c,
                "Birth",
                &format!(
                    "{}{}",
                    birth.date.display(),
                    birth
                        .place
                        .as_deref()
                        .and_then(|id| app.project.places.get(id))
                        .map(|p| format!(" · {}", p.display()))
                        .unwrap_or_default()
                ),
            );
        }
        if let Some(death) = person.death() {
            widgets::kv_row(
                ui,
                c,
                "Death",
                &format!(
                    "{}{}",
                    death.date.display(),
                    death
                        .place
                        .as_deref()
                        .and_then(|id| app.project.places.get(id))
                        .map(|p| format!(" · {}", p.display()))
                        .unwrap_or_default()
                ),
            );
        }
        if let Some(burial) = person.burial() {
            widgets::kv_row(
                ui,
                c,
                "Burial",
                &format!(
                    "{}{}",
                    burial.date.display(),
                    burial
                        .place
                        .as_deref()
                        .and_then(|id| app.project.places.get(id))
                        .map(|p| format!(" · {}", p.display()))
                        .unwrap_or_default()
                ),
            );
        }
        widgets::kv_row(
            ui,
            c,
            "Living",
            if person.is_living() { "Yes" } else { "No" },
        );
        for event in &person.events {
            if !matches!(
                event.kind,
                EventKind::Birth | EventKind::Death | EventKind::Burial | EventKind::Cremation
            ) && (event.kind == EventKind::Occupation || event.kind == EventKind::Education)
            {
                widgets::kv_row(
                    ui,
                    c,
                    event.kind.label(),
                    &format!(
                        "{}{}",
                        event.description,
                        if event.date.year.is_some() {
                            format!(" · {}", event.date.short())
                        } else {
                            String::new()
                        }
                    ),
                );
            }
        }
        if !person.tags.is_empty() {
            widgets::kv_row(ui, c, "Tags", &person.tags.join(", "));
        }
        if person.private {
            widgets::kv_row(ui, c, "Privacy", "Private record");
        }
    });
}

fn research(app: &mut KinoraApp, ui: &mut egui::Ui, c: &Colors, person: &Person) {
    let tasks = app
        .project
        .tasks_for(&person.id)
        .into_iter()
        .cloned()
        .collect::<Vec<_>>();
    ui.horizontal(|ui| {
        ui.label(
            RichText::new("Research")
                .text_style(egui::TextStyle::Name("Section".into()))
                .color(c.text),
        );
        widgets::pill(ui, &format!("{}", tasks.len()), c.panel_alt, c.muted);
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if widgets::ghost_button(ui, "Task").clicked() {
                app.modal = Some(Modal::Task(TaskForm::new(Some(person.id.clone()))));
            }
        });
    });
    ui.add_space(4.0);
    widgets::card(ui, c, |ui| {
        ui.set_width(ui.available_width());
        if tasks.is_empty() {
            ui.label(
                RichText::new("No open research questions for this person.")
                    .size(11.5)
                    .color(c.muted),
            );
            return;
        }
        for task in tasks {
            let (fill, _) = match task.status {
                TaskStatus::Open => (c.panel_alt, ""),
                TaskStatus::InProgress => (c.accent_soft, ""),
                TaskStatus::Blocked => (c.panel_alt, ""),
                TaskStatus::Done => (c.panel_alt, ""),
            };
            let response = ui
                .horizontal(|ui| {
                    crate::lucide::icon(
                        ui,
                        if task.priority == 1 {
                            "circle-dot"
                        } else {
                            "circle"
                        },
                        theme::ICON_XS,
                        if task.priority == 1 {
                            c.danger
                        } else {
                            c.faint
                        },
                    );
                    ui.label(
                        RichText::new(&task.title)
                            .size(11.5)
                            .family(theme::strong())
                            .color(c.text),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        widgets::pill(ui, task.status.label(), fill, c.text);
                    });
                })
                .response
                .interact(Sense::click());
            if response.clicked() {
                app.modal = Some(Modal::Task(TaskForm::from_task(&task)));
            }
        }
    });
}

fn danger(app: &mut KinoraApp, ui: &mut egui::Ui, c: &Colors, person: &Person) {
    if widgets::ghost_button(ui, "Delete this person").clicked() {
        app.modal = Some(Modal::ConfirmDelete {
            person: person.id.clone(),
        });
    }
    ui.label(
        RichText::new("Removes the person and repairs all family links.")
            .size(10.0)
            .color(c.faint),
    );
}
