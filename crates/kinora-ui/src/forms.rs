//! Modal editors. Each editor works on a draft held in `app.modal`, so text
//! edits survive frames, and only mutates the project when the user saves.

use kinora_core::{
    Confidence, Event, EventKind, EventOwner, KinDate, Media, MediaKind, Name, Person, Place,
    ResearchTask, Sex, Source, TaskStatus,
};

use crate::app::KinoraApp;
use crate::theme;

#[derive(Clone, Debug, Default)]
pub struct PersonForm {
    pub id: Option<String>,
    pub given: String,
    pub middle: String,
    pub surname: String,
    pub prefix: String,
    pub suffix: String,
    pub nickname: String,
    pub sex: Sex,
    pub birth_date: String,
    pub birth_place: String,
    pub death_date: String,
    pub death_place: String,
    pub living: Option<bool>,
    pub private: bool,
    pub tags: String,
    pub notes: String,
}

impl PersonForm {
    pub fn new() -> Self {
        Self {
            sex: Sex::Unknown,
            living: None,
            ..Self::default()
        }
    }

    pub fn from_person(person: &Person, project: &kinora_core::Project) -> Self {
        let name = person.name().cloned().unwrap_or_default();
        let birth = person.birth();
        let death = person.death();
        let date_text = |event: Option<&Event>| {
            event
                .map(|e| {
                    if e.date.text.trim().is_empty() {
                        e.date.display()
                    } else {
                        e.date.text.clone()
                    }
                })
                .unwrap_or_default()
        };
        let place_text = |event: Option<&Event>| {
            event
                .and_then(|e| e.place.as_deref())
                .and_then(|id| project.places.get(id))
                .map(|p| p.display())
                .unwrap_or_default()
        };
        Self {
            id: Some(person.id.clone()),
            given: name.given,
            middle: name.middle,
            surname: name.surname,
            prefix: name.prefix,
            suffix: name.suffix,
            nickname: name.nickname,
            sex: person.sex,
            birth_date: date_text(birth),
            birth_place: place_text(birth),
            death_date: date_text(death),
            death_place: place_text(death),
            living: person.living,
            private: person.private,
            tags: person.tags.join(", "),
            notes: person.notes.clone(),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RelativeKind {
    Parent,
    Partner,
    Child,
    Sibling,
}

impl RelativeKind {
    pub fn label(self) -> &'static str {
        match self {
            Self::Parent => "parent",
            Self::Partner => "partner",
            Self::Child => "child",
            Self::Sibling => "sibling",
        }
    }
}

#[derive(Clone, Debug)]
pub struct RelativeForm {
    pub anchor: String,
    pub kind: RelativeKind,
    pub given: String,
    pub surname: String,
    pub sex: Sex,
    pub birth_date: String,
    pub birth_place: String,
}

impl RelativeForm {
    pub fn new(anchor: String, kind: RelativeKind, sex: Sex) -> Self {
        Self {
            anchor,
            kind,
            given: String::new(),
            surname: String::new(),
            sex,
            birth_date: String::new(),
            birth_place: String::new(),
        }
    }
}

#[derive(Clone, Debug)]
pub struct EventForm {
    pub owner: String,
    pub family: bool,
    pub editing: Option<String>,
    pub kind: EventKind,
    pub other_label: String,
    pub date: String,
    pub place: String,
    pub description: String,
    pub source: Option<String>,
    pub citation_page: String,
    pub confidence: Confidence,
    pub private: bool,
}

impl EventForm {
    pub fn new(owner: String, family: bool) -> Self {
        Self {
            owner,
            family,
            editing: None,
            kind: EventKind::Residence,
            other_label: String::new(),
            date: String::new(),
            place: String::new(),
            description: String::new(),
            source: None,
            citation_page: String::new(),
            confidence: Confidence::Normal,
            private: false,
        }
    }

    pub fn from_event(
        owner: &str,
        family: bool,
        event: &Event,
        project: &kinora_core::Project,
    ) -> Self {
        Self {
            owner: owner.to_string(),
            family,
            editing: Some(event.id.clone()),
            kind: event.kind,
            other_label: event.other_label.clone(),
            date: if event.date.text.trim().is_empty() {
                event.date.display()
            } else {
                event.date.text.clone()
            },
            place: event
                .place
                .as_deref()
                .and_then(|id| project.places.get(id))
                .map(|p| p.display())
                .unwrap_or_default(),
            description: event.description.clone(),
            source: event.citations.first().map(|c| c.source.clone()),
            citation_page: event
                .citations
                .first()
                .map(|c| c.page.clone())
                .unwrap_or_default(),
            confidence: event.confidence,
            private: event.private,
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct PlaceForm {
    pub id: Option<String>,
    pub name: String,
    pub region: String,
    pub country: String,
    pub latitude: String,
    pub longitude: String,
    pub notes: String,
}

impl PlaceForm {
    pub fn from_place(place: &Place) -> Self {
        Self {
            id: Some(place.id.clone()),
            name: place.name.clone(),
            region: place.region.clone(),
            country: place.country.clone(),
            latitude: place
                .latitude
                .map(|v| format!("{v:.4}"))
                .unwrap_or_default(),
            longitude: place
                .longitude
                .map(|v| format!("{v:.4}"))
                .unwrap_or_default(),
            notes: place.notes.clone(),
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct SourceForm {
    pub id: Option<String>,
    pub title: String,
    pub author: String,
    pub publication: String,
    pub repository: String,
    pub url: String,
    pub notes: String,
    pub person: Option<String>,
}

impl SourceForm {
    pub fn from_source(source: &Source) -> Self {
        Self {
            id: Some(source.id.clone()),
            title: source.title.clone(),
            author: source.author.clone(),
            publication: source.publication.clone(),
            repository: source.repository.clone(),
            url: source.url.clone(),
            notes: source.notes.clone(),
            person: source.person.clone(),
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct MediaForm {
    pub id: Option<String>,
    pub title: String,
    pub path: String,
    pub kind: MediaKind,
    pub caption: String,
    pub tags: String,
    pub people: Vec<String>,
}

impl MediaForm {
    pub fn from_media(media: &Media) -> Self {
        Self {
            id: Some(media.id.clone()),
            title: media.title.clone(),
            path: media.path.clone(),
            kind: media.kind,
            caption: media.caption.clone(),
            tags: media.tags.join(", "),
            people: media.people.clone(),
        }
    }
}

#[derive(Clone, Debug)]
pub struct TaskForm {
    pub id: Option<String>,
    pub title: String,
    pub detail: String,
    pub person: Option<String>,
    pub status: TaskStatus,
    pub priority: u8,
    pub due: String,
}

impl TaskForm {
    pub fn new(person: Option<String>) -> Self {
        Self {
            id: None,
            title: String::new(),
            detail: String::new(),
            person,
            status: TaskStatus::Open,
            priority: 2,
            due: String::new(),
        }
    }

    pub fn from_task(task: &ResearchTask) -> Self {
        Self {
            id: Some(task.id.clone()),
            title: task.title.clone(),
            detail: task.detail.clone(),
            person: task.person.clone(),
            status: task.status,
            priority: task.priority,
            due: task.due.clone(),
        }
    }
}

#[derive(Clone, Debug)]
pub struct ExportGedcomForm {
    pub version: kinora_gedcom::GedcomVersion,
}

impl Default for ExportGedcomForm {
    fn default() -> Self {
        Self {
            version: kinora_gedcom::GedcomVersion::V7018,
        }
    }
}

#[derive(Clone, Debug)]
pub enum Modal {
    Person(PersonForm),
    Relative(RelativeForm),
    Event(EventForm),
    Place(PlaceForm),
    Source(SourceForm),
    Media(MediaForm),
    Task(TaskForm),
    ExportGedcom(ExportGedcomForm),
    ConfirmDelete { person: String },
    Merge { keep: String, remove: String },
    NewProject { title: String, sample: bool },
    About,
    Shortcuts,
}

/// Render the active modal, if any. The draft lives in `app.modal`, so it is
/// borrowed out, updated, and put back unless the dialog closes.
pub fn show_modal(app: &mut KinoraApp, ctx: &eframe::egui::Context) {
    let Some(mut modal) = app.modal.take() else {
        return;
    };
    let screen = ctx.screen_rect();
    let mut dismiss = false;
    eframe::egui::Area::new(eframe::egui::Id::new("kinora-modal-backdrop"))
        .fixed_pos(screen.min)
        .order(eframe::egui::Order::Middle)
        .show(ctx, |ui| {
            ui.allocate_space(screen.size());
            dismiss = ui
                .interact(
                    screen,
                    eframe::egui::Id::new("kinora-modal-backdrop-hit"),
                    eframe::egui::Sense::click(),
                )
                .clicked();
            ui.painter().rect_filled(
                screen,
                eframe::egui::Rounding::same(0.0),
                eframe::egui::Color32::from_black_alpha(110),
            );
        });
    if dismiss && !matches!(modal, Modal::Shortcuts | Modal::About) {
        return;
    }

    let keep = match &mut modal {
        Modal::Person(form) => modal_person(app, ctx, form),
        Modal::Relative(form) => modal_relative(app, ctx, form),
        Modal::Event(form) => modal_event(app, ctx, form),
        Modal::Place(form) => modal_place(app, ctx, form),
        Modal::Source(form) => modal_source(app, ctx, form),
        Modal::Media(form) => modal_media(app, ctx, form),
        Modal::Task(form) => modal_task(app, ctx, form),
        Modal::ExportGedcom(form) => modal_export_gedcom(app, ctx, form),
        Modal::ConfirmDelete { person } => {
            let person = person.clone();
            modal_confirm_delete(app, ctx, &person)
        }
        Modal::Merge { keep, remove } => {
            let keep = keep.clone();
            let remove = remove.clone();
            modal_merge(app, ctx, &keep, &remove)
        }
        Modal::NewProject { title, sample } => {
            let mut title = title.clone();
            let mut sample = *sample;
            let keep = modal_new_project(app, ctx, &mut title, &mut sample);
            if keep {
                if let Modal::NewProject {
                    title: current_title,
                    sample: current_sample,
                } = &mut modal
                {
                    *current_title = title;
                    *current_sample = sample;
                }
            }
            keep
        }
        Modal::About => modal_about(app, ctx),
        Modal::Shortcuts => modal_shortcuts(app, ctx),
    };
    if keep {
        app.modal = Some(modal);
    }
}

fn colors(app: &KinoraApp) -> crate::theme::Colors {
    crate::theme::colors(
        &app.project.settings,
        crate::theme::effective_theme(app.project.settings.theme, app.system_dark),
    )
}

fn window(
    ctx: &eframe::egui::Context,
    title: &str,
    width: f32,
    add: impl FnOnce(&mut eframe::egui::Ui),
) -> bool {
    let mut open = true;
    eframe::egui::Window::new(title)
        .order(eframe::egui::Order::Foreground)
        .collapsible(false)
        .resizable(false)
        .default_width(width)
        .min_width(width)
        .max_width(width)
        .anchor(eframe::egui::Align2::CENTER_CENTER, [0.0, 0.0])
        .open(&mut open)
        .show(ctx, add);
    open
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum ButtonAction {
    Save,
    Cancel,
    Delete,
}

fn form_buttons(
    ui: &mut eframe::egui::Ui,
    c: &crate::theme::Colors,
    save_label: &str,
    danger: Option<&str>,
) -> Option<ButtonAction> {
    use eframe::egui::{Align, Layout};
    let mut action = None;
    ui.add_space(8.0);
    ui.separator();
    ui.add_space(2.0);
    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
        if crate::widgets::primary_button(ui, save_label).clicked() {
            action = Some(ButtonAction::Save);
        }
        if crate::widgets::secondary_button(ui, "Cancel").clicked() {
            action = Some(ButtonAction::Cancel);
        }
        if let Some(label) = danger {
            if crate::widgets::danger_button(ui, label, c).clicked() {
                action = Some(ButtonAction::Delete);
            }
        }
    });
    action
}

fn label(ui: &mut eframe::egui::Ui, c: &crate::theme::Colors, text: &str) {
    ui.label(
        eframe::egui::RichText::new(text.to_uppercase())
            .size(9.0)
            .family(crate::theme::strong())
            .color(c.faint),
    );
}

fn field(
    ui: &mut eframe::egui::Ui,
    c: &crate::theme::Colors,
    title: &str,
    value: &mut String,
    hint: &str,
) {
    label(ui, c, title);
    ui.add_space(theme::GAP_XS);
    ui.add_sized(
        [ui.available_width(), theme::CONTROL_H],
        eframe::egui::TextEdit::singleline(value)
            .hint_text(eframe::egui::RichText::new(hint).size(11.0))
            .desired_width(ui.available_width()),
    );
}

fn col(ui: &mut eframe::egui::Ui, width: f32, add: impl FnOnce(&mut eframe::egui::Ui)) {
    ui.allocate_ui_with_layout(
        eframe::egui::Vec2::new(width, 0.0),
        eframe::egui::Layout::top_down(eframe::egui::Align::LEFT),
        add,
    );
}

fn modal_person(app: &mut KinoraApp, ctx: &eframe::egui::Context, form: &mut PersonForm) -> bool {
    use eframe::egui::Vec2;
    let c = colors(app);
    let editing = form.id.is_some();
    let title = if editing { "Edit person" } else { "New person" };
    let mut save = false;
    let mut cancel = false;
    let mut delete = false;
    let keep = window(ctx, title, 680.0, |ui| {
        ui.set_width(640.0);
        eframe::egui::ScrollArea::vertical()
            .max_height((ctx.screen_rect().height() - 180.0).max(320.0))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                let full = ui.available_width();
                let gap = theme::GAP_XS;
                let third = (full - gap * 2.0) / 3.0;
                let wide = (full - gap) * 0.62;
                let narrow = full - gap - wide;

                ui.horizontal(|ui| {
                    col(ui, third, |ui| {
                        field(ui, &c, "Given names", &mut form.given, "Erik")
                    });
                    col(ui, third, |ui| {
                        field(ui, &c, "Middle", &mut form.middle, "")
                    });
                    col(ui, third, |ui| {
                        field(ui, &c, "Surname", &mut form.surname, "Lindqvist")
                    });
                });
                ui.add_space(gap);
                ui.horizontal(|ui| {
                    col(ui, third, |ui| {
                        field(ui, &c, "Prefix", &mut form.prefix, "Dr.")
                    });
                    col(ui, third, |ui| {
                        field(ui, &c, "Suffix", &mut form.suffix, "Jr.")
                    });
                    col(ui, third, |ui| {
                        field(ui, &c, "Nickname", &mut form.nickname, "")
                    });
                });
                ui.add_space(gap);
                label(ui, &c, "Sex");
                ui.add_space(theme::GAP_XS);
                ui.horizontal(|ui| {
                    for sex in Sex::ALL {
                        if crate::widgets::chip(ui, sex.label(), form.sex == sex, &c).clicked() {
                            form.sex = sex;
                        }
                    }
                });
                ui.add_space(gap);
                ui.horizontal(|ui| {
                    col(ui, narrow, |ui| {
                        field(ui, &c, "Birth date", &mut form.birth_date, "12 Jan 1905")
                    });
                    col(ui, wide, |ui| {
                        field(
                            ui,
                            &c,
                            "Birth place",
                            &mut form.birth_place,
                            "Chicago, Illinois, USA",
                        )
                    });
                });
                ui.add_space(gap);
                ui.horizontal(|ui| {
                    col(ui, narrow, |ui| {
                        field(ui, &c, "Death date", &mut form.death_date, "3 May 1990")
                    });
                    col(ui, wide, |ui| {
                        field(
                            ui,
                            &c,
                            "Death place",
                            &mut form.death_place,
                            "Rockford, Illinois, USA",
                        )
                    });
                });
                ui.add_space(gap);
                ui.horizontal(|ui| {
                    ui.vertical(|ui| {
                        label(ui, &c, "Living");
                        ui.add_space(theme::GAP_XS);
                        eframe::egui::ComboBox::from_id_salt("person-living")
                            .selected_text(match form.living {
                                Some(true) => "Living",
                                Some(false) => "Deceased",
                                None => "Infer from dates",
                            })
                            .width(180.0)
                            .show_ui(ui, |ui| {
                                ui.selectable_value(&mut form.living, None, "Infer from dates");
                                ui.selectable_value(&mut form.living, Some(true), "Living");
                                ui.selectable_value(&mut form.living, Some(false), "Deceased");
                            });
                    });
                    ui.add_space(gap);
                    ui.vertical(|ui| {
                        label(ui, &c, "Tags");
                        ui.add_space(theme::GAP_XS);
                        let width = (ui.available_width() - 140.0).max(120.0);
                        ui.add_sized(
                            [width, theme::CONTROL_H],
                            eframe::egui::TextEdit::singleline(&mut form.tags)
                                .hint_text("Immigrant, Chicago, Architect")
                                .desired_width(width),
                        );
                    });
                    ui.add_space(gap);
                    ui.vertical(|ui| {
                        ui.add_space(18.0);
                        crate::widgets::toggle(ui, &mut form.private, &c).clicked();
                        ui.label(
                            eframe::egui::RichText::new("Private")
                                .size(11.5)
                                .color(c.muted),
                        );
                    });
                });
                ui.add_space(6.0);
                label(ui, &c, "Notes");
                ui.add(
                    eframe::egui::TextEdit::multiline(&mut form.notes)
                        .desired_rows(2)
                        .desired_width(ui.available_width()),
                );
                ui.add_space(4.0);
                label(
                    ui,
                    &c,
                    "Dates accept 12 Jan 1900, about 1880, before 1920, between 1900 and 1910.",
                );
            });
        if let Some(action) = form_buttons(
            ui,
            &c,
            if editing {
                "Save changes"
            } else {
                "Create person"
            },
            if editing { Some("Delete") } else { None },
        ) {
            match action {
                ButtonAction::Save => save = true,
                ButtonAction::Cancel => cancel = true,
                ButtonAction::Delete => delete = true,
            }
        }
    });
    if !keep || cancel {
        return false;
    }
    if delete {
        if let Some(id) = form.id.clone() {
            app.modal = Some(Modal::ConfirmDelete { person: id });
        }
        return false;
    }
    if save {
        apply_person_form(app, form);
        return false;
    }
    let _ = Vec2::ZERO;
    true
}

fn modal_relative(
    app: &mut KinoraApp,
    ctx: &eframe::egui::Context,
    form: &mut RelativeForm,
) -> bool {
    let c = colors(app);
    let anchor_name = app
        .project
        .person(&form.anchor)
        .map(|p| p.display_name())
        .unwrap_or_else(|| "this person".to_string());
    let title = match form.kind {
        RelativeKind::Parent => "Add a parent",
        RelativeKind::Partner => "Add a partner",
        RelativeKind::Child => "Add a child",
        RelativeKind::Sibling => "Add a sibling",
    };
    let mut save = false;
    let mut cancel = false;
    let keep = window(ctx, title, 520.0, |ui| {
        ui.set_width(480.0);
        ui.label(
            eframe::egui::RichText::new(format!(
                "{} of {}",
                title.trim_start_matches("Add a "),
                anchor_name
            ))
            .size(11.5)
            .color(c.muted),
        );
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            col(ui, 230.0, |ui| {
                field(ui, &c, "Given names", &mut form.given, "")
            });
            col(ui, 230.0, |ui| {
                field(ui, &c, "Surname", &mut form.surname, "")
            });
        });
        ui.add_space(4.0);
        label(ui, &c, "Sex");
        ui.horizontal(|ui| {
            for sex in Sex::ALL {
                if crate::widgets::chip(ui, sex.label(), form.sex == sex, &c).clicked() {
                    form.sex = sex;
                }
            }
        });
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            col(ui, 200.0, |ui| {
                field(ui, &c, "Birth date", &mut form.birth_date, "1905");
            });
            col(ui, 270.0, |ui| {
                field(ui, &c, "Birth place", &mut form.birth_place, "Chicago");
            });
        });
        if let Some(action) = form_buttons(ui, &c, "Add", None) {
            match action {
                ButtonAction::Save => save = true,
                ButtonAction::Cancel => cancel = true,
                _ => {}
            }
        }
    });
    if !keep || cancel {
        return false;
    }
    if save {
        apply_relative_form(app, form);
        return false;
    }
    true
}

fn modal_event(app: &mut KinoraApp, ctx: &eframe::egui::Context, form: &mut EventForm) -> bool {
    let c = colors(app);
    let title = if form.editing.is_some() {
        "Edit event"
    } else {
        "Add event"
    };
    let owner_name = if form.family {
        app.project
            .families
            .get(&form.owner)
            .map(|f| {
                f.partners
                    .iter()
                    .filter_map(|p| app.project.person(p).map(|x| x.display_name()))
                    .collect::<Vec<_>>()
                    .join(" & ")
            })
            .unwrap_or_else(|| "Family".to_string())
    } else {
        app.project
            .person(&form.owner)
            .map(|p| p.display_name())
            .unwrap_or_else(|| "Person".to_string())
    };
    let mut save = false;
    let mut cancel = false;
    let mut delete = false;
    let keep = window(ctx, title, 560.0, |ui| {
        ui.set_width(520.0);
        ui.label(
            eframe::egui::RichText::new(format!("For {owner_name}"))
                .size(11.5)
                .color(c.muted),
        );
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                label(ui, &c, "Event type");
                eframe::egui::ComboBox::from_id_salt("event-kind")
                    .selected_text(form.kind.label())
                    .width(190.0)
                    .show_ui(ui, |ui| {
                        for kind in EventKind::ALL {
                            if ui
                                .selectable_value(&mut form.kind, kind, kind.label())
                                .clicked()
                            {
                                // Selection is applied immediately.
                            }
                        }
                    });
            });
            if form.kind == EventKind::Other {
                ui.vertical(|ui| {
                    label(ui, &c, "Label");
                    ui.add(
                        eframe::egui::TextEdit::singleline(&mut form.other_label)
                            .hint_text("Award, Baptism record…")
                            .desired_width(180.0),
                    );
                });
            }
            ui.vertical(|ui| {
                label(ui, &c, "Confidence");
                ui.horizontal(|ui| {
                    for confidence in [
                        Confidence::High,
                        Confidence::Normal,
                        Confidence::Low,
                        Confidence::Disputed,
                    ] {
                        if crate::widgets::chip(
                            ui,
                            confidence.label(),
                            form.confidence == confidence,
                            &c,
                        )
                        .clicked()
                        {
                            form.confidence = confidence;
                        }
                    }
                });
            });
        });
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            col(ui, 200.0, |ui| {
                field(
                    ui,
                    &c,
                    "Date",
                    &mut form.date,
                    "12 Jan 1900, about 1880, 1900–1910",
                );
            });
            col(ui, 300.0, |ui| {
                field(ui, &c, "Place", &mut form.place, "Chicago, Illinois, USA");
            });
        });
        ui.add_space(4.0);
        label(ui, &c, "Description");
        ui.add(
            eframe::egui::TextEdit::multiline(&mut form.description)
                .desired_rows(3)
                .desired_width(ui.available_width()),
        );
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                label(ui, &c, "Source");
                let source_label = form
                    .source
                    .as_ref()
                    .and_then(|id| app.project.source_title(id))
                    .unwrap_or("No source");
                eframe::egui::ComboBox::from_id_salt("event-source")
                    .selected_text(eframe::egui::RichText::new(source_label).size(11.5))
                    .width(300.0)
                    .show_ui(ui, |ui| {
                        ui.selectable_value(&mut form.source, None, "No source");
                        for source in app.project.sources.values() {
                            ui.selectable_value(
                                &mut form.source,
                                Some(source.id.clone()),
                                &source.title,
                            );
                        }
                    });
            });
            ui.vertical(|ui| {
                label(ui, &c, "Page / entry");
                ui.add(
                    eframe::egui::TextEdit::singleline(&mut form.citation_page)
                        .desired_width(180.0),
                );
            });
            ui.add_space(6.0);
            ui.vertical(|ui| {
                ui.add_space(14.0);
                ui.checkbox(
                    &mut form.private,
                    eframe::egui::RichText::new("Private").size(12.0),
                );
            });
        });
        if let Some(action) = form_buttons(
            ui,
            &c,
            if form.editing.is_some() {
                "Save event"
            } else {
                "Add event"
            },
            if form.editing.is_some() {
                Some("Delete")
            } else {
                None
            },
        ) {
            match action {
                ButtonAction::Save => save = true,
                ButtonAction::Cancel => cancel = true,
                ButtonAction::Delete => delete = true,
            }
        }
    });
    if !keep || cancel {
        return false;
    }
    if delete {
        if let Some(event_id) = form.editing.clone() {
            app.mutate(|project| {
                project.delete_event(&event_id);
            });
            app.toast("Event deleted");
        }
        return false;
    }
    if save {
        apply_event_form(app, form);
        return false;
    }
    true
}

