use eframe::egui::{self, Align, Layout, RichText, Sense, Stroke, Vec2};
use kinora_core::{Media, MediaKind};

use crate::app::KinoraApp;
use crate::forms::{MediaForm, Modal};
use crate::theme::{self, Colors};
use crate::widgets;

pub fn show(app: &mut KinoraApp, ui: &mut egui::Ui, c: &Colors) {
    let mut media: Vec<Media> = app.project.media.values().cloned().collect();
    media.sort_by_key(|m| m.title.to_lowercase());
    let selected = app
        .media_selected
        .clone()
        .filter(|id| app.project.media.contains_key(id))
        .or_else(|| media.first().map(|m| m.id.clone()));

    ui.horizontal(|ui| {
        widgets::page_title(
            ui,
            app.t("nav.media"),
            "Photos, documents, audio and video kept beside your tree — never uploaded.",
            c,
        );
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if widgets::primary_button_icon(ui, "plus", "Add media").clicked() {
                let people = app.selected.clone().into_iter().collect();
                app.modal = Some(Modal::Media(MediaForm {
                    people,
                    ..Default::default()
                }));
            }
        });
    });
    ui.add_space(8.0);
    ui.horizontal(|ui| {
        let mut counts = std::collections::HashMap::new();
        for item in &media {
            *counts.entry(item.kind).or_insert(0usize) += 1;
        }
        widgets::chip(ui, &format!("All ({})", media.len()), true, c);
        for kind in MediaKind::ALL {
            let count = counts.get(&kind).copied().unwrap_or(0);
            if count > 0 {
                widgets::chip(ui, &format!("{} {}", kind.label(), count), false, c);
            }
        }
    });
    ui.add_space(10.0);

    if media.is_empty() {
        if widgets::empty_state(
            ui,
            c,
            "image",
            "No media yet",
            "Link a photo, scan, letter or recording. Kinora only stores the reference.",
            Some("Add the first item"),
        ) {
            app.modal = Some(Modal::Media(MediaForm::default()));
        }
        return;
    }

    egui::ScrollArea::vertical()
        .auto_shrink([false, false])
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            let chunks = media.chunks(3);
            for chunk in chunks {
                ui.columns(3, |cols| {
                    for (index, item) in chunk.iter().enumerate() {
                        let is_selected = selected.as_deref() == Some(item.id.as_str());
                        let col = &mut cols[index];
                        let response = col
                            .allocate_ui_with_layout(
                                Vec2::new(col.available_width(), 176.0),
                                Layout::top_down(Align::LEFT),
                                |ui| {
                                    egui::Frame::none()
                                        .fill(theme::identity_color(&item.id, c))
                                        .stroke(Stroke::new(
                                            if is_selected { 2.0_f32 } else { 1.0_f32 },
                                            if is_selected { c.gold } else { c.border },
                                        ))
                                        .rounding(egui::Rounding::same(12.0))
                                        .inner_margin(egui::Margin::same(14.0))
                                        .show(ui, |ui| {
                                            ui.set_width(ui.available_width());
                                            let (icon_rect, _) = ui.allocate_exact_size(
                                                Vec2::splat(30.0),
                                                Sense::hover(),
                                            );
                                            crate::lucide::paint(
                                                ui.painter(),
                                                icon_rect,
                                                crate::lucide::media_icon(item.kind),
                                                c.card,
                                            );
                                            ui.add_space(22.0);
                                            ui.label(
                                                RichText::new(item.display())
                                                    .size(13.0)
                                                    .family(theme::strong())
                                                    .color(c.card),
                                            );
                                            ui.label(
                                                RichText::new(format!(
                                                    "{} · {} linked",
                                                    item.kind.label(),
                                                    item.people.len()
                                                ))
                                                .size(10.0)
                                                .color(c.card),
                                            );
                                        });
                                },
                            )
                            .response
                            .interact(Sense::click());
                        if response.clicked() {
                            app.media_selected = Some(item.id.clone());
                        }
                    }
                });
                ui.add_space(8.0);
            }
            ui.add_space(12.0);
            if let Some(id) = selected {
                detail(app, ui, c, &id);
            }
            ui.add_space(20.0);
        });
}

fn detail(app: &mut KinoraApp, ui: &mut egui::Ui, c: &Colors, id: &str) {
    let Some(media) = app.project.media.get(id).cloned() else {
        return;
    };
    let mut edit = false;
    widgets::card(ui, c, |ui| {
        ui.set_width(ui.available_width());
        ui.horizontal_top(|ui| {
            let (rect, _) = ui.allocate_exact_size(Vec2::splat(64.0), Sense::hover());
            ui.painter().rect_filled(
                rect,
                egui::Rounding::same(12.0),
                theme::identity_color(&media.id, c),
            );
            crate::lucide::paint(
                ui.painter(),
                rect.shrink(18.0),
                crate::lucide::media_icon(media.kind),
                c.card,
            );
            ui.add_space(6.0);
            ui.vertical(|ui| {
                ui.label(
                    RichText::new(media.display())
                        .text_style(egui::TextStyle::Name("Section".into()))
                        .color(c.text),
                );
                ui.label(
                    RichText::new(format!(
                        "{} · {}",
                        media.kind.label(),
                        if media.path.trim().is_empty() {
                            "reference only".to_string()
                        } else {
                            media.path.clone()
                        }
                    ))
                    .size(10.5)
                    .color(c.muted),
                );
                if !media.caption.trim().is_empty() {
                    ui.label(RichText::new(&media.caption).size(11.5).color(c.muted));
                }
                if !media.tags.is_empty() {
                    ui.horizontal_wrapped(|ui| {
                        for tag in &media.tags {
                            widgets::pill(ui, tag, c.panel_alt, c.muted);
                        }
                    });
                }
            });
            ui.with_layout(Layout::right_to_left(Align::TOP), |ui| {
                if widgets::secondary_button(ui, "Edit").clicked() {
                    edit = true;
                }
                if widgets::ghost_button(ui, "Copy path").clicked() {
                    ui.ctx().copy_text(media.path.clone());
                }
            });
        });
        if !media.people.is_empty() {
            ui.add_space(8.0);
            widgets::label(ui, "PEOPLE", c);
            ui.horizontal_wrapped(|ui| {
                for person in &media.people {
                    if let Some(p) = app.project.person(person) {
                        let response = ui.add(
                            egui::Label::new(
                                RichText::new(p.display_name()).size(11.5).color(c.accent),
                            )
                            .sense(Sense::click()),
                        );
                        if response.clicked() {
                            let id = p.id.clone();
                            app.open_person(id, true);
                        }
                    }
                }
            });
        }
    });
    if edit {
        app.modal = Some(Modal::Media(MediaForm::from_media(&media)));
    }
}
