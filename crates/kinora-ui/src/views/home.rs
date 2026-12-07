use eframe::egui::{
    self, Align, Align2, Frame, Layout, Margin, RichText, Rounding, Sense, Stroke, Vec2,
};
use kinora_core::{EventKind, Project, TaskStatus};

use crate::app::{KinoraApp, View};
use crate::theme::{self, Colors};
use crate::widgets;

pub fn show(app: &mut KinoraApp, ui: &mut egui::Ui, c: &Colors) {
    let width = ui.available_width();
    let mut area = egui::ScrollArea::vertical()
        .max_width(width)
        .auto_shrink([false, false]);
    if app.reset_scroll {
        area = area.vertical_scroll_offset(0.0);
    }
    area.show(ui, |ui| {
        ui.set_max_width(width);
        ui.set_width(width);
        ui.set_clip_rect(ui.max_rect());
        if app.project.people.is_empty() || onboarding(&app.project) {
            onboarding_view(app, ui, c);
            return;
        }
        hero(app, ui, c);
        ui.add_space(16.0);
        at_a_glance(app, ui, c);
        ui.add_space(16.0);
        recent_people(app, ui, c);
        ui.add_space(16.0);
        lower_grid(app, ui, c);
    });
    app.reset_scroll = false;
}

fn onboarding(project: &Project) -> bool {
    project.people.len() <= 1
        && project
            .people
            .values()
            .all(|p| p.display_name() == "(unnamed person)" && p.events.is_empty())
}

fn onboarding_view(app: &mut KinoraApp, ui: &mut egui::Ui, c: &Colors) {
    let response = Frame::none()
        .fill(c.card)
        .stroke(Stroke::new(1.0_f32, c.border))
        .rounding(Rounding::same(18.0))
        .inner_margin(Margin::same(34.0))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.vertical_centered(|ui| {
                let (rect, _) = ui.allocate_exact_size(Vec2::splat(84.0), Sense::hover());
                app.brand.paint_icon(ui.painter(), rect);
                ui.add_space(14.0);
                ui.label(
                    RichText::new("Start your family story")
                        .text_style(egui::TextStyle::Name("Display".into()))
                        .color(c.text),
                );
                ui.add_space(6.0);
                ui.label(
                    RichText::new(
                        "Everything stays on your machine. Bring a GEDCOM file, or begin with one person and grow the tree at your own pace.",
                    )
                    .size(13.5)
                    .color(c.muted),
                );
                ui.add_space(18.0);
                ui.horizontal(|ui| {
                    ui.add_space((ui.available_width() - 380.0).max(0.0) / 2.0);
                    if widgets::primary_button_icon(ui, "plus", "Add the first person").clicked() {
                        app.modal = Some(crate::forms::Modal::Person(
                            crate::forms::PersonForm::new(),
                        ));
                    }
                    if widgets::secondary_button(ui, "Import GEDCOM").clicked() {
                        app.open_dialog();
                    }
                    if widgets::ghost_button(ui, "Load sample tree").clicked() {
                        app.new_project("The Lindqvist Family", true);
                    }
                });
                ui.add_space(26.0);
                ui.horizontal(|ui| {
                    for (title, body, icon) in [
                        ("Local-first", "Your project is a plain .kin file. No account, no sync.", "house"),
                        ("GEDCOM native", "Import and export 5.5.1 and 7.0.18 at any time.", "refresh-cw"),
                        ("Agent-ready", "CLI, JSON-RPC and MCP server ship in the same repo.", "command"),
                    ] {
                        Frame::none()
                            .fill(c.panel_alt)
                            .rounding(Rounding::same(12.0))
                            .inner_margin(Margin::same(14.0))
                            .show(ui, |ui| {
                                ui.set_width(180.0);
                                crate::lucide::icon(ui, icon, 18.0, c.accent);
                                ui.label(
                                    RichText::new(title)
                                        .size(13.0)
                                        .family(theme::strong())
                                        .color(c.text),
                                );
                                ui.label(RichText::new(body).size(11.0).color(c.muted));
                            });
                    }
                });
            });
        });
    let _ = response;
}