fn modal_place(app: &mut KinoraApp, ctx: &eframe::egui::Context, form: &mut PlaceForm) -> bool {
    let c = colors(app);
    let editing = form.id.is_some();
    let mut save = false;
    let mut cancel = false;
    let keep = window(
        ctx,
        if editing { "Edit place" } else { "Add place" },
        500.0,
        |ui| {
            ui.set_width(460.0);
            field(ui, &c, "Place name", &mut form.name, "Chicago");
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                col(ui, 220.0, |ui| {
                    field(ui, &c, "Region", &mut form.region, "Illinois")
                });
                col(ui, 220.0, |ui| {
                    field(ui, &c, "Country", &mut form.country, "USA")
                });
            });
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                col(ui, 220.0, |ui| {
                    field(ui, &c, "Latitude", &mut form.latitude, "41.8781");
                });
                col(ui, 220.0, |ui| {
                    field(ui, &c, "Longitude", &mut form.longitude, "-87.6298");
                });
            });
            ui.add_space(4.0);
            label(ui, &c, "Notes");
            ui.add(
                eframe::egui::TextEdit::multiline(&mut form.notes)
                    .desired_rows(3)
                    .desired_width(ui.available_width()),
            );
            if let Some(action) = form_buttons(
                ui,
                &c,
                if editing { "Save place" } else { "Add place" },
                None,
            ) {
                match action {
                    ButtonAction::Save => save = true,
                    ButtonAction::Cancel => cancel = true,
                    _ => {}
                }
            }
        },
    );
    if !keep || cancel {
        return false;
    }
    if save {
        apply_place_form(app, form);
        return false;
    }
    true
}

