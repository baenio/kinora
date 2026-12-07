use eframe::egui::{self, Align, Layout, RichText, Sense, Stroke, Vec2};
use kinora_core::{ResearchTask, TaskStatus};

use crate::app::KinoraApp;
use crate::forms::{Modal, TaskForm};
use crate::theme::{self, Colors};
use crate::widgets;

pub fn show(app: &mut KinoraApp, ui: &mut egui::Ui, c: &Colors) {
    let counts = app.task_counts();
    ui.horizontal(|ui| {
        widgets::page_title(
            ui,
            app.t("nav.research"),
            "Open questions, proof tasks and the trail of what to look for next.",
            c,
        );
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if widgets::primary_button_icon(ui, "plus", "Add task").clicked() {
                app.modal = Some(Modal::Task(TaskForm::new(app.selected.clone())));
            }
        });
    });
    ui.add_space(8.0);
    ui.horizontal(|ui| {
        for (label, count) in [
            ("Open", counts[0]),
            ("In progress", counts[1]),
            ("Blocked", counts[2]),
            ("Done", counts[3]),
        ] {
            widgets::pill(ui, &format!("{label} {count}"), c.panel_alt, c.muted);
        }
    });
    ui.add_space(10.0);

    if app.project.research.is_empty() {
        if widgets::empty_state(
            ui,
            c,
            "notebook-pen",
            "No research tasks",
            "Write down the next question — a missing parent, an unread record, a date that does not fit.",
            Some("Add the first task"),
        ) {
            app.modal = Some(Modal::Task(TaskForm::new(app.selected.clone())));
        }
        return;
    }

    let tasks = app.project.research.clone();
    let columns = [
        (TaskStatus::Open, "Open", c.panel_alt),
        (TaskStatus::InProgress, "In progress", c.accent_soft),
        (
            TaskStatus::Blocked,
            "Blocked",
            egui::Color32::from_rgba_unmultiplied(c.danger.r(), c.danger.g(), c.danger.b(), 28),
        ),
        (TaskStatus::Done, "Done", c.panel_alt),
    ];
    egui::ScrollArea::horizontal()
        .id_salt("research-board")
        .auto_shrink([false, false])
        .show(ui, |ui| {
            ui.horizontal_top(|ui| {
                for (status, label, tint) in columns {
                    let items: Vec<&ResearchTask> =
                        tasks.iter().filter(|t| t.status == status).collect();
                    let width = (ui.available_width() / 4.0 - 10.0).max(210.0);
                    ui.allocate_ui_with_layout(
                        Vec2::new(width, ui.available_height()),
                        Layout::top_down(Align::LEFT),
                        |ui| {
                            ui.horizontal(|ui| {
                                ui.label(
                                    RichText::new(label)
                                        .size(12.0)
                                        .family(theme::strong())
                                        .color(c.text),
                                );
                                widgets::pill(ui, &items.len().to_string(), tint, c.muted);
                                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                    if widgets::icon_button(ui, "plus", "Add task").clicked() {
                                        app.modal =
                                            Some(Modal::Task(TaskForm::new(app.selected.clone())));
                                    }
                                });
                            });
                            ui.add_space(4.0);
                            for task in items {
                                task_card(app, ui, c, task);
                                ui.add_space(6.0);
                            }
                        },
                    );
                    ui.add_space(8.0);
                }
            });
        });
}

fn task_card(app: &mut KinoraApp, ui: &mut egui::Ui, c: &Colors, task: &ResearchTask) {
    let mut edit = false;
    let mut advance: Option<TaskStatus> = None;
    let person = task
        .person
        .as_ref()
        .and_then(|id| app.project.person(id))
        .map(|p| (p.display_name(), p.id.clone()));
    let next = match task.status {
        TaskStatus::Open => TaskStatus::InProgress,
        TaskStatus::InProgress => TaskStatus::Done,
        TaskStatus::Blocked => TaskStatus::Open,
        TaskStatus::Done => TaskStatus::Open,
    };
    let response = egui::Frame::none()
        .fill(c.card)
        .stroke(Stroke::new(1.0_f32, c.border))
        .rounding(theme::round(11.0))
        .inner_margin(egui::Margin::same(12.0))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal_top(|ui| {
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
                ui.vertical(|ui| {
                    ui.add_sized(
                        [ui.available_width() - 4.0, 32.0],
                        egui::Label::new(
                            RichText::new(&task.title)
                                .size(12.5)
                                .family(theme::strong())
                                .color(c.text),
                        )
                        .wrap(),
                    );
                    if !task.detail.trim().is_empty() {
                        let snippet: String = task.detail.chars().take(110).collect();
                        ui.label(RichText::new(snippet).size(10.5).color(c.muted));
                    }
                    ui.add_space(4.0);
                    if let Some((name, _)) = &person {
                        let response = ui
                            .horizontal(|ui| {
                                crate::lucide::icon(ui, "user-round", theme::ICON_XS, c.accent);
                                ui.label(RichText::new(name).size(10.0).color(c.accent));
                            })
                            .response
                            .interact(Sense::click());
                        if response.clicked() {
                            if let Some((_, id)) = &person {
                                let id = id.clone();
                                app.open_person(id, true);
                            }
                        }
                    }
                    if !task.due.is_empty() {
                        ui.label(
                            RichText::new(format!("due {}", task.due))
                                .size(9.5)
                                .color(c.faint),
                        );
                    }
                });
            });
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                if widgets::ghost_button(ui, "Edit").clicked() {
                    edit = true;
                }
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if widgets::chip_with_icon(ui, "arrow-right", next.label(), false, c).clicked()
                    {
                        advance = Some(next);
                    }
                });
            });
        })
        .response;
    let response = response.interact(Sense::click());
    if response.double_clicked() {
        edit = true;
    }
    if edit {
        app.modal = Some(Modal::Task(TaskForm::from_task(task)));
    }
    if let Some(next) = advance {
        let task_id = task.id.clone();
        app.mutate(|project| {
            if let Some(task) = project.research.iter_mut().find(|t| t.id == task_id) {
                task.status = next;
            }
        });
    }
}
