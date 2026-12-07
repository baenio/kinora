use eframe::egui::{self, Align, Align2, Layout, RichText, Sense, Stroke, Vec2};
use kinora_core::{EventOwner, Place};

use crate::app::{KinoraApp, View};
use crate::forms::{Modal, PlaceForm};
use crate::theme::{self, Colors};
use crate::widgets;

pub fn show(app: &mut KinoraApp, ui: &mut egui::Ui, c: &Colors) {
    let usage = usage_counts(app);
    let mut places: Vec<Place> = app.project.places.values().cloned().collect();
    places.sort_by_key(|p| p.display().to_lowercase());
    let selected = app
        .place_selected
        .clone()
        .filter(|id| app.project.places.contains_key(id))
        .or_else(|| places.first().map(|p| p.id.clone()));

    ui.horizontal(|ui| {
        widgets::page_title(
            ui,
            app.t("nav.places"),
            "A gazetteer of every recorded location, with a coordinate index.",
            c,
        );
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if widgets::primary_button_icon(ui, "plus", "Add place").clicked() {
                app.modal = Some(Modal::Place(PlaceForm::default()));
            }
        });
    });
    ui.add_space(10.0);

    if places.is_empty() {
        widgets::empty_state(
            ui,
            c,
            "map-pin",
            "No places yet",
            "Places are created automatically from events, or you can add one here.",
            Some("Add the first place"),
        );
        return;
    }

    let left_width = (ui.available_width() * 0.4).clamp(240.0, 380.0);
    ui.horizontal_top(|ui| {
        ui.allocate_ui_with_layout(
            Vec2::new(left_width, ui.available_height()),
            Layout::top_down(Align::LEFT),
            |ui| {
                egui::ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        for place in &places {
                            let (people, events) = usage.get(&place.id).copied().unwrap_or((0, 0));
                            let is_selected = selected.as_deref() == Some(place.id.as_str());
                            let response = egui::Frame::none()
                                .fill(if is_selected { c.accent_soft } else { c.card })
                                .stroke(Stroke::new(
                                    1.0_f32,
                                    if is_selected { c.accent } else { c.border },
                                ))
                                .rounding(egui::Rounding::same(11.0))
                                .inner_margin(egui::Margin::same(12.0))
                                .show(ui, |ui| {
                                    ui.set_width(ui.available_width());
                                    ui.horizontal(|ui| {
                                        crate::lucide::icon(
                                            ui,
                                            "map-pin",
                                            15.0,
                                            if is_selected { c.accent } else { c.faint },
                                        );
                                        ui.vertical(|ui| {
                                            ui.label(
                                                RichText::new(place.short())
                                                    .size(12.5)
                                                    .family(theme::strong())
                                                    .color(c.text),
                                            );
                                            let detail =
                                                [place.region.clone(), place.country.clone()]
                                                    .into_iter()
                                                    .filter(|s| !s.trim().is_empty())
                                                    .collect::<Vec<_>>()
                                                    .join(", ");
                                            ui.label(
                                                RichText::new(detail).size(10.5).color(c.muted),
                                            );
                                        });
                                        ui.with_layout(
                                            Layout::right_to_left(Align::Center),
                                            |ui| {
                                                ui.label(
                                                    RichText::new(format!(
                                                        "{events} ev · {people} p"
                                                    ))
                                                    .size(9.5)
                                                    .color(c.faint),
                                                );
                                            },
                                        );
                                    });
                                })
                                .response
                                .interact(Sense::click());
                            if response.clicked() {
                                app.place_selected = Some(place.id.clone());
                            }
                            ui.add_space(4.0);
                        }
                    });
            },
        );
        ui.add_space(14.0);
        ui.allocate_ui_with_layout(
            Vec2::new((ui.available_width() - 14.0).max(0.0), 0.0),
            Layout::top_down(Align::LEFT),
            |ui| {
                map(app, ui, c, &places);
                ui.add_space(12.0);
                if let Some(id) = selected {
                    detail(app, ui, c, &id, usage.get(&id).copied().unwrap_or((0, 0)));
                }
            },
        );
    });
}

fn usage_counts(app: &KinoraApp) -> std::collections::HashMap<String, (usize, usize)> {
    let mut map: std::collections::HashMap<String, (usize, usize)> =
        std::collections::HashMap::new();
    for (event, _) in app.project.all_events() {
        if let Some(place) = &event.place {
            map.entry(place.clone()).or_default().1 += 1;
        }
    }
    for person in app.project.people.values() {
        let mut seen = std::collections::HashSet::new();
        for event in &person.events {
            if let Some(place) = &event.place {
                if seen.insert(place.clone()) {
                    map.entry(place.clone()).or_default().0 += 1;
                }
            }
        }
    }
    map
}