fn modal_source(app: &mut KinoraApp, ctx: &eframe::egui::Context, form: &mut SourceForm) -> bool {
    let c = colors(app);
    let editing = form.id.is_some();
    let mut save = false;
    let mut cancel = false;
    let keep = window(
        ctx,
        if editing { "Edit source" } else { "Add source" },
        560.0,
        |ui| {
            ui.set_width(520.0);
            field(
                ui,
                &c,
                "Title",
                &mut form.title,
                "1910 United States Federal Census",
            );
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                col(ui, 250.0, |ui| {
                    field(ui, &c, "Author", &mut form.author, "")
                });
                col(ui, 250.0, |ui| {
                    field(ui, &c, "Publication", &mut form.publication, "")
                });
            });
            ui.horizontal(|ui| {
                col(ui, 250.0, |ui| {
                    field(ui, &c, "Repository", &mut form.repository, "")
                });
                col(ui, 250.0, |ui| {
                    field(ui, &c, "URL", &mut form.url, "https://")
                });
            });
            ui.add_space(4.0);
            label(ui, &c, "Notes");
            ui.add(
                eframe::egui::TextEdit::multiline(&mut form.notes)
                    .desired_rows(3)
                    .desired_width(ui.available_width()),
            );
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    label(ui, &c, "Linked person");
                    let name = form
                        .person
                        .as_ref()
                        .and_then(|id| app.project.person(id))
                        .map(|p| p.display_name())
                        .unwrap_or_else(|| "None".to_string());
                    eframe::egui::ComboBox::from_id_salt("source-person")
                        .selected_text(eframe::egui::RichText::new(name).size(11.5))
                        .width(300.0)
                        .show_ui(ui, |ui| {
                            ui.selectable_value(&mut form.person, None, "None");
                            for person in app.project.people_sorted() {
                                ui.selectable_value(
                                    &mut form.person,
                                    Some(person.id.clone()),
                                    person.display_name(),
                                );
                            }
                        });
                });
            });
            if let Some(action) = form_buttons(
                ui,
                &c,
                if editing { "Save source" } else { "Add source" },
                None,
            ) {
                match action {
                    ButtonAction::Save => save = true,
                    ButtonAction::Cancel => cancel = true,
                    _ => {}
                }
            }
        },
    );
    if !keep || cancel {
        return false;
    }
    if save {
        apply_source_form(app, form);
        return false;
    }
    true
}

