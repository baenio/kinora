use eframe::egui::{self, Align, Layout, RichText, Sense, Stroke, Vec2};
use kinora_core::Person;

use crate::app::{KinoraApp, PeopleFilter, PeopleSort};
use crate::theme::{self, Colors};
use crate::widgets;

pub fn show(app: &mut KinoraApp, ui: &mut egui::Ui, c: &Colors) {
    ui.horizontal(|ui| {
        widgets::page_title(
            ui,
            app.t("nav.people"),
            &format!(
                "{} people across {} families",
                app.project.people.len(),
                app.project.families.len()
            ),
            c,
        );
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if widgets::primary_button_icon(ui, "plus", "Add person").clicked() {
                app.modal = Some(crate::forms::Modal::Person(crate::forms::PersonForm::new()));
            }
            if widgets::secondary_button(ui, "Import").clicked() {
                app.open_dialog();
            }
        });
    });
    ui.add_space(12.0);

    // Toolbar.
    egui::Frame::none()
        .fill(c.card)
        .stroke(Stroke::new(1.0_f32, c.border))
        .rounding(theme::round(12.0))
        .inner_margin(egui::Margin::same(10.0))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                crate::lucide::icon(ui, "search", theme::ICON_MD, c.faint);
                let response = ui.add_sized(
                    [280.0, 28.0],
                    egui::TextEdit::singleline(&mut app.people_search)
                        .hint_text("Filter by name, note, tag or place…")
                        .frame(false),
                );
                if response.changed() {
                    // Search is intentionally transient.
                }
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    egui::ComboBox::from_id_salt("people-sort")
                        .selected_text(
                            RichText::new(format!("Sort: {}", app.people_sort.label())).size(11.5),
                        )
                        .width(150.0)
                        .show_ui(ui, |ui| {
                            for sort in [PeopleSort::Name, PeopleSort::Born, PeopleSort::Recent] {
                                ui.selectable_value(&mut app.people_sort, sort, sort.label());
                            }
                        });
                    for filter in [
                        PeopleFilter::All,
                        PeopleFilter::Living,
                        PeopleFilter::Deceased,
                        PeopleFilter::Private,
                    ] {
                        if widgets::chip(ui, filter.label(), app.people_filter == filter, c)
                            .clicked()
                        {
                            app.people_filter = filter;
                        }
                    }
                });
            });
        });
    ui.add_space(10.0);

    let query = app.people_search.trim().to_lowercase();
    let mut people: Vec<Person> = app
        .project
        .people
        .values()
        .filter(|person| match app.people_filter {
            PeopleFilter::All => true,
            PeopleFilter::Living => person.is_living(),
            PeopleFilter::Deceased => !person.is_living(),
            PeopleFilter::Private => person.private,
        })
        .filter(|person| {
            if query.is_empty() {
                return true;
            }
            let mut hay = format!(
                "{} {} {}",
                person.display_name(),
                person.notes,
                person.tags.join(" ")
            );
            for event in &person.events {
                hay.push(' ');
                hay.push_str(event.label());
                hay.push(' ');
                hay.push_str(&event.description);
                if let Some(place) = event
                    .place
                    .as_deref()
                    .and_then(|id| app.project.places.get(id))
                {
                    hay.push(' ');
                    hay.push_str(&place.display());
                }
            }
            hay.to_lowercase().contains(&query)
        })
        .cloned()
        .collect();
    match app.people_sort {
        PeopleSort::Name => people.sort_by_key(|p| p.index_name().to_lowercase()),
        PeopleSort::Born => people.sort_by_key(|p| {
            (
                p.birth_year().unwrap_or(i32::MAX),
                p.index_name().to_lowercase(),
            )
        }),
        PeopleSort::Recent => people.sort_by(|a, b| b.modified.cmp(&a.modified)),
    }

    ui.horizontal(|ui| {
        ui.label(
            RichText::new(format!(
                "{} {}",
                people.len(),
                if people.len() == 1 {
                    "person"
                } else {
                    "people"
                }
            ))
            .size(11.0)
            .family(theme::strong())
            .color(c.faint),
        );
        if !query.is_empty() {
            widgets::pill(ui, &format!("filter: {query}"), c.accent_soft, c.accent);
        }
    });
    ui.add_space(4.0);

    egui::ScrollArea::vertical()
        .auto_shrink([false, false])
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            if people.is_empty() {
                let clicked = widgets::empty_state(
                    ui,
                    c,
                    "users",
                    "No people match",
                    "Try a different search, or clear the filters.",
                    Some("Add a person"),
                );
                if clicked {
                    app.modal = Some(crate::forms::Modal::Person(crate::forms::PersonForm::new()));
                }
                return;
            }
            egui::Frame::none()
                .fill(c.card)
                .stroke(Stroke::new(1.0_f32, c.border))
                .rounding(theme::round(12.0))
                .inner_margin(egui::Margin::same(6.0))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal(|ui| {
                        ui.add_space(12.0);
                        header_cell(ui, c, "NAME", 260.0);
                        header_cell(ui, c, "LIFESPAN", 90.0);
                        header_cell(ui, c, "BORN", 180.0);
                        header_cell(ui, c, "FAMILY", 160.0);
                    });
                    ui.add_space(2.0);
                    for person in &people {
                        let birth_place = person
                            .birth()
                            .and_then(|e| e.place.as_deref())
                            .and_then(|id| app.project.places.get(id))
                            .map(|p| p.short().to_string())
                            .unwrap_or_else(|| "—".to_string());
                        let partners = app.project.partners(&person.id);
                        let children = app.project.children(&person.id);
                        let family = if !partners.is_empty() {
                            let name = partners
                                .first()
                                .and_then(|id| app.project.person(id))
                                .map(|p| p.display_name())
                                .unwrap_or_default();
                            if children.is_empty() {
                                format!("m. {name}")
                            } else {
                                format!("m. {name} · {} ch.", children.len())
                            }
                        } else if !children.is_empty() {
                            format!("{} children", children.len())
                        } else if !app.project.parents(&person.id).is_empty() {
                            "with parents".to_string()
                        } else {
                            "—".to_string()
                        };
                        let id = person.id.clone();
                        let name = person.display_name();
                        let initials = person.initials();
                        let life = person.lifespan();
                        let sex = person.sex;
                        let tags = person.tags.clone();
                        let is_home = app.home_id().as_deref() == Some(person.id.as_str());
                        let (row, _) =
                            widgets::interactive_row(ui, c, 54.0, ("person-row", &id), |ui| {
                                ui.allocate_ui_with_layout(
                                    Vec2::new(260.0, 40.0),
                                    Layout::left_to_right(Align::Center),
                                    |ui| {
                                        widgets::avatar(ui, &initials, 34.0, &id, c);
                                        ui.add_space(4.0);
                                        ui.vertical(|ui| {
                                            ui.horizontal(|ui| {
                                                ui.add_sized(
                                                    [170.0, 16.0],
                                                    egui::Label::new(
                                                        RichText::new(&name)
                                                            .size(13.0)
                                                            .family(theme::strong())
                                                            .color(c.text),
                                                    )
                                                    .truncate(),
                                                );
                                                if is_home {
                                                    crate::lucide::icon(
                                                        ui,
                                                        "house",
                                                        theme::ICON_XS,
                                                        c.accent,
                                                    );
                                                }
                                            });
                                            if !tags.is_empty() {
                                                ui.label(
                                                    RichText::new(tags.join(" · "))
                                                        .size(10.0)
                                                        .color(c.faint),
                                                );
                                            } else {
                                                ui.label(
                                                    RichText::new(format!(
                                                        "{} · {}",
                                                        sex.label(),
                                                        if person_is_living(&person.id, app) {
                                                            "living"
                                                        } else {
                                                            "deceased"
                                                        }
                                                    ))
                                                    .size(10.0)
                                                    .color(c.muted),
                                                );
                                            }
                                        });
                                    },
                                );
                                ui.allocate_ui_with_layout(
                                    Vec2::new(90.0, 20.0),
                                    Layout::left_to_right(Align::Center),
                                    |ui| {
                                        ui.label(
                                            RichText::new(if life.is_empty() {
                                                "—".to_string()
                                            } else {
                                                life.clone()
                                            })
                                            .size(11.5)
                                            .color(c.muted),
                                        );
                                    },
                                );
                                ui.allocate_ui_with_layout(
                                    Vec2::new(180.0, 20.0),
                                    Layout::left_to_right(Align::Center),
                                    |ui| {
                                        ui.add_sized(
                                            [170.0, 16.0],
                                            egui::Label::new(
                                                RichText::new(birth_place)
                                                    .size(11.0)
                                                    .color(c.muted),
                                            )
                                            .truncate(),
                                        );
                                    },
                                );
                                ui.allocate_ui_with_layout(
                                    Vec2::new(160.0, 20.0),
                                    Layout::left_to_right(Align::Center),
                                    |ui| {
                                        ui.painter().text(
                                            egui::pos2(ui.cursor().left(), ui.cursor().top() + 4.0),
                                            egui::Align2::LEFT_TOP,
                                            family,
                                            theme::font(10.5),
                                            c.faint,
                                        );
                                    },
                                );
                                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                    crate::lucide::icon(ui, "chevron-right", 16.0, c.faint);
                                });
                            });
                        if row.clicked() {
                            app.open_person(id, true);
                        }
                    }
                });
            ui.add_space(12.0);
            ui.label(
                RichText::new("Tip: press Ctrl K to jump to anyone, or Ctrl N to add a person.")
                    .size(10.5)
                    .color(c.faint),
            );
        });
}

fn person_is_living(id: &str, app: &KinoraApp) -> bool {
    app.project
        .person(id)
        .map(|p| p.is_living())
        .unwrap_or(false)
}

fn header_cell(ui: &mut egui::Ui, c: &Colors, text: &str, width: f32) {
    ui.allocate_ui_with_layout(
        Vec2::new(width, 20.0),
        Layout::left_to_right(Align::Center),
        |ui| {
            ui.label(
                RichText::new(text)
                    .size(9.5)
                    .family(theme::strong())
                    .color(c.faint),
            );
        },
    );
}

pub fn _unused(_: &mut egui::Ui) {
    let _ = Sense::click();
}