fn hero(app: &mut KinoraApp, ui: &mut egui::Ui, c: &Colors) {
    let home = app
        .project
        .home_person()
        .map(|p| (p.display_name(), p.lifespan(), p.initials(), p.id.clone()));
    let mut open_home = false;
    let mut open_charts = false;
    let mut add_person = false;

    let (fill, ink, sub, primary_fill, primary_ink) = if c.dark {
        (c.panel_alt, c.text, c.muted, c.accent, c.on_accent)
    } else {
        (c.accent, c.on_accent, c.on_accent, c.card, c.accent)
    };

    Frame::none()
        .fill(fill)
        .stroke(if c.dark {
            Stroke::new(1.0_f32, c.border_strong)
        } else {
            Stroke::NONE
        })
        .rounding(Rounding::same(18.0))
        .inner_margin(Margin::same(22.0))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal_top(|ui| {
                let tree_width = 222.0;
                let left_width = (ui.available_width() - tree_width - 18.0).max(320.0);
                ui.allocate_ui_with_layout(
                    Vec2::new(left_width, 0.0),
                    Layout::top_down(Align::LEFT),
                    |ui| {
                        ui.label(
                            RichText::new(app.t("home.your_family").to_uppercase())
                                .size(9.5)
                                .family(theme::strong())
                                .color(ink),
                        );
                        ui.add_space(2.0);
                        let title_size = if app.project.meta.title.chars().count() > 28 {
                            32.0
                        } else {
                            37.0
                        };
                        ui.add(
                            egui::Label::new(
                                RichText::new(&app.project.meta.title)
                                    .size(title_size)
                                    .family(theme::serif())
                                    .color(ink),
                            )
                            .wrap(),
                        );
                        if !app.project.meta.subtitle.is_empty() {
                            ui.label(
                                RichText::new(&app.project.meta.subtitle)
                                    .size(12.5)
                                    .color(sub),
                            );
                        }
                        ui.add_space(16.0);
                        ui.add_space(14.0);
                        ui.horizontal_wrapped(|ui| {
                            if hero_button(
                                ui,
                                primary_fill,
                                primary_ink,
                                app.t("home.open_home"),
                                true,
                            )
                            .clicked()
                            {
                                open_home = true;
                            }
                            if hero_button(ui, ink, ink, app.t("home.view_pedigree"), false)
                                .clicked()
                            {
                                open_charts = true;
                            }
                            if hero_button(ui, ink, ink, app.t("home.add_person"), false).clicked()
                            {
                                add_person = true;
                            }
                        });
                    },
                );
                ui.add_space(10.0);
                ui.allocate_ui_with_layout(
                    Vec2::new(tree_width, 0.0),
                    Layout::top_down(Align::RIGHT),
                    |ui| paint_hero_tree(ui, c, fill, ink, &app.project),
                );
            });
        });
    ui.add_space(10.0);
    if let Some((name, life, initials, id)) = home {
        ui.horizontal(|ui| {
            ui.label(
                RichText::new(app.t("home.home_person"))
                    .size(10.5)
                    .family(theme::strong())
                    .color(c.faint),
            );
            widgets::avatar(ui, &initials, 22.0, &id, c);
            let response = ui.add(
                egui::Label::new(
                    RichText::new(format!("{name} {life}"))
                        .size(12.0)
                        .color(c.text),
                )
                .sense(Sense::click()),
            );
            if response.clicked() {
                app.open_person(id, true);
            }
        });
    }
    if open_home {
        if let Some(id) = app.home_id() {
            app.open_person(id, true);
        }
    }
    if open_charts {
        app.view = View::Charts;
    }
    if add_person {
        app.modal = Some(crate::forms::Modal::Person(crate::forms::PersonForm::new()));
    }
}

fn hero_button(
    ui: &mut egui::Ui,
    ink: egui::Color32,
    text_color: egui::Color32,
    text: &str,
    primary: bool,
) -> egui::Response {
    let (fill, stroke) = if primary {
        (ink, Stroke::NONE)
    } else {
        (egui::Color32::TRANSPARENT, Stroke::new(1.0_f32, ink))
    };
    ui.add(
        egui::Button::new(
            RichText::new(text)
                .size(12.0)
                .family(theme::strong())
                .color(text_color),
        )
        .fill(fill)
        .stroke(stroke)
        .rounding(Rounding::same(9.0))
        .min_size(Vec2::new(0.0, 32.0)),
    )
}