fn modal_media(app: &mut KinoraApp, ctx: &eframe::egui::Context, form: &mut MediaForm) -> bool {
    let c = colors(app);
    let editing = form.id.is_some();
    let mut save = false;
    let mut cancel = false;
    let keep = window(
        ctx,
        if editing { "Edit media" } else { "Add media" },
        560.0,
        |ui| {
            ui.set_width(520.0);
            ui.horizontal(|ui| {
                col(ui, 380.0, |ui| {
                    field(ui, &c, "Title", &mut form.title, "Family photograph, 1934")
                });
                ui.vertical(|ui| {
                    label(ui, &c, "Kind");
                    eframe::egui::ComboBox::from_id_salt("media-kind")
                        .selected_text(form.kind.label())
                        .width(110.0)
                        .show_ui(ui, |ui| {
                            for kind in MediaKind::ALL {
                                ui.selectable_value(&mut form.kind, kind, kind.label());
                            }
                        });
                });
            });
            ui.add_space(4.0);
            field(
                ui,
                &c,
                "File path or URL",
                &mut form.path,
                "/Users/me/Pictures/photo.jpg",
            );
            ui.add_space(4.0);
            label(ui, &c, "Caption");
            ui.add(
                eframe::egui::TextEdit::multiline(&mut form.caption)
                    .desired_rows(2)
                    .desired_width(ui.available_width()),
            );
            ui.add_space(4.0);
            field(ui, &c, "Tags", &mut form.tags, "portrait, Chicago");
            ui.add_space(4.0);
            label(ui, &c, "Linked people");
            ui.horizontal_wrapped(|ui| {
                let people = form.people.clone();
                for id in people {
                    if let Some(person) = app.project.person(&id) {
                        if crate::widgets::pill(
                            ui,
                            &format!("{} ×", person.display_name()),
                            c.panel_alt,
                            c.muted,
                        )
                        .interact(eframe::egui::Sense::click())
                        .clicked()
                        {
                            form.people.retain(|p| p != &id);
                        }
                    }
                }
            });
            eframe::egui::ComboBox::from_id_salt("media-person")
                .selected_text("Link a person…")
                .width(240.0)
                .show_ui(ui, |ui| {
                    for person in app.project.people_sorted() {
                        if !form.people.contains(&person.id)
                            && ui.selectable_label(false, person.display_name()).clicked()
                        {
                            form.people.push(person.id.clone());
                        }
                    }
                });
            if let Some(action) = form_buttons(
                ui,
                &c,
                if editing { "Save media" } else { "Add media" },
                None,
            ) {
                match action {
                    ButtonAction::Save => save = true,
                    ButtonAction::Cancel => cancel = true,
                    _ => {}
                }
            }
        },
    );
    if !keep || cancel {
        return false;
    }
    if save {
        apply_media_form(app, form);
        return false;
    }
    true
}