fn map(app: &mut KinoraApp, ui: &mut egui::Ui, c: &Colors, places: &[Place]) {
    let width = ui.available_width();
    let height = 290.0_f32.min(width * 0.56).max(200.0);
    let (rect, response) = ui.allocate_exact_size(Vec2::new(width, height), Sense::click());
    let painter = ui.painter().with_clip_rect(rect);
    painter.rect_filled(rect, egui::Rounding::same(14.0), c.panel_alt);
    painter.rect_stroke(
        rect,
        egui::Rounding::same(14.0),
        Stroke::new(1.0_f32, c.border),
    );
    let inner = rect.shrink(18.0);
    for i in 1..6 {
        let x = inner.left() + inner.width() * i as f32 / 6.0;
        painter.vline(x, inner.y_range(), Stroke::new(0.6_f32, c.border));
    }
    for i in 1..4 {
        let y = inner.top() + inner.height() * i as f32 / 4.0;
        painter.hline(inner.x_range(), y, Stroke::new(0.6_f32, c.border));
    }
    painter.text(
        inner.left_top(),
        Align2::LEFT_TOP,
        "GEOGRAPHIC INDEX",
        theme::strong_font(9.0),
        c.faint,
    );
    painter.text(
        inner.right_bottom(),
        Align2::RIGHT_BOTTOM,
        "equirectangular · local coordinates",
        theme::font(9.0),
        c.faint,
    );
    let mut plotted: Vec<(String, egui::Pos2, String)> = Vec::new();
    for place in places {
        if let (Some(lat), Some(lon)) = (place.latitude, place.longitude) {
            let x = inner.left() + ((lon + 180.0) / 360.0) as f32 * inner.width();
            let y = inner.top() + ((90.0 - lat) / 180.0) as f32 * inner.height();
            let pos = egui::pos2(
                x.clamp(inner.left(), inner.right()),
                y.clamp(inner.top(), inner.bottom()),
            );
            let selected = app.place_selected.as_deref() == Some(place.id.as_str());
            painter.circle_filled(
                pos,
                if selected { 7.0 } else { 4.5 },
                if selected { c.gold } else { c.accent },
            );
            painter.circle_stroke(
                pos,
                if selected { 7.0 } else { 4.5 },
                Stroke::new(1.5_f32, c.card),
            );
            if selected {
                painter.text(
                    pos + Vec2::new(10.0, -10.0),
                    Align2::LEFT_BOTTOM,
                    place.short(),
                    theme::strong_font(11.0),
                    c.text,
                );
            }
            plotted.push((place.id.clone(), pos, place.display()));
        }
    }
    if plotted.is_empty() {
        painter.text(
            rect.center(),
            Align2::CENTER_CENTER,
            "Add latitude and longitude to plot places",
            theme::font(11.0),
            c.faint,
        );
    }
    if response.clicked() {
        if let Some(pointer) = ui.input(|i| i.pointer.interact_pos()) {
            for (id, pos, _) in &plotted {
                if pos.distance(pointer) < 14.0 {
                    app.place_selected = Some(id.clone());
                }
            }
        }
    }
    if app.place_selected.is_none() {
        if let Some((id, _, _)) = plotted.first() {
            app.place_selected = Some(id.clone());
        }
    }
    painter.text(
        egui::pos2(rect.right() - 18.0, rect.top() + 18.0),
        Align2::RIGHT_TOP,
        format!("{} pinned", plotted.len()),
        theme::font(9.0),
        c.faint,
    );
}

fn detail(app: &mut KinoraApp, ui: &mut egui::Ui, c: &Colors, id: &str, counts: (usize, usize)) {
    let Some(place) = app.project.places.get(id).cloned() else {
        return;
    };
    let mut edit = false;
    widgets::card(ui, c, |ui| {
        ui.set_width(ui.available_width());
        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                ui.label(
                    RichText::new(place.display())
                        .text_style(egui::TextStyle::Name("Section".into()))
                        .color(c.text),
                );
                ui.label(
                    RichText::new(format!(
                        "{} people · {} events{}",
                        counts.0,
                        counts.1,
                        if place.has_coordinates() {
                            format!(
                                " · {:.3}, {:.3}",
                                place.latitude.unwrap_or(0.0),
                                place.longitude.unwrap_or(0.0)
                            )
                        } else {
                            String::new()
                        }
                    ))
                    .size(10.5)
                    .color(c.muted),
                );
            });
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if widgets::secondary_button(ui, "Edit").clicked() {
                    edit = true;
                }
            });
        });
        if !place.notes.trim().is_empty() {
            ui.add_space(6.0);
            ui.label(RichText::new(&place.notes).size(11.5).color(c.muted));
        }
        ui.add_space(8.0);
        widgets::label(ui, "EVENTS HERE", c);
        let mut events = Vec::new();
        for (event, owner) in app.project.all_events() {
            if event.place.as_deref() != Some(id) {
                continue;
            }
            let who = match &owner {
                EventOwner::Person(person) => app
                    .project
                    .person(person)
                    .map(|p| p.display_name())
                    .unwrap_or_default(),
                EventOwner::Family(family) => app
                    .project
                    .families
                    .get(family)
                    .map(|f| {
                        f.partners
                            .iter()
                            .filter_map(|p| app.project.person(p).map(|x| x.display_name()))
                            .collect::<Vec<_>>()
                            .join(" & ")
                    })
                    .unwrap_or_default(),
            };
            events.push((
                who,
                event.label().to_string(),
                event.date.short(),
                match &owner {
                    EventOwner::Person(p) => Some(p.clone()),
                    _ => None,
                },
            ));
        }
        if events.is_empty() {
            ui.label(
                RichText::new("No events recorded at this place yet.")
                    .size(11.0)
                    .color(c.muted),
            );
        }
        for (who, label, year, person_id) in events.into_iter().take(8) {
            let response = ui
                .horizontal(|ui| {
                    ui.label(
                        RichText::new(year)
                            .size(12.0)
                            .family(theme::serif())
                            .color(c.accent),
                    );
                    ui.label(
                        RichText::new(label)
                            .size(11.5)
                            .family(theme::strong())
                            .color(c.text),
                    );
                    ui.label(RichText::new(who).size(11.0).color(c.muted));
                })
                .response
                .interact(Sense::click());
            if response.clicked() {
                if let Some(person_id) = person_id {
                    app.open_person(person_id, true);
                }
            }
        }
    });
    if edit {
        app.modal = Some(Modal::Place(PlaceForm::from_place(&place)));
    }
    if counts.0 == 0 && counts.1 == 0 {
        let _ = View::Places;
    }
}