fn paint_hero_tree(
    ui: &mut egui::Ui,
    _c: &Colors,
    fill: egui::Color32,
    ink: egui::Color32,
    project: &Project,
) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(210.0, 150.0), Sense::hover());
    let painter = ui.painter();
    let soft = egui::Color32::from_rgba_unmultiplied(ink.r(), ink.g(), ink.b(), 55);
    let node_ink = ink;
    let node_text = fill;
    let Some(home) = project.home_person() else {
        return;
    };
    let root = egui::pos2(rect.center().x, rect.bottom() - 30.0);
    let parent_y = rect.top() + 32.0;
    let parents = project.parents(&home.id);
    let children = project.children(&home.id);
    let nodes: Vec<(&str, String, egui::Pos2)> = {
        let mut nodes = vec![(home.id.as_str(), home.initials(), root)];
        if let Some(p) = parents.first() {
            nodes.push((
                p.as_str(),
                project.person(p).map(|x| x.initials()).unwrap_or_default(),
                egui::pos2(rect.left() + 34.0, parent_y),
            ));
        }
        if let Some(p) = parents.get(1) {
            nodes.push((
                p.as_str(),
                project.person(p).map(|x| x.initials()).unwrap_or_default(),
                egui::pos2(rect.right() - 34.0, parent_y),
            ));
        }
        if let Some(child) = children.first() {
            nodes.push((
                child.as_str(),
                project
                    .person(child)
                    .map(|x| x.initials())
                    .unwrap_or_default(),
                egui::pos2(rect.left() + 34.0, rect.bottom() - 30.0),
            ));
        }
        nodes
    };
    for (id, _, pos) in nodes.iter().skip(1) {
        let _ = id;
        painter.line_segment([root, *pos], Stroke::new(1.2_f32, soft));
    }
    for (id, initials, pos) in &nodes {
        let radius = if *id == home.id { 20.0 } else { 15.0 };
        painter.circle_filled(*pos, radius, node_ink);
        painter.text(
            *pos,
            Align2::CENTER_CENTER,
            initials,
            theme::strong_font(if *id == home.id { 10.0 } else { 8.5 }),
            node_text,
        );
    }
    painter.text(
        egui::pos2(rect.left() + 4.0, rect.top() + 4.0),
        Align2::LEFT_TOP,
        format!(
            "{} branches",
            project.children(&home.id).len() + project.parents(&home.id).len()
        ),
        theme::font(9.0),
        soft,
    );
}

fn at_a_glance(app: &mut KinoraApp, ui: &mut egui::Ui, c: &Colors) {
    let stats = app.project.stats();
    ui.horizontal(|ui| {
        ui.label(
            RichText::new(app.t("home.glance"))
                .text_style(egui::TextStyle::Name("Section".into()))
                .color(c.text),
        );
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.add_space(8.0);
            if widgets::ghost_button(ui, app.t("home.statistics")).clicked() {
                app.view = View::Statistics;
            }
        });
    });
    ui.add_space(6.0);
    let cards = [
        (
            app.t("home.people"),
            stats.people.to_string(),
            format!("{} {}", stats.living, app.t("home.living")),
        ),
        (
            app.t("home.generations"),
            stats.generations.to_string(),
            app.t("home.depth").to_string(),
        ),
        (
            app.t("home.places"),
            stats.places.to_string(),
            format!("{} {}", stats.countries.len(), app.t("home.countries")),
        ),
        (
            app.t("home.sources"),
            stats.sources.to_string(),
            format!("{} {}", stats.sourced_people, app.t("home.cited")),
        ),
        (
            app.t("home.completeness"),
            format!("{}%", stats.completeness),
            app.t("home.fields").to_string(),
        ),
    ];
    ui.horizontal(|ui| {
        let width = (ui.available_width() - 4.0 * 8.0) / 5.0;
        for (label, value, hint) in cards {
            ui.allocate_ui_with_layout(
                Vec2::new(width, 84.0),
                Layout::top_down(Align::LEFT),
                |ui| {
                    widgets::stat_card(ui, c, label, &value, &hint);
                },
            );
        }
    });
}