fn modal_task(app: &mut KinoraApp, ctx: &eframe::egui::Context, form: &mut TaskForm) -> bool {
    let c = colors(app);
    let editing = form.id.is_some();
    let mut save = false;
    let mut cancel = false;
    let keep = window(
        ctx,
        if editing {
            "Edit task"
        } else {
            "Add research task"
        },
        520.0,
        |ui| {
            ui.set_width(480.0);
            field(ui, &c, "Question", &mut form.title, "Find Marta's parents");
            ui.add_space(4.0);
            label(ui, &c, "Detail");
            ui.add(
                eframe::egui::TextEdit::multiline(&mut form.detail)
                    .desired_rows(4)
                    .desired_width(ui.available_width()),
            );
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    label(ui, &c, "Status");
                    ui.horizontal(|ui| {
                        for status in TaskStatus::ALL {
                            if crate::widgets::chip(ui, status.label(), form.status == status, &c)
                                .clicked()
                            {
                                form.status = status;
                            }
                        }
                    });
                });
                ui.vertical(|ui| {
                    label(ui, &c, "Priority");
                    let priority_label = match form.priority {
                        1 => "high",
                        2 => "normal",
                        _ => "low",
                    };
                    ui.add(
                        eframe::egui::Slider::new(&mut form.priority, 1..=3)
                            .show_value(false)
                            .text(priority_label),
                    );
                });
            });
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                col(ui, 240.0, |ui| {
                    field(ui, &c, "Due", &mut form.due, "2027-Q1")
                });
                ui.vertical(|ui| {
                    label(ui, &c, "Person");
                    let name = form
                        .person
                        .as_ref()
                        .and_then(|id| app.project.person(id))
                        .map(|p| p.display_name())
                        .unwrap_or_else(|| "None".to_string());
                    eframe::egui::ComboBox::from_id_salt("task-person")
                        .selected_text(eframe::egui::RichText::new(name).size(11.5))
                        .width(200.0)
                        .show_ui(ui, |ui| {
                            ui.selectable_value(&mut form.person, None, "None");
                            for person in app.project.people_sorted() {
                                ui.selectable_value(
                                    &mut form.person,
                                    Some(person.id.clone()),
                                    person.display_name(),
                                );
                            }
                        });
                });
            });
            if let Some(action) =
                form_buttons(ui, &c, if editing { "Save task" } else { "Add task" }, None)
            {
                match action {
                    ButtonAction::Save => save = true,
                    ButtonAction::Cancel => cancel = true,
                    _ => {}
                }
            }
        },
    );
    if !keep || cancel {
        return false;
    }
    if save {
        apply_task_form(app, form);
        return false;
    }
    true
}

