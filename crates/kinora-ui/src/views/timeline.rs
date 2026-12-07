use eframe::egui::{self, Align, Layout, RichText, Sense, Stroke, Vec2};
use kinora_core::{Event, EventOwner};

use crate::app::KinoraApp;
use crate::forms::{EventForm, Modal};
use crate::theme::{self, Colors};
use crate::widgets;

pub fn show(app: &mut KinoraApp, ui: &mut egui::Ui, c: &Colors) {
    let selected_name = app
        .selected
        .as_ref()
        .and_then(|id| app.project.person(id))
        .map(|p| p.display_name());

    ui.horizontal(|ui| {
        widgets::page_title(
            ui,
            app.t("nav.timeline"),
            &format!(
                "{} events across {} years",
                app.project.all_events().len(),
                app.project
                    .date_range()
                    .0
                    .zip(app.project.date_range().1)
                    .map(|(a, b)| (b - a + 1).max(0))
                    .unwrap_or(0)
            ),
            c,
        );
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if let Some(id) = app.selected.clone() {
                if widgets::primary_button_icon(ui, "plus", "Add event").clicked() {
                    app.modal = Some(Modal::Event(EventForm::new(id, false)));
                }
            }
            if widgets::chip(
                ui,
                &format!(
                    "Selected: {}",
                    selected_name.clone().unwrap_or_else(|| "none".to_string())
                ),
                app.timeline_focus,
                c,
            )
            .clicked()
            {
                app.timeline_focus = !app.timeline_focus;
            }
        });
    });
    ui.add_space(10.0);
    if app.timeline_focus && app.selected.is_none() {
        ui.label(
            RichText::new("Select a person first, then switch the timeline to them.")
                .size(11.5)
                .color(c.muted),
        );
    }

    egui::ScrollArea::vertical()
        .auto_shrink([false, false])
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            let mut events: Vec<(Event, EventOwner)> = app
                .project
                .all_events()
                .into_iter()
                .map(|(event, owner)| (event.clone(), owner))
                .filter(|(_, owner)| {
                    if !app.timeline_focus {
                        return true;
                    }
                    let selected = app.selected.as_deref();
                    match owner {
                        EventOwner::Person(id) => Some(id.as_str()) == selected,
                        EventOwner::Family(id) => app
                            .project
                            .families
                            .get(id)
                            .map(|f| {
                                f.partners.iter().any(|p| Some(p.as_str()) == selected)
                                    || f.children.iter().any(|p| Some(p.as_str()) == selected)
                            })
                            .unwrap_or(false),
                    }
                })
                .collect();
            if events.is_empty() {
                widgets::empty_state(
                    ui,
                    c,
                    "list-tree",
                    "No events to show",
                    "Add an event from a person's page, or switch the timeline back to everyone.",
                    None,
                );
                return;
            }
            events.sort_by_key(|(event, _)| event.date.sort_key());
            let mut current_year: Option<i32> = None;
            for (event, owner) in events {
                let year = event.date.year;
                if year != current_year {
                    current_year = year;
                    ui.add_space(8.0);
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new(
                                year.map(|y| y.to_string())
                                    .unwrap_or_else(|| "Undated".to_string()),
                            )
                            .size(30.0)
                            .family(theme::serif())
                            .color(c.accent),
                        );
                        let (rect, _) = ui.allocate_exact_size(
                            Vec2::new(ui.available_width(), 1.0),
                            Sense::hover(),
                        );
                        ui.painter().hline(
                            rect.x_range(),
                            rect.center().y,
                            Stroke::new(1.0_f32, c.border),
                        );
                    });
                    ui.add_space(2.0);
                }
                let (owner_label, owner_id, is_family) = match &owner {
                    EventOwner::Person(id) => (
                        app.project
                            .person(id)
                            .map(|p| p.display_name())
                            .unwrap_or_else(|| "Unknown".to_string()),
                        Some(id.clone()),
                        false,
                    ),
                    EventOwner::Family(id) => {
                        let names = app
                            .project
                            .families
                            .get(id)
                            .map(|f| {
                                f.partners
                                    .iter()
                                    .filter_map(|p| app.project.person(p).map(|x| x.display_name()))
                                    .collect::<Vec<_>>()
                                    .join(" & ")
                            })
                            .unwrap_or_else(|| "Family".to_string());
                        let first = app
                            .project
                            .families
                            .get(id)
                            .and_then(|f| f.partners.first().cloned());
                        (names, first, true)
                    }
                };
                let place = event
                    .place
                    .as_deref()
                    .and_then(|id| app.project.places.get(id))
                    .map(|p| p.display())
                    .unwrap_or_default();
                let description = event.description.clone();
                let date = event.date.display();
                let label = event.label().to_string();
                let glyph = crate::widgets::event_mark(event.kind);
                let citations = event.citations.len();
                let edit_event = event.clone();
                let mut edit = false;
                let mut open_owner = false;
                let response = egui::Frame::none()
                    .fill(c.card)
                    .stroke(Stroke::new(1.0_f32, c.border))
                    .rounding(egui::Rounding::same(10.0))
                    .inner_margin(egui::Margin::same(12.0))
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.horizontal_top(|ui| {
                            let (rect, _) =
                                ui.allocate_exact_size(Vec2::new(32.0, 32.0), Sense::hover());
                            ui.painter()
                                .circle_filled(rect.center(), 15.0, c.accent_soft);
                            crate::lucide::paint(ui.painter(), rect.shrink(8.0), glyph, c.accent);
                            ui.vertical(|ui| {
                                ui.horizontal(|ui| {
                                    let responder = ui.add(
                                        egui::Label::new(
                                            RichText::new(owner_label)
                                                .size(13.0)
                                                .family(theme::strong())
                                                .color(c.text),
                                        )
                                        .sense(Sense::click()),
                                    );
                                    if responder.clicked() {
                                        open_owner = true;
                                    }
                                    ui.label(
                                        RichText::new(format!("· {label}"))
                                            .size(12.0)
                                            .color(c.accent),
                                    );
                                    if is_family {
                                        widgets::pill(ui, "couple", c.panel_alt, c.muted);
                                    }
                                    if citations > 0 {
                                        widgets::pill(
                                            ui,
                                            &format!("{citations} src"),
                                            c.panel_alt,
                                            c.muted,
                                        );
                                    }
                                });
                                let mut detail = date;
                                if !place.is_empty() {
                                    detail.push_str(" · ");
                                    detail.push_str(&place);
                                }
                                ui.label(RichText::new(detail).size(11.0).color(c.muted));
                                if !description.is_empty() {
                                    ui.label(RichText::new(description).size(11.5).color(c.muted));
                                }
                            });
                            ui.with_layout(Layout::right_to_left(Align::TOP), |ui| {
                                if widgets::icon_button(ui, "pencil", "Edit event").clicked() {
                                    edit = true;
                                }
                                if let Some(id) = &owner_id {
                                    if widgets::icon_button(ui, "chevron-right", "Open person")
                                        .clicked()
                                    {
                                        let _ = id;
                                        open_owner = true;
                                    }
                                }
                            });
                        });
                    })
                    .response;
                let response = response.interact(Sense::click());
                if response.double_clicked() {
                    if let Some(id) = owner_id.clone() {
                        app.open_person(id, true);
                    }
                }
                if open_owner {
                    if let Some(id) = owner_id {
                        app.open_person(id, true);
                    }
                }
                if edit {
                    let (owner_key, family) = match &owner {
                        EventOwner::Person(id) => (id.clone(), false),
                        EventOwner::Family(id) => (id.clone(), true),
                    };
                    app.modal = Some(Modal::Event(EventForm::from_event(
                        &owner_key,
                        family,
                        &edit_event,
                        &app.project,
                    )));
                }
                ui.add_space(4.0);
            }
            ui.add_space(20.0);
        });
}