fn recent_people(app: &mut KinoraApp, ui: &mut egui::Ui, c: &Colors) {
    let recent = app
        .project
        .people_recent(4)
        .into_iter()
        .map(|p| {
            (
                p.id.clone(),
                p.display_name(),
                p.initials(),
                p.lifespan(),
                p.sex,
                p.tags.first().cloned().unwrap_or_default(),
            )
        })
        .collect::<Vec<_>>();
    ui.horizontal(|ui| {
        ui.label(
            RichText::new(app.t("home.recent"))
                .text_style(egui::TextStyle::Name("Section".into()))
                .color(c.text),
        );
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.add_space(8.0);
            if widgets::ghost_button(ui, app.t("home.all_people")).clicked() {
                app.view = View::People;
            }
        });
    });
    ui.add_space(6.0);
    let gap = ui.spacing().item_spacing.x;
    let width = ((ui.available_width() - gap * 3.0) / 4.0).max(140.0);
    ui.horizontal_top(|ui| {
        for (id, name, initials, life, sex, tag) in &recent {
            let id = id.clone();
            let response = ui
                .allocate_ui_with_layout(
                    Vec2::new(width, 0.0),
                    Layout::top_down(Align::LEFT),
                    |ui| {
                        Frame::none()
                            .fill(c.card)
                            .stroke(Stroke::new(1.0_f32, c.border))
                            .rounding(Rounding::same(12.0))
                            .inner_margin(Margin::same(13.0))
                            .show(ui, |ui| {
                                ui.set_width(width - 26.0);
                                ui.horizontal(|ui| {
                                    widgets::avatar(ui, initials, 38.0, &id, c);
                                    ui.vertical(|ui| {
                                        ui.add_sized(
                                            [ui.available_width() - 4.0, 16.0],
                                            egui::Label::new(
                                                RichText::new(name)
                                                    .size(12.5)
                                                    .family(theme::strong())
                                                    .color(c.text),
                                            )
                                            .truncate(),
                                        );
                                        ui.label(
                                            RichText::new(if life.is_empty() {
                                                sex.label().to_string()
                                            } else {
                                                life.clone()
                                            })
                                            .size(10.5)
                                            .color(c.muted),
                                        );
                                    });
                                });
                                if !tag.is_empty() {
                                    ui.add_space(4.0);
                                    widgets::pill(ui, tag, c.panel_alt, c.muted);
                                }
                            })
                    },
                )
                .response;
            let response = ui.interact(
                response.rect,
                egui::Id::new(("recent", &id)),
                Sense::click(),
            );
            if response.clicked() {
                app.open_person(id.clone(), true);
            }
        }
    });
}

fn lower_grid(app: &mut KinoraApp, ui: &mut egui::Ui, c: &Colors) {
    let halfway = ui.available_width() * 0.52;
    ui.horizontal_top(|ui| {
        ui.allocate_ui_with_layout(
            Vec2::new(halfway, 0.0),
            Layout::top_down(Align::LEFT),
            |ui| research_queue(app, ui, c),
        );
        ui.add_space(16.0);
        ui.allocate_ui_with_layout(
            Vec2::new((ui.available_width() - 16.0).max(0.0), 0.0),
            Layout::top_down(Align::LEFT),
            |ui| on_this_day(app, ui, c),
        );
    });
}

fn research_queue(app: &mut KinoraApp, ui: &mut egui::Ui, c: &Colors) {
    ui.horizontal(|ui| {
        ui.label(
            RichText::new(app.t("home.research"))
                .text_style(egui::TextStyle::Name("Section".into()))
                .color(c.text),
        );
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.add_space(8.0);
            if widgets::ghost_button(ui, app.t("home.open")).clicked() {
                app.view = View::Research;
            }
        });
    });
    ui.add_space(4.0);
    let mut tasks: Vec<_> = app
        .project
        .research
        .iter()
        .filter(|t| t.status != TaskStatus::Done)
        .collect();
    tasks.sort_by_key(|t| (t.priority, t.title.clone()));
    let tasks = tasks
        .into_iter()
        .take(4)
        .map(|t| {
            (
                t.id.clone(),
                t.title.clone(),
                t.status,
                t.person.clone(),
                t.priority,
            )
        })
        .collect::<Vec<_>>();
    widgets::card(ui, c, |ui| {
        ui.set_width(ui.available_width());
        if tasks.is_empty() {
            ui.label(
                RichText::new("No open questions. Enjoy the quiet.")
                    .size(12.0)
                    .color(c.muted),
            );
            return;
        }
        for (id, title, status, person, priority) in tasks {
            let (status_color, status_text) = status_style(status, c);
            let response = ui
                .horizontal(|ui| {
                    crate::lucide::icon(
                        ui,
                        if priority == 1 {
                            "circle-dot"
                        } else {
                            "circle"
                        },
                        11.0,
                        if priority == 1 { c.danger } else { c.faint },
                    );
                    ui.vertical(|ui| {
                        ui.label(
                            RichText::new(title)
                                .size(12.5)
                                .family(theme::strong())
                                .color(c.text),
                        );
                        ui.horizontal(|ui| {
                            widgets::pill(ui, status.label(), status_color, c.text);
                            if let Some(person) = person {
                                if let Some(p) = app.project.person(&person) {
                                    ui.label(
                                        RichText::new(p.display_name()).size(10.5).color(c.muted),
                                    );
                                }
                            }
                        });
                    });
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.add_space(8.0);
                        ui.label(RichText::new(status_text).size(9.5).color(c.faint));
                    });
                })
                .response;
            let response = response.interact(Sense::click());
            if response.clicked() {
                let _ = id;
                app.view = View::Research;
            }
            ui.add_space(2.0);
        }
    });
}