fn modal_export_gedcom(
    app: &mut KinoraApp,
    ctx: &eframe::egui::Context,
    form: &mut ExportGedcomForm,
) -> bool {
    let c = colors(app);
    let mut export = false;
    let mut cancel = false;
    let keep = window(ctx, "Export GEDCOM", 500.0, |ui| {
        ui.set_width(460.0);
        ui.label(
            eframe::egui::RichText::new(
                "Kinora writes both current GEDCOM generations. 7.0.18 is recommended for new archives; choose 5.5.1 only when the receiving application requires the older grammar.",
            )
            .size(11.5)
            .color(c.muted),
        );
        ui.add_space(10.0);
        for version in kinora_gedcom::GedcomVersion::ALL {
            let selected = form.version == version;
            let response = eframe::egui::Frame::none()
                .fill(if selected { c.accent_soft } else { c.card })
                .stroke(eframe::egui::Stroke::new(
                    if selected { 2.0_f32 } else { 1.0_f32 },
                    if selected { c.accent } else { c.border },
                ))
                .rounding(theme::round(10.0))
                .inner_margin(eframe::egui::Margin::same(13.0))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal(|ui| {
                        ui.label(
                            eframe::egui::RichText::new(format!("GEDCOM {}", version.label()))
                                .size(14.0)
                                .family(crate::theme::strong())
                                .color(if selected { c.accent } else { c.text }),
                        );
                        ui.with_layout(
                            eframe::egui::Layout::right_to_left(eframe::egui::Align::Center),
                            |ui| {
                                if version == kinora_gedcom::GedcomVersion::V7018 {
                                    crate::widgets::pill(ui, "Recommended", c.accent, c.on_accent);
                                }
                            },
                        );
                    });
                    ui.label(
                        eframe::egui::RichText::new(match version {
                            kinora_gedcom::GedcomVersion::V7018 => {
                                "UTF-8, shared notes (SNOTE), current structures."
                            }
                            kinora_gedcom::GedcomVersion::V551 => {
                                "Legacy LINEAGE-LINKED grammar for older software."
                            }
                        })
                        .size(10.5)
                        .color(c.muted),
                    );
                })
                .response
                .interact(eframe::egui::Sense::click());
            if response.clicked() {
                form.version = version;
            }
            ui.add_space(6.0);
        }
        ui.add_space(4.0);
        ui.with_layout(
            eframe::egui::Layout::right_to_left(eframe::egui::Align::Center),
            |ui| {
                if crate::widgets::primary_button(ui, "Choose file and export").clicked() {
                    export = true;
                }
                if crate::widgets::secondary_button(ui, "Cancel").clicked() {
                    cancel = true;
                }
            },
        );
    });
    if !keep || cancel {
        return false;
    }
    if export {
        app.export_gedcom(form.version);
        return false;
    }
    true
}

fn modal_confirm_delete(app: &mut KinoraApp, ctx: &eframe::egui::Context, person: &str) -> bool {
    let c = colors(app);
    let name = app
        .project
        .person(person)
        .map(|p| p.display_name())
        .unwrap_or_else(|| "this person".to_string());
    let mut delete = false;
    let mut cancel = false;
    let keep = window(ctx, "Delete person", 420.0, |ui| {
        ui.set_width(380.0);
        ui.label(
            eframe::egui::RichText::new(format!("Delete {name}?"))
                .size(16.0)
                .family(crate::theme::serif())
                .color(c.text),
        );
        ui.add_space(4.0);
        ui.label(
            eframe::egui::RichText::new(
                "The person will be removed from every family. This cannot be undone except with Ctrl Z.",
            )
            .size(11.5)
            .color(c.muted),
        );
        ui.add_space(10.0);
        ui.with_layout(
            eframe::egui::Layout::right_to_left(eframe::egui::Align::Center),
            |ui| {
                if crate::widgets::danger_button(ui, "Delete person", &c).clicked() {
                    delete = true;
                }
                if crate::widgets::secondary_button(ui, "Cancel").clicked() {
                    cancel = true;
                }
            },
        );
    });
    if !keep || cancel {
        return false;
    }
    if delete {
        app.delete_person(person.to_string());
        return false;
    }
    true
}

fn modal_merge(app: &mut KinoraApp, ctx: &eframe::egui::Context, keep: &str, remove: &str) -> bool {
    let c = colors(app);
    let keep_name = app
        .project
        .person(keep)
        .map(|p| p.display_name())
        .unwrap_or_else(|| keep.to_string());
    let remove_name = app
        .project
        .person(remove)
        .map(|p| p.display_name())
        .unwrap_or_else(|| remove.to_string());
    let mut merge = false;
    let mut cancel = false;
    let keep_open = window(ctx, "Merge duplicate people", 460.0, |ui| {
        ui.set_width(420.0);
        ui.label(
            eframe::egui::RichText::new("Review before merging")
                .size(16.0)
                .family(crate::theme::serif())
                .color(c.text),
        );
        ui.add_space(4.0);
        ui.label(
            eframe::egui::RichText::new(format!(
                "{keep_name} and {remove_name} will become one person. Events, notes, media and family links are combined."
            ))
            .size(11.5)
            .color(c.muted),
        );
        ui.add_space(10.0);
        ui.with_layout(
            eframe::egui::Layout::right_to_left(eframe::egui::Align::Center),
            |ui| {
                if crate::widgets::primary_button(ui, "Merge").clicked() {
                    merge = true;
                }
                if crate::widgets::secondary_button(ui, "Cancel").clicked() {
                    cancel = true;
                }
            },
        );
    });
    if !keep_open || cancel {
        return false;
    }
    if merge {
        app.mutate(|project| {
            project.merge_people(keep, remove);
        });
        app.toast("People merged");
        return false;
    }
    true
}

fn modal_new_project(
    app: &mut KinoraApp,
    ctx: &eframe::egui::Context,
    title: &mut String,
    sample: &mut bool,
) -> bool {
    let c = colors(app);
    let mut create = false;
    let mut cancel = false;
    let keep = window(ctx, "New project", 460.0, |ui| {
        ui.set_width(420.0);
        field(ui, &c, "Project title", title, "My family tree");
        ui.add_space(6.0);
        ui.checkbox(
            sample,
            eframe::egui::RichText::new("Start with the Lindqvist sample tree").size(12.0),
        );
        ui.label(
            eframe::egui::RichText::new(
                "Starting a new project replaces the open tree. Save first if you need it.",
            )
            .size(10.5)
            .color(c.faint),
        );
        ui.add_space(6.0);
        ui.with_layout(
            eframe::egui::Layout::right_to_left(eframe::egui::Align::Center),
            |ui| {
                if crate::widgets::primary_button(ui, "Create project").clicked() {
                    create = true;
                }
                if crate::widgets::secondary_button(ui, "Cancel").clicked() {
                    cancel = true;
                }
            },
        );
    });
    if !keep || cancel {
        return false;
    }
    if create {
        app.new_project(title, *sample);
        return false;
    }
    true
}

