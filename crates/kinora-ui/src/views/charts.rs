use eframe::egui::{self, Align, Align2, Color32, Layout, RichText, Rounding, Sense, Stroke, Vec2};
use kinora_core::charts::{ChartLayout, ChartOptions};
use kinora_core::{ChartKind, EdgeKind};

use crate::app::KinoraApp;
use crate::theme::{self, Colors};
use crate::widgets;

pub struct ChartState {
    pub kind: ChartKind,
    pub root: Option<String>,
    pub depth: u8,
    pub zoom: f32,
    pub pan: Vec2,
    pub fit_pending: bool,
    pub selected: Option<String>,
}

impl Default for ChartState {
    fn default() -> Self {
        Self {
            kind: ChartKind::Pedigree,
            root: None,
            depth: 4,
            zoom: 1.0,
            pan: Vec2::ZERO,
            fit_pending: true,
            selected: None,
        }
    }
}

pub fn show(app: &mut KinoraApp, ui: &mut egui::Ui, c: &Colors) {
    let home = app
        .chart
        .root
        .clone()
        .or_else(|| app.selected.clone())
        .or_else(|| app.home_id());
    if app.chart.root.is_none() {
        app.chart.root = home.clone();
    }
    let root_name = home
        .as_ref()
        .and_then(|id| app.project.person(id))
        .map(|p| p.display_name())
        .unwrap_or_else(|| "Choose a person".to_string());

    ui.horizontal(|ui| {
        widgets::page_title(ui, app.t("nav.charts"), app.chart.kind.description(), c);
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if widgets::ghost_button(ui, "Fit").clicked() {
                app.chart.fit_pending = true;
            }
            if widgets::icon_button(ui, "minus", "Zoom out").clicked() {
                app.chart.zoom = (app.chart.zoom / 1.2).max(0.15);
            }
            if widgets::icon_button(ui, "plus", "Zoom in").clicked() {
                app.chart.zoom = (app.chart.zoom * 1.2).min(4.0);
            }
            egui::ComboBox::from_id_salt("chart-root")
                .selected_text(RichText::new(root_name).size(11.5))
                .width(190.0)
                .show_ui(ui, |ui| {
                    for person in app.project.people_sorted() {
                        if ui
                            .selectable_label(
                                app.chart.root.as_deref() == Some(person.id.as_str()),
                                person.display_name(),
                            )
                            .clicked()
                        {
                            app.chart.root = Some(person.id.clone());
                            app.selected = Some(person.id.clone());
                            app.chart.fit_pending = true;
                        }
                    }
                });
        });
    });
    ui.add_space(10.0);
    ui.horizontal(|ui| {
        for kind in ChartKind::ALL {
            if widgets::chip(ui, kind.label(), app.chart.kind == kind, c).clicked() {
                app.chart.kind = kind;
                app.chart.fit_pending = true;
            }
        }
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.add(
                egui::Slider::new(&mut app.chart.depth, 2..=6)
                    .text("generations")
                    .show_value(true),
            );
            if app.chart.depth != app.project.settings.chart_depth {
                // The chart depth is a view preference; keep the project in sync
                // without creating an undo entry for every drag.
                app.project.settings.chart_depth = app.chart.depth;
                app.chart.fit_pending = true;
            }
        });
    });
    ui.add_space(8.0);

    let available = ui.available_size();
    let canvas = Vec2::new(available.x.max(320.0), available.y.max(360.0));
    let (rect, response) = ui.allocate_exact_size(canvas, Sense::click_and_drag());
    let painter = ui.painter().with_clip_rect(rect);
    painter.rect_filled(rect, Rounding::same(14.0), c.card);
    painter.rect_stroke(rect, Rounding::same(14.0), Stroke::new(1.0_f32, c.border));

    let Some(root) = app.chart.root.clone() else {
        painter.text(
            rect.center(),
            Align2::CENTER_CENTER,
            "Add a person to draw a chart",
            theme::serif_font(18.0),
            c.muted,
        );
        return;
    };
    let layout = ChartLayout::build(
        &app.project,
        app.chart.kind,
        &ChartOptions {
            root: Some(root.clone()),
            depth: app.chart.depth,
        },
    );
    if layout.nodes.is_empty() {
        painter.text(
            rect.center(),
            Align2::CENTER_CENTER,
            "Nothing to draw for this person",
            theme::serif_font(18.0),
            c.muted,
        );
        return;
    }

    let inner = rect.shrink(22.0);
    if app.chart.fit_pending {
        let sx = inner.width() / layout.width.max(1.0);
        let sy = inner.height() / layout.height.max(1.0);
        app.chart.zoom = sx.min(sy).clamp(0.18, 2.2);
        app.chart.pan = Vec2::new(
            inner.center().x - rect.min.x - layout.width * app.chart.zoom / 2.0,
            inner.center().y - rect.min.y - layout.height * app.chart.zoom / 2.0,
        );
        app.chart.fit_pending = false;
    }

    if response.hovered() {
        let scroll = ui.input(|i| i.smooth_scroll_delta.y);
        if scroll.abs() > 0.01 {
            let old = app.chart.zoom;
            let new = (old * (1.0 + scroll * 0.0015)).clamp(0.15, 3.5);
            if let Some(pointer) = ui.input(|i| i.pointer.hover_pos()) {
                let local = pointer - rect.min - app.chart.pan;
                app.chart.pan -= local * (new / old - 1.0);
            }
            app.chart.zoom = new;
        }
    }
    if response.dragged() {
        app.chart.pan += response.drag_delta();
    }

    let to_screen = |x: f32, y: f32| rect.min + app.chart.pan + Vec2::new(x, y) * app.chart.zoom;

    // Connect the generations.
    for edge in &layout.edges {
        let (Some(from), Some(to)) = (layout.node(&edge.from), layout.node(&edge.to)) else {
            continue;
        };
        let a = to_screen(from.x + from.w / 2.0, from.y + from.h / 2.0);
        let b = to_screen(to.x + to.w / 2.0, to.y + to.h / 2.0);
        let color = if edge.kind == EdgeKind::Partner {
            c.gold
        } else {
            c.border_strong
        };
        let stroke = Stroke::new(1.25_f32, color);
        if app.chart.kind == ChartKind::Fan {
            painter.line_segment([a, b], Stroke::new(0.8_f32, c.border));
        } else if app.chart.kind == ChartKind::Pedigree {
            let mid = (a.x + b.x) / 2.0;
            painter.add(egui::Shape::line(
                vec![a, egui::pos2(mid, a.y), egui::pos2(mid, b.y), b],
                stroke,
            ));
        } else {
            let mid = (a.y + b.y) / 2.0;
            painter.add(egui::Shape::line(
                vec![a, egui::pos2(a.x, mid), egui::pos2(b.x, mid), b],
                stroke,
            ));
        }
    }

    if app.chart.kind == ChartKind::Fan {
        if let Some(root_node) = layout.node(&root) {
            let center = to_screen(
                root_node.x + root_node.w / 2.0,
                root_node.y + root_node.h / 2.0,
            );
            for node in &layout.nodes {
                let (Some((start, end)), Some((inner_r, outer_r))) = (node.angle, node.radius)
                else {
                    continue;
                };
                let inner_r = inner_r * app.chart.zoom;
                let outer_r = outer_r * app.chart.zoom;
                let steps = 12;
                let mut points = Vec::with_capacity(steps * 2 + 2);
                for i in 0..=steps {
                    let angle = start + (end - start) * (i as f32 / steps as f32);
                    points.push(center + Vec2::new(angle.cos() * inner_r, -angle.sin() * inner_r));
                }
                for i in (0..=steps).rev() {
                    let angle = start + (end - start) * (i as f32 / steps as f32);
                    points.push(center + Vec2::new(angle.cos() * outer_r, -angle.sin() * outer_r));
                }
                let color = c.chart[(node.generation.max(0) as usize) % c.chart.len()];
                let fill = Color32::from_rgba_unmultiplied(
                    color.r(),
                    color.g(),
                    color.b(),
                    if c.dark { 48 } else { 34 },
                );
                painter.add(egui::Shape::convex_polygon(
                    points,
                    fill,
                    Stroke::new(0.8_f32, c.border),
                ));
            }
        }
    }

    let mut clicked_person: Option<String> = None;
    let mut double_clicked = false;
    let pointer = ui.input(|i| i.pointer.interact_pos());
    let mut hovered_node: Option<String> = None;

    for node in &layout.nodes {
        let screen_rect = egui::Rect::from_min_size(
            to_screen(node.x, node.y),
            Vec2::new(node.w, node.h) * app.chart.zoom,
        );
        if screen_rect.width() < 2.0 || !rect.intersects(screen_rect) {
            continue;
        }
        if let Some(pointer) = pointer {
            if screen_rect.contains(pointer) {
                hovered_node = Some(node.person.clone());
            }
        }
        let selected = app.selected.as_deref() == Some(node.person.as_str());
        if node.angle.is_some() && app.chart.kind == ChartKind::Fan {
            if app.chart.zoom > 0.35 {
                let name = layout_name(app, &node.person);
                painter.text(
                    screen_rect.center(),
                    Align2::CENTER_CENTER,
                    name,
                    theme::strong_font((9.5 * app.chart.zoom).clamp(7.0, 11.0)),
                    if selected { c.gold } else { c.text },
                );
            }
            continue;
        }
        let fill = if node.is_root {
            c.accent_soft
        } else if selected {
            c.panel_alt
        } else {
            c.card
        };
        let border = if selected {
            Stroke::new(2.0_f32, c.gold)
        } else if node.is_root {
            Stroke::new(1.5_f32, c.accent)
        } else {
            Stroke::new(1.0_f32, c.border)
        };
        painter.rect_filled(
            screen_rect,
            Rounding::same(9.0 * app.chart.zoom.max(0.5)),
            fill,
        );
        painter.rect_stroke(
            screen_rect,
            Rounding::same(9.0 * app.chart.zoom.max(0.5)),
            border,
        );
        if app.chart.zoom > 0.35 {
            let name = layout_name(app, &node.person);
            let name_size = (12.0 * app.chart.zoom).clamp(8.0, 13.0);
            let sub_size = (9.5 * app.chart.zoom).clamp(6.5, 10.5);
            painter.text(
                egui::pos2(
                    screen_rect.left() + 10.0 * app.chart.zoom,
                    screen_rect.center().y - 7.0 * app.chart.zoom,
                ),
                Align2::LEFT_CENTER,
                truncate(&name, 22),
                theme::strong_font(name_size),
                c.text,
            );
            let life = app
                .project
                .person(&node.person)
                .map(|p| p.lifespan())
                .unwrap_or_default();
            painter.text(
                egui::pos2(
                    screen_rect.left() + 10.0 * app.chart.zoom,
                    screen_rect.center().y + 8.0 * app.chart.zoom,
                ),
                Align2::LEFT_CENTER,
                if life.is_empty() {
                    app.project
                        .person(&node.person)
                        .map(|p| p.sex.label())
                        .unwrap_or("")
                        .to_string()
                } else {
                    life
                },
                theme::font(sub_size),
                c.muted,
            );
            if let Some(partner) = &node.partner {
                let partner_name = app
                    .project
                    .person(partner)
                    .map(|p| p.display_name())
                    .unwrap_or_default();
                if !partner_name.is_empty() {
                    painter.text(
                        egui::pos2(
                            screen_rect.right() - 8.0 * app.chart.zoom,
                            screen_rect.top() + 9.0 * app.chart.zoom,
                        ),
                        Align2::RIGHT_CENTER,
                        format!("m. {}", truncate(&partner_name, 12)),
                        theme::font((8.0 * app.chart.zoom).clamp(6.0, 9.0)),
                        c.faint,
                    );
                }
            }
            // Sex marker bar.
            let sex_color = match app.project.person(&node.person).map(|p| p.sex) {
                Some(kinora_core::Sex::Male) => c.chart[3],
                Some(kinora_core::Sex::Female) => c.chart[4],
                _ => c.faint,
            };
            painter.rect_filled(
                egui::Rect::from_min_size(
                    screen_rect.min + Vec2::new(0.0, 8.0 * app.chart.zoom),
                    Vec2::new(
                        3.0 * app.chart.zoom,
                        screen_rect.height() - 16.0 * app.chart.zoom,
                    ),
                ),
                Rounding::same(2.0),
                sex_color,
            );
        }
    }

    if response.clicked() {
        if let Some(pointer) = pointer {
            for node in &layout.nodes {
                let screen_rect = egui::Rect::from_min_size(
                    to_screen(node.x, node.y),
                    Vec2::new(node.w, node.h) * app.chart.zoom,
                );
                if screen_rect.contains(pointer) {
                    clicked_person = Some(node.person.clone());
                    double_clicked = response.double_clicked();
                    break;
                }
            }
        }
    }
    if let Some(id) = clicked_person {
        app.selected = Some(id.clone());
        app.chart.selected = Some(id.clone());
        if double_clicked {
            app.open_person(id, true);
        }
    }

    // Controls over the canvas.
    let controls = egui::Rect::from_min_size(
        rect.left_top() + Vec2::new(14.0, 12.0),
        Vec2::new(190.0, 24.0),
    );
    painter.text(
        controls.min,
        Align2::LEFT_TOP,
        format!(
            "{} · {} generations",
            app.chart.kind.label(),
            app.chart.depth
        ),
        theme::font(10.0),
        c.faint,
    );
    painter.text(
        egui::pos2(rect.right() - 14.0, rect.bottom() - 12.0),
        Align2::RIGHT_BOTTOM,
        format!("{:.0}%", app.chart.zoom * 100.0),
        theme::font(9.5),
        c.faint,
    );
    painter.text(
        egui::pos2(rect.left() + 14.0, rect.bottom() - 12.0),
        Align2::LEFT_BOTTOM,
        format!(
            "drag to pan · scroll to zoom{}",
            hovered_node
                .map(|id| format!(" · {}", layout_name(app, &id)))
                .unwrap_or_default()
        ),
        theme::font(9.5),
        c.faint,
    );
}

fn layout_name(app: &KinoraApp, id: &str) -> String {
    app.project
        .person(id)
        .map(|p| p.display_name())
        .unwrap_or_else(|| "(missing)".to_string())
}

fn truncate(text: &str, max: usize) -> String {
    if text.chars().count() <= max {
        text.to_string()
    } else {
        let mut out: String = text.chars().take(max.saturating_sub(1)).collect();
        out.push('…');
        out
    }
}

pub fn _unused(_: &mut egui::Ui) {
    let _ = (Align::LEFT, Layout::top_down(Align::LEFT));
}