fn status_style(status: TaskStatus, c: &Colors) -> (egui::Color32, &'static str) {
    match status {
        TaskStatus::Open => (c.panel_alt, "open"),
        TaskStatus::InProgress => (c.accent_soft, "in progress"),
        TaskStatus::Blocked => (
            egui::Color32::from_rgba_unmultiplied(c.danger.r(), c.danger.g(), c.danger.b(), 35),
            "blocked",
        ),
        TaskStatus::Done => (c.panel_alt, "done"),
    }
}

fn on_this_day(app: &mut KinoraApp, ui: &mut egui::Ui, c: &Colors) {
    let (today_year, today_month, today_day) = kinora_core::today();
    let _ = today_year;
    let mut events = Vec::new();
    for (event, owner) in app.project.all_events() {
        if event.date.month == Some(today_month) && event.date.day == Some(today_day) {
            let (person_name, person_id) = match &owner {
                kinora_core::EventOwner::Person(id) => (
                    app.project
                        .person(id)
                        .map(|p| p.display_name())
                        .unwrap_or_default(),
                    Some(id.clone()),
                ),
                kinora_core::EventOwner::Family(id) => (
                    app.project
                        .families
                        .get(id)
                        .map(|f| {
                            f.partners
                                .iter()
                                .filter_map(|p| app.project.person(p).map(|x| x.display_name()))
                                .collect::<Vec<_>>()
                                .join(" & ")
                        })
                        .unwrap_or_default(),
                    None,
                ),
            };
            events.push((
                person_name,
                person_id,
                event.label().to_string(),
                event.date.year.unwrap_or(today_year),
            ));
        }
    }
    ui.horizontal(|ui| {
        ui.label(
            RichText::new(app.t("home.on_this_day"))
                .text_style(egui::TextStyle::Name("Section".into()))
                .color(c.text),
        );
        widgets::pill(
            ui,
            &format!(
                "{} {}",
                today_day,
                kinora_core::date::month_name(today_month)
            ),
            c.panel_alt,
            c.muted,
        );
    });
    ui.add_space(4.0);
    widgets::card(ui, c, |ui| {
        ui.set_width(ui.available_width());
        if events.is_empty() {
            widgets::empty_state(
                ui,
                c,
                "sun",
                "A quiet day",
                "No births, marriages or deaths are recorded for today's date.",
                None,
            );
            return;
        }
        for (name, id, label, year) in events.into_iter().take(4) {
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(year.to_string())
                        .size(17.0)
                        .family(theme::serif())
                        .color(c.accent),
                );
                ui.vertical(|ui| {
                    let response = ui.add(
                        egui::Label::new(
                            RichText::new(name)
                                .size(12.0)
                                .family(theme::strong())
                                .color(c.text),
                        )
                        .sense(Sense::click()),
                    );
                    if response.clicked() {
                        if let Some(id) = &id {
                            let id = id.clone();
                            app.open_person(id, true);
                        }
                    }
                    ui.label(RichText::new(label).size(10.5).color(c.muted));
                });
            });
            ui.add_space(2.0);
        }
        let _ = EventKind::Birth;
    });
}