fn modal_about(app: &mut KinoraApp, ctx: &eframe::egui::Context) -> bool {
    let c = colors(app);
    let mut cancel = false;
    let keep = window(ctx, "About Kinora", 500.0, |ui| {
        ui.set_width(460.0);
        ui.horizontal(|ui| {
            let (rect, _) = ui.allocate_exact_size(
                eframe::egui::Vec2::splat(58.0),
                eframe::egui::Sense::hover(),
            );
            app.brand.paint_icon(ui.painter(), rect);
            ui.add_space(6.0);
            ui.vertical(|ui| {
                ui.label(
                    eframe::egui::RichText::new("Kinora")
                        .size(30.0)
                        .family(crate::theme::serif())
                        .color(c.text),
                );
                ui.label(
                    eframe::egui::RichText::new(format!("Version {}", kinora_core::VERSION))
                        .size(11.0)
                        .color(c.muted),
                );
            });
        });
        ui.add_space(8.0);
        ui.label(
            eframe::egui::RichText::new(
                "A native, local-first genealogy workbench. One pure-Rust interface for macOS, Windows, Linux and the browser.",
            )
            .size(12.0)
            .color(c.text),
        );
        ui.add_space(6.0);
        ui.label(
            eframe::egui::RichText::new(
                "Open source under MIT OR Apache-2.0. Your files stay on your machine; the browser build keeps projects in local storage until you download them.",
            )
            .size(11.0)
            .color(c.muted),
        );
        ui.add_space(8.0);
        ui.label(
            eframe::egui::RichText::new("Built with Rust · egui · WebAssembly")
                .size(10.0)
                .color(c.faint),
        );
        ui.add_space(4.0);
        ui.with_layout(
            eframe::egui::Layout::right_to_left(eframe::egui::Align::Center),
            |ui| {
                if crate::widgets::secondary_button(ui, "Close").clicked() {
                    cancel = true;
                }
            },
        );
    });
    keep && !cancel
}

fn modal_shortcuts(app: &mut KinoraApp, ctx: &eframe::egui::Context) -> bool {
    let c = colors(app);
    let mut cancel = false;
    let keep = window(ctx, "Keyboard shortcuts", 520.0, |ui| {
        ui.set_width(480.0);
        for (keys, action) in [
            ("Ctrl K", "Command palette"),
            ("Ctrl N", "New person"),
            ("Ctrl Shift N", "New project"),
            ("Ctrl O", "Open project or GEDCOM"),
            ("Ctrl S", "Save project"),
            ("Ctrl Shift S", "Save as"),
            ("Ctrl Z", "Undo"),
            ("Ctrl Y", "Redo"),
            ("F", "Fit chart (on Charts)"),
            ("Esc", "Close dialog or palette"),
            ("/ ", "Focus the people list"),
        ] {
            ui.horizontal(|ui| {
                ui.add_sized(
                    [120.0, 20.0],
                    eframe::egui::Label::new(
                        eframe::egui::RichText::new(keys)
                            .size(11.0)
                            .monospace()
                            .color(c.accent),
                    ),
                );
                ui.label(eframe::egui::RichText::new(action).size(11.5).color(c.text));
            });
        }
        ui.add_space(6.0);
        ui.label(
            eframe::egui::RichText::new(
                "Charts: drag to pan, scroll to zoom, click to select, double-click to open.",
            )
            .size(10.5)
            .color(c.faint),
        );
        ui.add_space(4.0);
        ui.with_layout(
            eframe::egui::Layout::right_to_left(eframe::egui::Align::Center),
            |ui| {
                if crate::widgets::secondary_button(ui, "Close").clicked() {
                    cancel = true;
                }
            },
        );
    });
    keep && !cancel
}

/// Apply a person form, creating or updating the person and their birth/death.
pub fn apply_person_form(app: &mut KinoraApp, form: &PersonForm) {
    let birth = if form.birth_date.trim().is_empty() {
        None
    } else {
        Some(KinDate::parse(&form.birth_date))
    };
    let death = if form.death_date.trim().is_empty() {
        None
    } else {
        Some(KinDate::parse(&form.death_date))
    };
    let tags: Vec<String> = form
        .tags
        .split(',')
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .collect();
    let name = Name {
        given: form.given.trim().to_string(),
        middle: form.middle.trim().to_string(),
        surname: form.surname.trim().to_string(),
        prefix: form.prefix.trim().to_string(),
        suffix: form.suffix.trim().to_string(),
        nickname: form.nickname.trim().to_string(),
        note: String::new(),
    };

    let id = app.mutate(|project| {
        let id = if let Some(id) = &form.id {
            id.clone()
        } else {
            let id = project.next_person_id();
            let mut person = Person::new(id.clone(), name.clone(), form.sex);
            person.notes = form.notes.clone();
            person.tags = tags.clone();
            person.private = form.private;
            person.living = form.living;
            project.people.insert(id.clone(), person);
            id
        };
        if let Some(person) = project.people.get_mut(&id) {
            if person.names.is_empty() {
                person.names.push(name.clone());
            } else {
                let primary = &mut person.names[0];
                *primary = name.clone();
            }
            person.sex = form.sex;
            person.private = form.private;
            person.living = form.living;
            person.notes = form.notes.clone();
            person.tags = tags.clone();
            person.modified = kinora_core::now_iso();
        }

        let birth_place = project.ensure_place(&form.birth_place);
        let death_place = project.ensure_place(&form.death_place);
        update_core_event(project, &id, EventKind::Birth, birth, birth_place);
        update_core_event(project, &id, EventKind::Death, death, death_place);

        if let Some(person) = project.people.get_mut(&id) {
            if form.living.is_none() {
                if person.death().is_some() {
                    person.living = Some(false);
                } else if form.id.is_none() {
                    person.living = Some(true);
                }
            }
        }
        if project.meta.home_person.is_none() {
            project.meta.home_person = Some(id.clone());
        }
        id
    });
    app.selected = Some(id.clone());
    app.view = crate::app::View::Person;
    app.toast(if form.id.is_some() {
        "Person updated"
    } else {
        "Person added"
    });
}

fn update_core_event(
    project: &mut kinora_core::Project,
    person: &str,
    kind: EventKind,
    date: Option<KinDate>,
    place: Option<String>,
) {
    let Some(person_ref) = project.people.get(person) else {
        return;
    };
    let existing = person_ref
        .events
        .iter()
        .find(|e| e.kind == kind)
        .map(|e| e.id.clone());
    match (existing, date, place) {
        (Some(event_id), None, None) => {
            project.delete_event(&event_id);
        }
        (Some(event_id), date, place) => {
            if let Some((event, _)) = project.event_mut(&event_id) {
                if let Some(date) = date {
                    event.date = date;
                }
                if place.is_some() {
                    event.place = place;
                }
            }
        }
        (None, Some(date), place) => {
            let mut event = Event::new("", kind, date);
            event.place = place;
            project.add_event(person, event);
        }
        (None, None, _) => {}
    }
}

/// Apply an event form.
pub fn apply_event_form(app: &mut KinoraApp, form: &EventForm) {
    app.mutate(|project| {
        let date = KinDate::parse(&form.date);
        let place = project.ensure_place(&form.place);
        let source = form.source.clone();
        let page = form.citation_page.clone();
        if let Some(event_id) = &form.editing {
            if let Some((event, _)) = project.event_mut(event_id) {
                event.kind = form.kind;
                event.other_label = form.other_label.clone();
                event.date = date;
                event.place = place;
                event.description = form.description.clone();
                event.confidence = form.confidence;
                event.private = form.private;
                event.citations.clear();
                if let Some(source) = source {
                    event.citations.push(kinora_core::Citation {
                        source,
                        page,
                        quality: form.confidence,
                        note: String::new(),
                    });
                }
            }
        } else {
            let mut event = Event::new("", form.kind, date);
            event.other_label = form.other_label.clone();
            event.place = place;
            event.description = form.description.clone();
            event.confidence = form.confidence;
            event.private = form.private;
            if let Some(source) = source {
                event.citations.push(kinora_core::Citation {
                    source,
                    page,
                    quality: form.confidence,
                    note: String::new(),
                });
            }
            project.add_event(&form.owner, event);
        }
    });
    app.toast("Event saved");
}

/// Apply a relative form: create the person and the relationship in one step.
pub fn apply_relative_form(app: &mut KinoraApp, form: &RelativeForm) {
    app.mutate(|project| {
        let name = Name::new(&form.given, &form.surname);
        let id = project.create_person(name, form.sex);
        if !form.birth_date.trim().is_empty() {
            let mut event = Event::new("", EventKind::Birth, KinDate::parse(&form.birth_date));
            event.place = project.ensure_place(&form.birth_place);
            project.add_event(&id, event);
        }
        if project
            .people
            .get(&id)
            .map(|p| p.death().is_none())
            .unwrap_or(false)
        {
            if let Some(person) = project.people.get_mut(&id) {
                person.living = Some(true);
            }
        }
        match form.kind {
            RelativeKind::Parent => {
                project.add_parent(&form.anchor, &id, kinora_core::ParentKind::Biological);
            }
            RelativeKind::Partner => {
                project.ensure_union(&form.anchor, &id);
            }
            RelativeKind::Child => {
                project.add_child(&form.anchor, &id);
            }
            RelativeKind::Sibling => {
                let family = project
                    .person(&form.anchor)
                    .and_then(|p| p.famc.first().cloned());
                if let Some(family) = family {
                    project.attach_child(&family, &id);
                } else {
                    let family_id = project.next_family_id();
                    let mut family = kinora_core::Family::new(family_id.clone());
                    family.children = vec![form.anchor.clone(), id.clone()];
                    project.families.insert(family_id.clone(), family);
                    for child in [&form.anchor, &id] {
                        if let Some(person) = project.people.get_mut(child) {
                            person.famc.push(family_id.clone());
                        }
                    }
                }
            }
        }
        if project.meta.home_person.is_none() {
            project.meta.home_person = Some(id.clone());
        }
        id
    });
    let name = format!("{} {}", form.given, form.surname)
        .trim()
        .to_string();
    app.toast(if name.is_empty() {
        "Relative added".to_string()
    } else {
        format!("Added {name}")
    });
}

/// Apply a place form.
pub fn apply_place_form(app: &mut KinoraApp, form: &PlaceForm) {
    let latitude = form.latitude.trim().parse::<f64>().ok();
    let longitude = form.longitude.trim().parse::<f64>().ok();
    app.mutate(|project| {
        if let Some(id) = &form.id {
            if let Some(place) = project.places.get_mut(id) {
                place.name = form.name.trim().to_string();
                place.region = form.region.trim().to_string();
                place.country = form.country.trim().to_string();
                place.latitude = latitude;
                place.longitude = longitude;
                place.notes = form.notes.clone();
            }
        } else {
            let mut place = Place::new("", &form.name);
            place.region = form.region.trim().to_string();
            place.country = form.country.trim().to_string();
            place.latitude = latitude;
            place.longitude = longitude;
            place.notes = form.notes.clone();
            project.add_place(place);
        }
    });
    app.toast("Place saved");
}

/// Apply a source form.
pub fn apply_source_form(app: &mut KinoraApp, form: &SourceForm) {
    app.mutate(|project| {
        if let Some(id) = &form.id {
            if let Some(source) = project.sources.get_mut(id) {
                source.title = form.title.trim().to_string();
                source.author = form.author.trim().to_string();
                source.publication = form.publication.trim().to_string();
                source.repository = form.repository.trim().to_string();
                source.url = form.url.trim().to_string();
                source.notes = form.notes.clone();
                source.person = form.person.clone();
            }
        } else {
            let mut source = Source::new("", &form.title);
            source.author = form.author.trim().to_string();
            source.publication = form.publication.trim().to_string();
            source.repository = form.repository.trim().to_string();
            source.url = form.url.trim().to_string();
            source.notes = form.notes.clone();
            source.person = form.person.clone();
            project.add_source(source);
        }
    });
    app.toast("Source saved");
}

/// Apply a media form.
pub fn apply_media_form(app: &mut KinoraApp, form: &MediaForm) {
    let tags: Vec<String> = form
        .tags
        .split(',')
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .collect();
    app.mutate(|project| {
        if let Some(id) = &form.id {
            if let Some(media) = project.media.get_mut(id) {
                media.title = form.title.trim().to_string();
                media.path = form.path.trim().to_string();
                media.kind = form.kind;
                media.caption = form.caption.clone();
                media.tags = tags.clone();
                media.people = form.people.clone();
            }
        } else {
            let mut media = Media::new("", &form.title, form.kind);
            media.path = form.path.trim().to_string();
            media.caption = form.caption.clone();
            media.tags = tags;
            media.people = form.people.clone();
            project.add_media(media);
        }
    });
    app.toast("Media saved");
}

/// Apply a research task form.
pub fn apply_task_form(app: &mut KinoraApp, form: &TaskForm) {
    app.mutate(|project| {
        if let Some(id) = &form.id {
            if let Some(task) = project.research.iter_mut().find(|t| &t.id == id) {
                task.title = form.title.trim().to_string();
                task.detail = form.detail.clone();
                task.person = form.person.clone();
                task.status = form.status;
                task.priority = form.priority;
                task.due = form.due.clone();
            }
        } else {
            let mut task = ResearchTask::new("", &form.title);
            task.detail = form.detail.clone();
            task.person = form.person.clone();
            task.status = form.status;
            task.priority = form.priority;
            task.due = form.due.clone();
            project.add_task(task);
        }
    });
    app.toast("Research task saved");
}

/// Event owner descriptor used by the UI when opening an event editor.
pub fn owner_for(owner: &EventOwner) -> (String, bool) {
    match owner {
        EventOwner::Person(id) => (id.clone(), false),
        EventOwner::Family(id) => (id.clone(), true),
    }
}
