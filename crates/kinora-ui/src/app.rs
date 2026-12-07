//! The application shell: panels, navigation, command palette and actions.

use std::time::Duration;

use web_time::Instant;

use eframe::egui::{
    self, Align, Align2, Color32, Frame, Id, KeyboardShortcut, Layout, Margin, Modifiers, Order,
    RichText, Sense, Stroke, Vec2,
};
use kinora_core::{
    relation::relation, ChartKind, Project, ReportKind as CoreReportKind, Sex, TaskStatus,
};

use crate::forms::{self, MediaForm, Modal, PersonForm, PlaceForm, SourceForm, TaskForm};
use crate::i18n::{self, Language};
use crate::library::Library;
use crate::platform::Platform;
use crate::theme::{self, Colors};
use crate::views;
use crate::widgets;
use crate::widgets::Icon;

#[derive(Clone, Debug)]
pub enum WelcomeDialog {
    NewTree { title: String, sample: bool },
    Rename { id: String, title: String },
    Delete { id: String },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum View {
    Home,
    People,
    Person,
    Charts,
    Timeline,
    Places,
    Sources,
    Media,
    Research,
    Reports,
    Statistics,
    Settings,
}

impl View {
    pub const NAV: [View; 10] = [
        View::Home,
        View::People,
        View::Charts,
        View::Timeline,
        View::Places,
        View::Sources,
        View::Media,
        View::Research,
        View::Reports,
        View::Statistics,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Home => "Home",
            Self::People => "People",
            Self::Person => "Person",
            Self::Charts => "Charts",
            Self::Timeline => "Timeline",
            Self::Places => "Places",
            Self::Sources => "Sources",
            Self::Media => "Media",
            Self::Research => "Research",
            Self::Reports => "Reports",
            Self::Statistics => "Statistics",
            Self::Settings => "Settings",
        }
    }

    pub fn label_in(self, lang: Language) -> &'static str {
        let key = match self {
            Self::Home => "nav.home",
            Self::People => "nav.people",
            Self::Person => "nav.people",
            Self::Charts => "nav.charts",
            Self::Timeline => "nav.timeline",
            Self::Places => "nav.places",
            Self::Sources => "nav.sources",
            Self::Media => "nav.media",
            Self::Research => "nav.research",
            Self::Reports => "nav.reports",
            Self::Statistics => "nav.statistics",
            Self::Settings => "nav.settings",
        };
        i18n::tr(lang, key)
    }

    pub fn glyph(self) -> &'static str {
        match self {
            Self::Home => "house",
            Self::People => "users",
            Self::Person => "user-round",
            Self::Charts => "network",
            Self::Timeline => "list-tree",
            Self::Places => "map-pin",
            Self::Sources => "book-open",
            Self::Media => "image",
            Self::Research => "notebook-pen",
            Self::Reports => "file-text",
            Self::Statistics => "chart-pie",
            Self::Settings => "settings",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PeopleSort {
    Name,
    Born,
    Recent,
}

impl PeopleSort {
    pub fn label(self) -> &'static str {
        match self {
            Self::Name => "Name",
            Self::Born => "Birth year",
            Self::Recent => "Recently edited",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PeopleFilter {
    All,
    Living,
    Deceased,
    Private,
}

impl PeopleFilter {
    pub fn label(self) -> &'static str {
        match self {
            Self::All => "Everyone",
            Self::Living => "Living",
            Self::Deceased => "Deceased",
            Self::Private => "Private",
        }
    }
}

#[derive(Clone, Debug)]
pub struct Command {
    pub label: String,
    pub hint: String,
    pub glyph: &'static str,
    pub action: Action,
}

#[derive(Clone, Debug)]
pub enum Action {
    NewPerson,
    NewProject,
    Open,
    Save,
    SaveAs,
    Import,
    ExportGedcom,
    ExportJson,
    Undo,
    Redo,
    AddPlace,
    AddSource,
    AddMedia,
    AddTask,
    View(View),
    SelectPerson(String),
    SelectPlace(String),
    SelectSource(String),
    SelectMedia(String),
    SetHome,
    Settings,
    About,
    Shortcuts,
    ToggleTheme,
}

pub struct History {
    undo: Vec<Project>,
    redo: Vec<Project>,
}

impl History {
    fn new() -> Self {
        Self {
            undo: Vec::new(),
            redo: Vec::new(),
        }
    }

    pub fn checkpoint(&mut self, project: &Project) {
        if self.undo.last() == Some(project) {
            return;
        }
        self.undo.push(project.clone());
        if self.undo.len() > 60 {
            self.undo.remove(0);
        }
        self.redo.clear();
    }

    fn undo(&mut self, current: &mut Project) -> bool {
        let Some(previous) = self.undo.pop() else {
            return false;
        };
        self.redo.push(std::mem::replace(current, previous));
        true
    }

    fn redo(&mut self, current: &mut Project) -> bool {
        let Some(next) = self.redo.pop() else {
            return false;
        };
        self.undo.push(std::mem::replace(current, next));
        true
    }

    pub fn can_undo(&self) -> bool {
        !self.undo.is_empty()
    }

    pub fn can_redo(&self) -> bool {
        !self.redo.is_empty()
    }

    fn clear(&mut self) {
        self.undo.clear();
        self.redo.clear();
    }
}

pub struct KinoraApp {
    pub project: Project,
    pub brand: crate::brand::Brand,
    pub platform: Box<dyn Platform>,
    pub view: View,
    pub selected: Option<String>,
    pub inspector_open: bool,
    pub search: String,
    pub people_search: String,
    pub palette_open: bool,
    pub palette_query: String,
    pub palette_index: usize,
    pub palette_focus: bool,
    pub modal: Option<Modal>,
    pub history: History,
    pub dirty: bool,
    pub path: Option<String>,
    pub last_autosave: Instant,
    pub toast: Option<(String, Instant)>,
    pub chart: views::charts::ChartState,
    pub people_sort: PeopleSort,
    pub people_filter: PeopleFilter,
    pub place_selected: Option<String>,
    pub source_selected: Option<String>,
    pub media_selected: Option<String>,
    pub report_kind: CoreReportKind,
    pub report_focus: Option<String>,
    pub timeline_focus: bool,
    pub system_dark: bool,
    pub language: Language,
    pub language_explicit: bool,
    pub library: Library,
    pub active_project: Option<String>,
    pub welcome: bool,
    pub welcome_dialog: Option<WelcomeDialog>,
    pub reset_scroll: bool,
    pub fade: f32,
    last_view: Option<View>,
    style_key: String,
    window_title: String,
    pending_pick: bool,
    demo: bool,
}

impl KinoraApp {
    pub fn new(cc: &eframe::CreationContext<'_>, initial: Option<String>) -> Self {
        crate::lucide::install(&cc.egui_ctx);
        let brand = crate::brand::Brand::load(&cc.egui_ctx);
        let system_dark = matches!(cc.egui_ctx.system_theme(), Some(egui::Theme::Dark));

        #[cfg(target_arch = "wasm32")]
        let mut platform: Box<dyn Platform> = crate::platform::web();
        #[cfg(not(target_arch = "wasm32"))]
        let mut platform: Box<dyn Platform> = crate::platform::native();

        let mut library = Library::load(platform.as_ref());
        let mut project = kinora_core::demo::starter_project("My family tree");
        let mut path = None;
        let mut demo = false;
        let mut welcome = true;
        let mut active_project = None;

        // A file passed on the command line is copied into the library and
        // opened straight away.
        if let Some(initial) = initial {
            if let Some(file) = platform.read_path(&initial) {
                if let Ok(parsed) = parse_project(&file.name, &file.text) {
                    let path_ref = file.path.as_deref();
                    let id = library
                        .find(path_ref, &parsed.meta.title)
                        .map(|entry| entry.id.clone())
                        .unwrap_or_else(|| library.new_id());
                    if let Ok(json) = parsed.to_json() {
                        Library::write(platform.as_mut(), &id, &json);
                    }
                    library.touch(&id, &parsed.meta.title, parsed.people.len());
                    library.set_source(&id, path_ref);
                    library.save(platform.as_mut());
                    active_project = Some(id);
                    project = parsed;
                    path = file.path.clone();
                    demo = false;
                    welcome = false;
                }
            }
        }

        // Migrate a tree saved by an older single-project build.
        if library.entries.is_empty() {
            if let Some(text) = platform.load_autosave() {
                if let Ok(parsed) = kinora_core::Project::from_json(&text) {
                    let id = library.new_id();
                    Library::write(platform.as_mut(), &id, &text);
                    library.touch(&id, &parsed.meta.title, parsed.people.len());
                    library.save(platform.as_mut());
                    project = parsed;
                    demo = false;
                }
            }
        }

        let stored_language = platform.store_get("ui.language");
        let language = stored_language
            .as_deref()
            .map(Language::from_code)
            .unwrap_or_else(|| Language::from_code(&project.settings.language));

        let inspector_open = project.settings.inspector_open;
        let selected = project
            .meta
            .home_person
            .clone()
            .or_else(|| project.people.keys().next().cloned());

        let mut app = Self {
            project,
            language,
            language_explicit: stored_language.is_some(),
            brand,
            platform,
            view: View::Home,
            selected,
            inspector_open,
            search: String::new(),
            people_search: String::new(),
            palette_open: false,
            palette_query: String::new(),
            palette_index: 0,
            palette_focus: false,
            modal: None,
            history: History::new(),
            dirty: false,
            path,
            last_autosave: Instant::now(),
            toast: None,
            chart: views::charts::ChartState::default(),
            people_sort: PeopleSort::Name,
            people_filter: PeopleFilter::All,
            place_selected: None,
            source_selected: None,
            media_selected: None,
            report_kind: CoreReportKind::FamilyGroup,
            report_focus: None,
            timeline_focus: false,
            system_dark,
            library,
            active_project,
            welcome,
            welcome_dialog: None,
            reset_scroll: true,
            fade: 1.0,
            last_view: None,
            style_key: String::new(),
            window_title: String::new(),
            pending_pick: false,
            demo,
        };
        app.apply_style(&cc.egui_ctx);
        app.sync_title(&cc.egui_ctx);
        app
    }

    pub fn lang(&self) -> Language {
        self.language
    }

    pub fn t(&self, key: &str) -> &'static str {
        i18n::tr(self.lang(), key)
    }

    pub fn set_language(&mut self, language: Language) {
        if self.project.settings.language == language.code() {
            return;
        }
        self.language = language;
        self.language_explicit = true;
        self.project.settings.language = language.code().to_string();
        self.platform.store_set("ui.language", language.code());
        if self.active_project.is_some() {
            self.dirty = true;
        }
    }

    /// Load one tree from the library and make it the active project.
    pub fn open_library_project(&mut self, id: &str) {
        let Some(text) = Library::read(self.platform.as_ref(), id) else {
            self.toast("That family tree could not be read");
            return;
        };
        match kinora_core::Project::from_json(&text) {
            Ok(project) => {
                if !self.language_explicit {
                    self.language = Language::from_code(&project.settings.language);
                }
                self.project = project;
                self.active_project = Some(id.to_string());
                self.welcome = false;
                self.reset_scroll = true;
                self.view = View::Home;
                self.selected = self.home_id();
                self.history.clear();
                self.dirty = false;
                self.path = None;
                self.demo = false;
                self.welcome_dialog = None;
                self.sync_title_from_app();
            }
            Err(error) => self.toast(format!("Could not open the family tree: {error}")),
        }
    }

    /// Create a tree, store it in the library and open it.
    pub fn create_library_project(&mut self, title: &str, sample: bool) {
        let mut project = if sample {
            kinora_core::demo::demo_project()
        } else {
            kinora_core::demo::starter_project(title)
        };
        let title = title.trim();
        if !title.is_empty() {
            project.meta.title = title.to_string();
        }
        project.settings.language = self.language.code().to_string();
        let id = self.library.new_id();
        if let Ok(json) = project.to_json() {
            Library::write(self.platform.as_mut(), &id, &json);
        }
        self.library
            .touch(&id, &project.meta.title, project.people.len());
        self.library.save(self.platform.as_mut());
        self.active_project = Some(id);
        self.project = project;
        self.welcome = false;
        self.reset_scroll = true;
        self.welcome_dialog = None;
        self.view = View::Home;
        self.selected = self.home_id();
        self.history.clear();
        self.dirty = false;
        self.path = None;
        self.demo = sample;
        self.sync_title_from_app();
    }

    /// Write the active tree back into the library index.
    pub fn persist_library_project(&mut self) {
        let Some(id) = self.active_project.clone() else {
            return;
        };
        if let Ok(json) = self.project.to_json() {
            Library::write(self.platform.as_mut(), &id, &json);
            self.library
                .touch(&id, &self.project.meta.title, self.project.people.len());
            self.library.save(self.platform.as_mut());
        }
    }

    pub fn close_library_project(&mut self) {
        self.persist_library_project();
        self.welcome = true;
        self.reset_scroll = true;
        self.active_project = None;
        self.dirty = false;
        self.welcome_dialog = None;
        self.sync_title_from_app();
    }

    pub fn rename_library_project(&mut self, id: &str, title: &str) {
        let title = title.trim();
        if title.is_empty() {
            return;
        }
        if let Some(text) = Library::read(self.platform.as_ref(), id) {
            if let Ok(mut project) = kinora_core::Project::from_json(&text) {
                project.meta.title = title.to_string();
                if let Ok(json) = project.to_json() {
                    Library::write(self.platform.as_mut(), id, &json);
                }
            }
        }
        self.library.rename(id, title);
        self.library.save(self.platform.as_mut());
        if self.active_project.as_deref() == Some(id) {
            self.project.meta.title = title.to_string();
            self.sync_title_from_app();
        }
        self.welcome_dialog = None;
    }

    pub fn delete_library_project(&mut self, id: &str) {
        self.library.delete(self.platform.as_mut(), id);
        if self.active_project.as_deref() == Some(id) {
            self.active_project = None;
            self.welcome = true;
            self.dirty = false;
        }
        self.welcome_dialog = None;
    }

    pub fn mutate<R>(&mut self, f: impl FnOnce(&mut Project) -> R) -> R {
        self.history.checkpoint(&self.project);
        let output = f(&mut self.project);
        self.project.touch();
        self.dirty = true;
        output
    }

    pub fn checkpoint(&mut self) {
        self.history.checkpoint(&self.project);
        self.dirty = true;
    }

    pub fn toast(&mut self, message: impl Into<String>) {
        self.toast = Some((message.into(), Instant::now()));
    }

    pub fn home_id(&self) -> Option<String> {
        self.project
            .meta
            .home_person
            .clone()
            .or_else(|| self.project.people.keys().next().cloned())
    }

    pub fn open_person(&mut self, id: String, navigate: bool) {
        self.selected = Some(id);
        if navigate {
            self.view = View::Person;
        }
    }

    pub fn set_home(&mut self, id: String) {
        self.mutate(|project| project.set_home(Some(&id)));
        self.toast("Home person updated");
    }

    pub fn delete_person(&mut self, id: String) {
        let name = self
            .project
            .person(&id)
            .map(|p| p.display_name())
            .unwrap_or_else(|| "person".to_string());
        self.mutate(|project| {
            project.remove_person(&id);
        });
        if self.selected.as_deref() == Some(&id) {
            self.selected = None;
        }
        self.view = View::People;
        self.toast(format!("Deleted {name}"));
    }

    pub fn new_project(&mut self, title: &str, sample: bool) {
        self.create_library_project(title, sample);
        self.inspector_open = true;
        self.toast(if sample {
            "Sample tree loaded"
        } else {
            "New family tree created"
        });
    }

    pub fn open_dialog(&mut self) {
        if let Some(file) = self
            .platform
            .open_file("Open a Kinora project or GEDCOM file")
        {
            self.load_file(file);
        } else if self.platform.is_web() {
            self.pending_pick = true;
        }
    }

    pub fn open_recent(&mut self, path: &str) {
        if let Some(file) = self.platform.read_path(path) {
            self.load_file(file);
        } else {
            self.toast("That file could not be read");
        }
    }

    pub fn load_file(&mut self, file: crate::platform::NamedText) {
        match parse_project(&file.name, &file.text) {
            Ok(project) => {
                if !self.language_explicit {
                    self.language = Language::from_code(&project.settings.language);
                }
                let people = project.people.len();
                let path_ref = file.path.as_deref();
                let id = self
                    .library
                    .find(path_ref, &project.meta.title)
                    .map(|entry| entry.id.clone())
                    .unwrap_or_else(|| self.library.new_id());
                if let Ok(json) = project.to_json() {
                    Library::write(self.platform.as_mut(), &id, &json);
                }
                self.library.touch(&id, &project.meta.title, people);
                self.library.set_source(&id, path_ref);
                self.library.save(self.platform.as_mut());
                self.active_project = Some(id);
                self.reset_scroll = true;
                self.project = project;
                self.project.settings.language = self.language.code().to_string();
                self.selected = self.home_id();
                self.view = View::Home;
                self.welcome = false;
                self.history.clear();
                self.dirty = false;
                self.path = file.path.clone();
                self.demo = false;
                if let Some(path) = &file.path {
                    self.platform.remember(path, &self.project.meta.title);
                }
                self.sync_title_from_app();
                self.toast(format!(
                    "Opened {} · {people} people",
                    self.project.meta.title
                ));
            }
            Err(error) => self.toast(format!("Could not open file: {error}")),
        }
    }

    pub fn save_project(&mut self, save_as: bool) {
        let Ok(json) = self.project.to_json() else {
            self.toast("Could not serialize this project");
            return;
        };
        if !save_as && !self.platform.is_web() {
            if let Some(path) = self.path.clone() {
                if self.platform.save_path(&path, &json) {
                    self.dirty = false;
                    self.toast("Saved");
                    return;
                }
            }
        }
        let suggested = format!("{}.kin", slug(&self.project.meta.title));
        if let Some(path) = self
            .platform
            .save_file("Save Kinora project", &suggested, &json)
        {
            self.dirty = false;
            self.path = Some(path.clone());
            if !self.platform.is_web() {
                self.platform.remember(&path, &self.project.meta.title);
            }
            self.toast("Saved");
        }
    }

    pub fn export_json(&mut self) {
        let Ok(json) = self.project.to_json() else {
            return;
        };
        let suggested = format!("{}.json", slug(&self.project.meta.title));
        if self
            .platform
            .save_file("Export project as JSON", &suggested, &json)
            .is_some()
        {
            self.toast("JSON exported");
        }
    }

    pub fn export_gedcom(&mut self, version: kinora_gedcom::GedcomVersion) {
        let gedcom = kinora_gedcom::to_gedcom(&self.project, version);
        let suggested = format!("{}.ged", slug(&self.project.meta.title));
        if self
            .platform
            .save_file(
                &format!("Export GEDCOM {}", version.label()),
                &suggested,
                &gedcom,
            )
            .is_some()
        {
            self.toast(format!("GEDCOM {} exported", version.label()));
        }
    }

    pub fn toggle_inspector(&mut self) {
        self.inspector_open = !self.inspector_open;
        self.project.settings.inspector_open = self.inspector_open;
        self.dirty = true;
    }

    pub fn toggle_sidebar(&mut self) {
        self.project.settings.sidebar_open = !self.project.settings.sidebar_open;
        self.dirty = true;
    }

    pub fn toggle_theme(&mut self) {
        let dark = theme::effective_theme(self.project.settings.theme, self.system_dark)
            == theme::EffectiveTheme::Dark;
        self.project.settings.theme = if dark {
            kinora_core::ThemeMode::Light
        } else {
            kinora_core::ThemeMode::Dark
        };
        self.dirty = true;
    }

    pub fn run_action(&mut self, action: Action, ctx: &egui::Context) {
        match action {
            Action::NewPerson => {
                self.modal = Some(Modal::Person(PersonForm::new()));
            }
            Action::NewProject => {
                self.modal = Some(Modal::NewProject {
                    title: "Untitled tree".to_string(),
                    sample: false,
                });
            }
            Action::Open => self.open_dialog(),
            Action::Save => self.save_project(false),
            Action::SaveAs => self.save_project(true),
            Action::Import => self.open_dialog(),
            Action::ExportGedcom => {
                self.modal = Some(Modal::ExportGedcom(forms::ExportGedcomForm::default()));
            }
            Action::ExportJson => self.export_json(),
            Action::Undo => {
                if self.history.undo(&mut self.project) {
                    self.dirty = true;
                    self.toast("Undone");
                }
            }
            Action::Redo => {
                if self.history.redo(&mut self.project) {
                    self.dirty = true;
                    self.toast("Redone");
                }
            }
            Action::AddPlace => {
                self.modal = Some(Modal::Place(PlaceForm::default()));
            }
            Action::AddSource => {
                self.modal = Some(Modal::Source(SourceForm::default()));
            }
            Action::AddMedia => {
                self.modal = Some(Modal::Media(MediaForm::default()));
            }
            Action::AddTask => {
                self.modal = Some(Modal::Task(TaskForm::new(self.selected.clone())));
            }
            Action::View(view) => {
                if view == View::Person && self.selected.is_none() {
                    self.view = View::People;
                } else {
                    self.view = view;
                }
            }
            Action::SelectPerson(id) => {
                self.open_person(id, true);
            }
            Action::SelectPlace(id) => {
                self.place_selected = Some(id);
                self.view = View::Places;
            }
            Action::SelectSource(id) => {
                self.source_selected = Some(id);
                self.view = View::Sources;
            }
            Action::SelectMedia(id) => {
                self.media_selected = Some(id);
                self.view = View::Media;
            }
            Action::SetHome => {
                if let Some(id) = self.selected.clone() {
                    self.set_home(id);
                }
            }
            Action::Settings => self.view = View::Settings,
            Action::About => self.modal = Some(Modal::About),
            Action::Shortcuts => self.modal = Some(Modal::Shortcuts),
            Action::ToggleTheme => self.toggle_theme(),
        }
        ctx.request_repaint();
    }

    fn apply_style(&mut self, ctx: &egui::Context) {
        let key = format!(
            "{:?}|{:?}|{:?}|{:.3}|{}|{}|{:?}|{}|{}|{}|{:.2}",
            self.project.settings.theme,
            self.project.settings.palette,
            self.project.settings.density,
            self.project.settings.font_scale,
            self.system_dark,
            self.project.settings.accent.as_deref().unwrap_or(""),
            self.project.settings.corners,
            self.project.settings.ui_font,
            self.project.settings.display_font,
            self.project.settings.animations,
            self.project.settings.animation_speed
        );
        if key != self.style_key {
            theme::apply(ctx, &self.project.settings, self.system_dark);
            widgets::set_palette(ctx, self.project.settings.palette);
            self.style_key = key;
        }
    }

    fn sync_title(&mut self, ctx: &egui::Context) {
        let title = if self.welcome {
            "Kinora".to_string()
        } else {
            format!("{} — Kinora", self.project.meta.title)
        };
        if title != self.window_title {
            ctx.send_viewport_cmd(egui::ViewportCommand::Title(title.clone()));
            self.window_title = title;
        }
    }

    fn sync_title_from_app(&mut self) {
        self.window_title.clear();
    }

    fn shortcuts(&mut self, ctx: &egui::Context) {
        let command = KeyboardShortcut::new(Modifiers::COMMAND, egui::Key::K);
        if ctx.input_mut(|i| i.consume_shortcut(&command)) {
            self.palette_open = true;
            self.palette_query.clear();
            self.palette_focus = true;
            self.palette_index = 0;
        }
        let save = KeyboardShortcut::new(Modifiers::COMMAND, egui::Key::S);
        if ctx.input_mut(|i| i.consume_shortcut(&save)) {
            if ctx.input(|i| i.modifiers.shift) {
                self.save_project(true);
            } else {
                self.save_project(false);
            }
        }
        let open = KeyboardShortcut::new(Modifiers::COMMAND, egui::Key::O);
        if ctx.input_mut(|i| i.consume_shortcut(&open)) {
            self.open_dialog();
        }
        let undo = KeyboardShortcut::new(Modifiers::COMMAND, egui::Key::Z);
        if ctx.input_mut(|i| i.consume_shortcut(&undo)) && self.history.undo(&mut self.project) {
            self.dirty = true;
        }
        let redo = KeyboardShortcut::new(Modifiers::COMMAND, egui::Key::Y);
        if ctx.input_mut(|i| i.consume_shortcut(&redo)) && self.history.redo(&mut self.project) {
            self.dirty = true;
        }
        let new_person = KeyboardShortcut::new(Modifiers::COMMAND, egui::Key::N);
        if ctx.input_mut(|i| i.consume_shortcut(&new_person)) {
            self.modal = Some(Modal::Person(PersonForm::new()));
        }
        let new_project =
            KeyboardShortcut::new(Modifiers::COMMAND | Modifiers::SHIFT, egui::Key::N);
        if ctx.input_mut(|i| i.consume_shortcut(&new_project)) {
            self.modal = Some(Modal::NewProject {
                title: "Untitled tree".to_string(),
                sample: false,
            });
        }
        if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            if self.modal.is_some() {
                self.modal = None;
            } else if self.palette_open {
                self.palette_open = false;
            }
        }
        if !ctx.wants_keyboard_input() && ctx.input(|i| i.key_pressed(egui::Key::Slash)) {
            self.view = View::People;
            self.people_search.clear();
        }
    }

    fn poll_platform(&mut self) {
        if self.pending_pick {
            if let Some(file) = self.platform.poll_picked() {
                self.pending_pick = false;
                self.load_file(file);
            }
        }
    }

    fn autosave(&mut self, ctx: &egui::Context) {
        use kinora_core::AutosaveMode;

        if !self.dirty {
            return;
        }

        let due = match self.project.settings.autosave {
            AutosaveMode::OnChange => self.last_autosave.elapsed() > Duration::from_millis(350),
            AutosaveMode::Interval => {
                let seconds = self.project.settings.autosave_seconds.clamp(3, 300) as u64;
                self.last_autosave.elapsed() > Duration::from_secs(seconds)
            }
            AutosaveMode::Focus => ctx
                .input(|i| i.viewport().focused)
                .map(|focused| !focused)
                .unwrap_or(false),
        };

        if due {
            if let Ok(json) = self.project.to_json() {
                self.platform.save_autosave(&json);
                if let Some(id) = self.active_project.clone() {
                    Library::write(self.platform.as_mut(), &id, &json);
                    self.library
                        .touch(&id, &self.project.meta.title, self.project.people.len());
                    self.library.save(self.platform.as_mut());
                }
            }
            self.dirty = false;
            self.last_autosave = Instant::now();
        }
        ctx.request_repaint_after(Duration::from_millis(400));
    }

    fn draw_top(&mut self, ctx: &egui::Context, c: &Colors) {
        egui::TopBottomPanel::top("kinora-top")
            .exact_height(theme::HEADER_H)
            .frame(
                Frame::none()
                    .fill(c.panel)
                    .inner_margin(Margin::symmetric(12.0, 0.0)),
            )
            .show(ctx, |ui| {
                ui.set_width(ui.max_rect().width());
                let bar = ui.max_rect();

                if cfg!(not(target_arch = "wasm32")) {
                    let drag_rect = egui::Rect::from_min_max(
                        bar.min,
                        egui::pos2((bar.right() - 180.0).max(bar.left() + 160.0), bar.bottom()),
                    );
                    let drag = ui.interact(
                        drag_rect,
                        Id::new("kinora-titlebar-drag"),
                        Sense::click_and_drag(),
                    );
                    if drag.drag_started() {
                        ctx.send_viewport_cmd(egui::ViewportCommand::StartDrag);
                    }
                    if drag.double_clicked() {
                        let maximized = ctx.input(|i| i.viewport().maximized.unwrap_or(false));
                        ctx.send_viewport_cmd(egui::ViewportCommand::Maximized(!maximized));
                    }
                }

                let native = cfg!(not(target_arch = "wasm32"));
                let controls_left = native && self.project.settings.window_controls_left;
                let left_width = (bar.width() * 0.36).clamp(280.0, 440.0);
                let right_width = if native { 228.0 } else { 150.0 };
                let centre_width = (bar.width() * 0.30)
                    .clamp(230.0, 420.0)
                    .min((bar.width() - left_width - right_width - 40.0).max(200.0));

                let left_rect = egui::Rect::from_min_max(
                    bar.min,
                    egui::pos2(bar.left() + left_width, bar.bottom()),
                );
                ui.allocate_new_ui(egui::UiBuilder::new().max_rect(left_rect), |ui| {
                    ui.horizontal_centered(|ui| {
                        if controls_left {
                            window_controls(ui, ctx, c);
                        }
                        let (rect, _) = ui.allocate_exact_size(Vec2::splat(30.0), Sense::hover());
                        self.brand.paint_icon(ui.painter(), rect);
                        let logo = ui.add(
                            egui::Button::new(
                                RichText::new("Kinora")
                                    .family(theme::serif())
                                    .size(19.0)
                                    .color(c.text),
                            )
                            .frame(false),
                        );
                        if logo.clicked() {
                            self.view = View::Home;
                        }
                        ui.menu_button(RichText::new(self.t("header.file")).size(13.0), |ui| {
                            self.file_menu(ui);
                        });
                        ui.add_space(2.0);
                        let title_width = (ui.available_width() - 12.0).max(80.0);
                        ui.add_sized(
                            [title_width, 18.0],
                            egui::Label::new(
                                RichText::new(&self.project.meta.title)
                                    .size(12.5)
                                    .color(c.muted),
                            )
                            .truncate(),
                        )
                        .on_hover_text(&self.project.meta.title);
                    });
                });

                let centre_rect = egui::Rect::from_center_size(
                    egui::pos2(bar.center().x, bar.center().y),
                    Vec2::new(centre_width, 34.0),
                );
                ui.allocate_new_ui(egui::UiBuilder::new().max_rect(centre_rect), |ui| {
                    self.search_field(ui, c);
                });

                let right_rect = egui::Rect::from_min_max(
                    egui::pos2(bar.right() - right_width, bar.top()),
                    bar.max,
                );
                ui.allocate_new_ui(egui::UiBuilder::new().max_rect(right_rect), |ui| {
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if native && !controls_left {
                            window_controls(ui, ctx, c);
                        }
                        if widgets::painted_icon_button_enabled(
                            ui,
                            Icon::Redo,
                            "Redo (Ctrl Y)",
                            self.history.can_redo(),
                        )
                        .clicked()
                            && self.history.redo(&mut self.project)
                        {
                            self.dirty = true;
                        }
                        if widgets::painted_icon_button_enabled(
                            ui,
                            Icon::Undo,
                            "Undo (Ctrl Z)",
                            self.history.can_undo(),
                        )
                        .clicked()
                            && self.history.undo(&mut self.project)
                        {
                            self.dirty = true;
                        }
                    });
                });
            });
    }

    fn search_field(&mut self, ui: &mut egui::Ui, c: &Colors) {
        let (rect, response) = ui.allocate_exact_size(ui.available_size(), Sense::click());
        let hover = theme::anim(ui.ctx(), response.id, response.hovered());
        ui.painter().rect(
            rect,
            theme::round(999.0),
            theme::mix(c.card, c.panel_alt, hover),
            Stroke::new(
                1.0_f32,
                theme::mix(c.border, c.border_strong, hover.max(0.25)),
            ),
        );
        crate::lucide::paint(
            ui.painter(),
            egui::Rect::from_center_size(
                egui::pos2(rect.left() + 16.0, rect.center().y),
                Vec2::splat(theme::ICON_MD),
            ),
            "search",
            c.faint,
        );
        let hint = ui.painter().layout_no_wrap(
            "Search people, places and commands".to_string(),
            theme::font(12.5),
            c.faint,
        );
        ui.painter().galley(
            egui::pos2(rect.left() + 32.0, rect.center().y - hint.size().y / 2.0),
            hint,
            c.faint,
        );
        let shortcut =
            ui.painter()
                .layout_no_wrap("Ctrl K".to_string(), theme::strong_font(10.5), c.muted);
        let chip = egui::Rect::from_center_size(
            egui::pos2(
                rect.right() - shortcut.size().x / 2.0 - 14.0,
                rect.center().y,
            ),
            shortcut.size() + Vec2::new(14.0, 6.0),
        );
        ui.painter()
            .rect_filled(chip, theme::round(999.0), c.panel_alt);
        ui.painter().galley(
            egui::pos2(
                chip.center().x - shortcut.size().x / 2.0,
                chip.center().y - shortcut.size().y / 2.0,
            ),
            shortcut,
            c.muted,
        );
        if response.clicked() {
            self.palette_open = true;
            self.palette_query.clear();
            self.palette_focus = true;
        }
        response
            .on_hover_cursor(egui::CursorIcon::PointingHand)
            .on_hover_text("Search and commands (Ctrl K)");
    }

    fn file_menu(&mut self, ui: &mut egui::Ui) {
        if ui.button(self.t("welcome.back")).clicked() {
            self.close_library_project();
            ui.close_menu();
        }
        if ui.button("New family tree…").clicked() {
            self.close_library_project();
            self.welcome_dialog = Some(WelcomeDialog::NewTree {
                title: String::new(),
                sample: false,
            });
            ui.close_menu();
        }
        if ui.button("Open…").clicked() {
            self.open_dialog();
            ui.close_menu();
        }
        let recents = self.platform.recents();
        if !recents.is_empty() {
            ui.menu_button("Open recent", |ui| {
                for entry in &recents {
                    if ui.button(&entry.title).clicked() {
                        self.open_recent(&entry.path);
                        ui.close_menu();
                    }
                }
                ui.separator();
                if ui.button("Clear recent files").clicked() {
                    self.platform.forget_recents();
                    ui.close_menu();
                }
            });
        }
        ui.separator();
        if ui.button("Save").clicked() {
            self.save_project(false);
            ui.close_menu();
        }
        if ui.button("Save as…").clicked() {
            self.save_project(true);
            ui.close_menu();
        }
        ui.separator();
        if ui.button("Import GEDCOM…").clicked() {
            self.open_dialog();
            ui.close_menu();
        }
        if ui.button("Export GEDCOM…").clicked() {
            self.modal = Some(Modal::ExportGedcom(forms::ExportGedcomForm::default()));
            ui.close_menu();
        }
        if ui.button("Export JSON…").clicked() {
            self.export_json();
            ui.close_menu();
        }
        ui.separator();
        if ui.button("About Kinora").clicked() {
            self.modal = Some(Modal::About);
            ui.close_menu();
        }
        if ui.button("Keyboard shortcuts").clicked() {
            self.modal = Some(Modal::Shortcuts);
            ui.close_menu();
        }
    }

    fn draw_sidebar(&mut self, ctx: &egui::Context, c: &Colors) {
        let open = self.project.settings.sidebar_open;
        let target = if open { 224.0 } else { 64.0 };
        let width = if theme::animations() {
            ctx.animate_value_with_time(
                Id::new("kinora-sidebar-width"),
                target,
                0.16 * theme::animation_speed(),
            )
        } else {
            target
        };
        egui::SidePanel::left("kinora-nav")
            .exact_width(width)
            .resizable(false)
            .frame(
                Frame::none()
                    .fill(c.panel)
                    .inner_margin(Margin::symmetric(if open { 12.0 } else { 8.0 }, 10.0)),
            )
            .show(ctx, |ui| {
                ui.set_clip_rect(ui.max_rect());
                let lang = self.lang();

                if !open {
                    ui.vertical_centered(|ui| {
                        if widgets::icon_button(ui, "chevron-right", "Expand sidebar").clicked() {
                            self.toggle_sidebar();
                        }
                        ui.add_space(theme::GAP_SM);
                        if widgets::primary_icon_button(
                            ui,
                            "user-plus",
                            self.t("sidebar.new_person"),
                            c,
                        )
                        .clicked()
                        {
                            self.modal = Some(Modal::Person(PersonForm::new()));
                        }
                        ui.add_space(theme::GAP_SM);
                        for view in View::NAV {
                            let active = self.view == view
                                || (view == View::People && self.view == View::Person);
                            if rail_icon(ui, c, view, active, view.label_in(lang)).clicked() {
                                self.view = view;
                            }
                            ui.add_space(2.0);
                        }
                    });
                    ui.with_layout(Layout::bottom_up(Align::Center), |ui| {
                        if rail_icon(
                            ui,
                            c,
                            View::Settings,
                            self.view == View::Settings,
                            View::Settings.label_in(lang),
                        )
                        .clicked()
                        {
                            self.view = View::Settings;
                        }
                    });
                    return;
                }

                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(self.project.meta.title.clone())
                            .size(10.0)
                            .family(theme::strong())
                            .color(c.faint),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if widgets::icon_button(ui, "chevron-left", "Collapse sidebar").clicked() {
                            self.toggle_sidebar();
                        }
                    });
                });
                ui.add_space(theme::GAP_SM);
                if widgets::primary_button_full(ui, "user-plus", self.t("sidebar.new_person"))
                    .clicked()
                {
                    self.modal = Some(Modal::Person(PersonForm::new()));
                }
                ui.add_space(theme::GAP_MD);
                for view in View::NAV {
                    let active =
                        self.view == view || (view == View::People && self.view == View::Person);
                    if nav_item(ui, c, view, view.label_in(lang), active).clicked() {
                        self.view = view;
                    }
                    ui.add_space(2.0);
                }

                ui.with_layout(Layout::bottom_up(Align::LEFT), |ui| {
                    if nav_item(
                        ui,
                        c,
                        View::Settings,
                        View::Settings.label_in(lang),
                        self.view == View::Settings,
                    )
                    .clicked()
                    {
                        self.view = View::Settings;
                    }
                    ui.add_space(4.0);
                    widgets::divider(ui, c);
                });
            });
    }

    fn draw_inspector(&mut self, ctx: &egui::Context, c: &Colors) {
        if ctx.screen_rect().width() <= 1120.0 {
            return;
        }
        let open = self.inspector_open;
        let target = if open { 326.0 } else { 44.0 };
        let width = if theme::animations() {
            ctx.animate_value_with_time(
                Id::new("kinora-inspector-width"),
                target,
                0.16 * theme::animation_speed(),
            )
        } else {
            target
        };
        egui::SidePanel::right("kinora-inspector")
            .exact_width(width)
            .resizable(false)
            .frame(
                Frame::none()
                    .fill(c.panel)
                    .inner_margin(Margin::symmetric(if open { 14.0 } else { 6.0 }, 10.0)),
            )
            .show(ctx, |ui| {
                ui.set_clip_rect(ui.max_rect());
                let lang = self.lang();
                if width < 200.0 {
                    ui.vertical_centered(|ui| {
                        if widgets::icon_button(ui, "chevron-left", "Open inspector").clicked() {
                            self.toggle_inspector();
                        }
                        ui.add_space(theme::GAP_MD);
                        if let Some(person) = self
                            .selected
                            .clone()
                            .and_then(|id| self.project.person(&id))
                        {
                            let initials = person.initials();
                            let id = person.id.clone();
                            if widgets::avatar(ui, &initials, 32.0, &id, c)
                                .interact(Sense::click())
                                .on_hover_text("Open inspector")
                                .clicked()
                            {
                                self.toggle_inspector();
                            }
                        } else {
                            crate::lucide::icon(ui, "user-round", theme::ICON_LG, c.faint);
                        }
                    });
                    return;
                }
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(i18n::tr(lang, "inspector.title").to_uppercase())
                            .size(9.5)
                            .family(theme::strong())
                            .color(c.faint),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if widgets::icon_button(ui, "chevron-right", "Collapse inspector").clicked()
                        {
                            self.toggle_inspector();
                        }
                    });
                });
                ui.add_space(6.0);
                let Some(id) = self.selected.clone() else {
                    widgets::empty_state(
                        ui,
                        c,
                        "user-round",
                        "Nothing selected",
                        "Pick someone from People or a chart to see their details here.",
                        None,
                    );
                    return;
                };
                let Some(person) = self.project.person(&id).cloned() else {
                    return;
                };
                let mut open_profile = false;
                let mut edit = false;
                let mut set_home = false;
                let mut add_relative: Option<forms::RelativeKind> = None;
                let mut open_related: Option<String> = None;

                ui.horizontal(|ui| {
                    widgets::avatar(ui, &person.initials(), 58.0, &person.id, c);
                    ui.vertical(|ui| {
                        ui.add_sized(
                            [200.0, 24.0],
                            egui::Label::new(
                                RichText::new(person.display_name())
                                    .family(theme::serif())
                                    .size(19.0)
                                    .color(c.text),
                            )
                            .truncate(),
                        );
                        ui.label(RichText::new(person.lifespan()).size(12.0).color(c.muted));
                        if let Some(home) = self.home_id() {
                            if home != person.id {
                                let rel = relation(&self.project, &person.id, &home);
                                if rel.related {
                                    widgets::pill(
                                        ui,
                                        &format!("{} of home", rel.label),
                                        c.accent_soft,
                                        c.accent,
                                    );
                                }
                            }
                        }
                    });
                });
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    if widgets::primary_button(ui, i18n::tr(lang, "inspector.open")).clicked() {
                        open_profile = true;
                    }
                    if widgets::secondary_button(ui, i18n::tr(lang, "inspector.edit")).clicked() {
                        edit = true;
                    }
                });
                ui.add_space(8.0);
                widgets::divider(ui, c);

                widgets::label(ui, "VITALS", c);
                ui.add_space(3.0);
                if let Some(birth) = person.birth() {
                    widgets::kv_row(
                        ui,
                        c,
                        i18n::tr(lang, "inspector.born"),
                        &format!(
                            "{} {}",
                            birth.date.display(),
                            birth
                                .place
                                .as_deref()
                                .and_then(|p| self.project.places.get(p))
                                .map(|p| format!("· {}", p.short()))
                                .unwrap_or_default()
                        ),
                    );
                }
                if let Some(death) = person.death() {
                    widgets::kv_row(
                        ui,
                        c,
                        i18n::tr(lang, "inspector.died"),
                        &format!(
                            "{} {}",
                            death.date.display(),
                            death
                                .place
                                .as_deref()
                                .and_then(|p| self.project.places.get(p))
                                .map(|p| format!("· {}", p.short()))
                                .unwrap_or_default()
                        ),
                    );
                }
                if let Some(age) = person.age() {
                    widgets::kv_row(ui, c, i18n::tr(lang, "inspector.age"), &age.to_string());
                }
                widgets::kv_row(ui, c, i18n::tr(lang, "inspector.sex"), person.sex.label());
                if !person.tags.is_empty() {
                    widgets::kv_row(
                        ui,
                        c,
                        i18n::tr(lang, "inspector.tags"),
                        &person.tags.join(", "),
                    );
                }
                ui.add_space(4.0);

                let parents = self.project.parents(&person.id);
                let partners = self.project.partners(&person.id);
                let children = self.project.children(&person.id);
                if !parents.is_empty() {
                    widgets::label(ui, "PARENTS", c);
                    for parent in parents.iter().take(4) {
                        if let Some(p) = self.project.person(parent) {
                            if related_row(ui, c, p).clicked() {
                                open_related = Some(p.id.clone());
                            }
                        }
                    }
                }
                if !partners.is_empty() {
                    ui.add_space(4.0);
                    widgets::label(ui, "PARTNERS", c);
                    for partner in partners.iter().take(4) {
                        if let Some(p) = self.project.person(partner) {
                            if related_row(ui, c, p).clicked() {
                                open_related = Some(p.id.clone());
                            }
                        }
                    }
                }
                if !children.is_empty() {
                    ui.add_space(4.0);
                    widgets::label(
                        ui,
                        &format!(
                            "{} ({})",
                            i18n::tr(lang, "inspector.children").to_uppercase(),
                            children.len()
                        ),
                        c,
                    );
                    for child in children.iter().take(6) {
                        if let Some(p) = self.project.person(child) {
                            if related_row(ui, c, p).clicked() {
                                open_related = Some(p.id.clone());
                            }
                        }
                    }
                    if children.len() > 6 {
                        ui.label(
                            RichText::new(format!("+ {} more", children.len() - 6))
                                .size(11.0)
                                .color(c.faint),
                        );
                    }
                }

                ui.add_space(6.0);
                ui.menu_button(i18n::tr(lang, "inspector.add_relative"), |ui| {
                    for (kind, label, sex) in [
                        (forms::RelativeKind::Parent, "Parent", Sex::Unknown),
                        (forms::RelativeKind::Partner, "Partner", Sex::Unknown),
                        (forms::RelativeKind::Child, "Child", Sex::Unknown),
                        (forms::RelativeKind::Sibling, "Sibling", Sex::Unknown),
                    ] {
                        if ui.button(label).clicked() {
                            add_relative = Some(match kind {
                                forms::RelativeKind::Parent => forms::RelativeKind::Parent,
                                forms::RelativeKind::Partner => forms::RelativeKind::Partner,
                                forms::RelativeKind::Child => forms::RelativeKind::Child,
                                forms::RelativeKind::Sibling => forms::RelativeKind::Sibling,
                            });
                            let _ = sex;
                            ui.close_menu();
                        }
                    }
                });

                if !person.events.is_empty() {
                    ui.add_space(6.0);
                    widgets::divider(ui, c);
                    widgets::label(ui, &i18n::tr(lang, "inspector.recent").to_uppercase(), c);
                    let mut events: Vec<_> = person.events.iter().collect();
                    events.sort_by_key(|e| std::cmp::Reverse(e.date.sort_key()));
                    for event in events.iter().take(3) {
                        let place = event
                            .place
                            .as_deref()
                            .and_then(|p| self.project.places.get(p))
                            .map(|p| p.short())
                            .unwrap_or("");
                        ui.horizontal_top(|ui| {
                            let (icon_rect, _) =
                                ui.allocate_exact_size(Vec2::splat(theme::ICON_MD), Sense::hover());
                            crate::lucide::paint(
                                ui.painter(),
                                icon_rect,
                                crate::lucide::event_icon(event.kind),
                                c.accent,
                            );
                            ui.vertical(|ui| {
                                ui.label(
                                    RichText::new(event.label())
                                        .size(12.0)
                                        .family(theme::strong())
                                        .color(c.text),
                                );
                                ui.label(
                                    RichText::new(format!("{} {}", event.date.short(), place))
                                        .size(10.5)
                                        .color(c.muted),
                                );
                            });
                        });
                    }
                }

                if !person.notes.trim().is_empty() {
                    ui.add_space(6.0);
                    widgets::divider(ui, c);
                    widgets::label(ui, "NOTES", c);
                    let snippet: String = person.notes.chars().take(180).collect();
                    ui.label(RichText::new(snippet).size(11.5).color(c.muted));
                }

                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    if widgets::ghost_button(ui, i18n::tr(lang, "inspector.set_home")).clicked() {
                        set_home = true;
                    }
                    if self.project.meta.home_person.as_deref() != Some(&person.id) {
                        widgets::pill(ui, "home", c.panel_alt, c.muted);
                    } else {
                        widgets::pill(ui, "HOME", c.accent_soft, c.accent);
                    }
                });

                if open_profile {
                    self.view = View::Person;
                }
                if edit {
                    self.modal = Some(Modal::Person(PersonForm::from_person(
                        &person,
                        &self.project,
                    )));
                }
                if set_home {
                    self.set_home(person.id.clone());
                }
                if let Some(kind) = add_relative {
                    self.modal = Some(Modal::Relative(forms::RelativeForm::new(
                        person.id.clone(),
                        kind,
                        Sex::Unknown,
                    )));
                }
                if let Some(id) = open_related {
                    self.open_person(id, true);
                }
            });
    }

    fn draw_status(&mut self, ctx: &egui::Context, c: &Colors) {
        egui::TopBottomPanel::bottom("kinora-status")
            .exact_height(26.0)
            .frame(
                Frame::none()
                    .fill(c.panel)
                    .inner_margin(Margin::symmetric(14.0, 0.0)),
            )
            .show(ctx, |ui| {
                ui.horizontal_centered(|ui| {
                    let lang = self.lang();
                    ui.label(
                        RichText::new(format!(
                            "{} {}",
                            self.project.people.len(),
                            i18n::tr(lang, "status.people")
                        ))
                        .size(10.0)
                        .color(c.faint),
                    );
                    ui.label(RichText::new("·").size(10.0).color(c.border_strong));
                    ui.label(
                        RichText::new(format!(
                            "{} {}",
                            self.project.families.len(),
                            i18n::tr(lang, "status.families")
                        ))
                        .size(10.0)
                        .color(c.faint),
                    );
                    ui.label(RichText::new("·").size(10.0).color(c.border_strong));
                    ui.label(
                        RichText::new(format!(
                            "{} {}",
                            self.project.sources.len(),
                            i18n::tr(lang, "status.sources")
                        ))
                        .size(10.0)
                        .color(c.faint),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.label(
                            RichText::new(if self.dirty {
                                self.t("header.unsaved")
                            } else {
                                self.t("status.saved")
                            })
                            .size(10.0)
                            .color(if self.dirty {
                                c.gold
                            } else {
                                c.faint
                            }),
                        );
                        ui.label(
                            RichText::new(format!("Kinora {}", kinora_core::VERSION))
                                .size(10.0)
                                .color(c.faint),
                        );
                        ui.label(RichText::new("·").size(10.0).color(c.border_strong));
                        if let Some(path) = &self.path {
                            ui.label(RichText::new(short_path(path)).size(10.0).color(c.muted));
                        } else {
                            ui.label(
                                RichText::new(self.t("status.untitled"))
                                    .size(10.0)
                                    .color(c.faint),
                            );
                        }
                    });
                });
            });
    }

    fn draw_center(&mut self, ctx: &egui::Context, c: &Colors) {
        let fade = self.fade;
        egui::CentralPanel::default()
            .frame(Frame::none().fill(c.bg).inner_margin(Margin {
                left: 22.0,
                right: 26.0,
                top: 16.0,
                bottom: 16.0,
            }))
            .show(ctx, |ui| {
                ui.set_opacity(fade);
                ui.set_clip_rect(ui.max_rect());
                match self.view {
                    View::Home => views::home::show(self, ui, c),
                    View::People => views::people::show(self, ui, c),
                    View::Person => views::person::show(self, ui, c),
                    View::Charts => views::charts::show(self, ui, c),
                    View::Timeline => views::timeline::show(self, ui, c),
                    View::Places => views::places::show(self, ui, c),
                    View::Sources => views::sources::show(self, ui, c),
                    View::Media => views::media::show(self, ui, c),
                    View::Research => views::research::show(self, ui, c),
                    View::Reports => views::reports::show(self, ui, c),
                    View::Statistics => views::statistics::show(self, ui, c),
                    View::Settings => views::settings::show(self, ui, c),
                }
            });
    }

    fn commands(&self) -> Vec<Command> {
        let mut commands = vec![
            Command {
                label: "Add person".into(),
                hint: "Create a new person".into(),
                glyph: "user-plus",
                action: Action::NewPerson,
            },
            Command {
                label: "New project".into(),
                hint: "Start an empty tree".into(),
                glyph: "file-plus",
                action: Action::NewProject,
            },
            Command {
                label: "Open project".into(),
                hint: "Open a .kin file or GEDCOM".into(),
                glyph: "folder-open",
                action: Action::Open,
            },
            Command {
                label: "Save project".into(),
                hint: "Write changes to disk".into(),
                glyph: "save",
                action: Action::Save,
            },
            Command {
                label: "Export GEDCOM".into(),
                hint: "GEDCOM 5.5.1 or 7.0.18".into(),
                glyph: "download",
                action: Action::ExportGedcom,
            },
            Command {
                label: "Export JSON".into(),
                hint: "Portable project document".into(),
                glyph: "file-json",
                action: Action::ExportJson,
            },
            Command {
                label: "Add place".into(),
                hint: "Gazetteer entry".into(),
                glyph: "map-pin",
                action: Action::AddPlace,
            },
            Command {
                label: "Add source".into(),
                hint: "Record group, book or archive".into(),
                glyph: "quote",
                action: Action::AddSource,
            },
            Command {
                label: "Add research task".into(),
                hint: "A question to answer".into(),
                glyph: "notebook-pen",
                action: Action::AddTask,
            },
            Command {
                label: "Settings".into(),
                hint: "Appearance, type, saving and language".into(),
                glyph: "settings",
                action: Action::Settings,
            },
            Command {
                label: "Toggle theme".into(),
                hint: "Light or dark".into(),
                glyph: "sun",
                action: Action::ToggleTheme,
            },
            Command {
                label: "Keyboard shortcuts".into(),
                hint: "Every shortcut in Kinora".into(),
                glyph: "keyboard",
                action: Action::Shortcuts,
            },
            Command {
                label: "About Kinora".into(),
                hint: "Version, license and links".into(),
                glyph: "info",
                action: Action::About,
            },
        ];
        for view in View::NAV {
            commands.push(Command {
                label: view.label().to_string(),
                hint: format!("Go to {}", view.label()),
                glyph: view.glyph(),
                action: Action::View(view),
            });
        }
        if self.selected.is_some() {
            commands.push(Command {
                label: "Set selected person as home".into(),
                hint: "Anchor charts and reports".into(),
                glyph: "house",
                action: Action::SetHome,
            });
        }
        for hit in self.project.search(&self.palette_query, 8) {
            let action = match hit.kind {
                kinora_core::SearchKind::Person => Action::SelectPerson(hit.id),
                kinora_core::SearchKind::Place => Action::SelectPlace(hit.id),
                kinora_core::SearchKind::Source => Action::SelectSource(hit.id),
                kinora_core::SearchKind::Media => Action::SelectMedia(hit.id),
                kinora_core::SearchKind::Task => Action::View(View::Research),
            };
            commands.push(Command {
                label: hit.title,
                hint: hit.context,
                glyph: match hit.kind {
                    kinora_core::SearchKind::Person => "user-round",
                    kinora_core::SearchKind::Place => "map-pin",
                    kinora_core::SearchKind::Source => "quote",
                    kinora_core::SearchKind::Media => "image",
                    kinora_core::SearchKind::Task => "notebook-pen",
                },
                action,
            });
        }
        let query = self.palette_query.trim().to_lowercase();
        if !query.is_empty() {
            commands.retain(|command| {
                command.label.to_lowercase().contains(&query)
                    || command.hint.to_lowercase().contains(&query)
            });
        }
        commands.truncate(14);
        commands
    }

    fn show_palette(&mut self, ctx: &egui::Context) {
        if !self.palette_open {
            return;
        }
        let c = theme::colors(
            &self.project.settings,
            theme::effective_theme(self.project.settings.theme, self.system_dark),
        );
        let screen = ctx.screen_rect();
        let mut close = false;
        egui::Area::new(Id::new("kinora-palette-dim"))
            .order(Order::Middle)
            .fixed_pos(egui::pos2(0.0, 0.0))
            .show(ctx, |ui| {
                let (rect, response) = ui.allocate_exact_size(screen.size(), Sense::click());
                ui.painter()
                    .rect_filled(rect, 0.0, Color32::from_black_alpha(110));
                if response.clicked() {
                    close = true;
                }
            });
        let width = 620.0_f32.min(screen.width() - 40.0);
        let commands = self.commands();
        if commands.is_empty() {
            self.palette_index = 0;
        } else if self.palette_index >= commands.len() {
            self.palette_index = commands.len() - 1;
        }
        let mut run: Option<Action> = None;
        egui::Area::new(Id::new("kinora-palette"))
            .order(Order::Foreground)
            .fixed_pos(egui::pos2(
                (screen.width() - width) / 2.0,
                110.0_f32.min(screen.height() * 0.2),
            ))
            .show(ctx, |ui| {
                Frame::none()
                    .fill(c.card)
                    .stroke(Stroke::new(1.0_f32, c.border_strong))
                    .rounding(theme::round(16.0))
                    .shadow(egui::epaint::Shadow {
                        offset: Vec2::new(0.0, 18.0),
                        blur: 40.0,
                        spread: 0.0,
                        color: Color32::from_black_alpha(80),
                    })
                    .inner_margin(Margin::same(10.0))
                    .show(ui, |ui| {
                        ui.set_width(width - 20.0);
                        let input_id = Id::new("kinora-palette-input");
                        let response = ui.add_sized(
                            [width - 20.0, 38.0],
                            egui::TextEdit::singleline(&mut self.palette_query)
                                .id(input_id)
                                .hint_text(
                                    RichText::new("Search people, places, or type a command…")
                                        .size(14.0),
                                )
                                .frame(false),
                        );
                        if self.palette_focus {
                            response.request_focus();
                            self.palette_focus = false;
                        }
                        if response.changed() {
                            self.palette_index = 0;
                        }
                        ui.add_space(4.0);
                        ui.painter().hline(
                            ui.available_rect_before_wrap().x_range(),
                            ui.cursor().top(),
                            Stroke::new(1.0_f32, c.border),
                        );
                        ui.add_space(6.0);
                        for (index, command) in commands.iter().enumerate() {
                            let selected = index == self.palette_index;
                            let (rect, response) = ui
                                .allocate_exact_size(Vec2::new(width - 20.0, 40.0), Sense::click());
                            if selected {
                                ui.painter()
                                    .rect_filled(rect, theme::round(9.0), c.accent_soft);
                            } else if response.hovered() {
                                ui.painter()
                                    .rect_filled(rect, theme::round(9.0), c.panel_alt);
                            }
                            let icon_rect = egui::Rect::from_center_size(
                                egui::pos2(rect.left() + 20.0, rect.center().y),
                                Vec2::splat(theme::ICON_MD),
                            );
                            crate::lucide::paint(
                                ui.painter(),
                                icon_rect,
                                command.glyph,
                                if selected { c.accent } else { c.muted },
                            );
                            ui.painter().text(
                                egui::pos2(rect.left() + 40.0, rect.center().y - 8.0),
                                Align2::LEFT_CENTER,
                                &command.label,
                                theme::strong_font(13.0),
                                c.text,
                            );
                            ui.painter().text(
                                egui::pos2(rect.left() + 40.0, rect.center().y + 8.0),
                                Align2::LEFT_CENTER,
                                &command.hint,
                                theme::font(10.5),
                                c.faint,
                            );
                            if response.hovered() {
                                self.palette_index = index;
                            }
                            if response.clicked() {
                                run = Some(command.action.clone());
                            }
                        }
                        ui.add_space(4.0);
                        ui.horizontal(|ui| {
                            widgets::shortcut_hint(ui, &c, "↑↓");
                            ui.label(RichText::new("navigate").size(10.0).color(c.faint));
                            widgets::shortcut_hint(ui, &c, "Enter");
                            ui.label(RichText::new("choose").size(10.0).color(c.faint));
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                widgets::shortcut_hint(ui, &c, "Esc");
                                ui.label(RichText::new("close").size(10.0).color(c.faint));
                            });
                        });
                    });
            });

        if ctx.input(|i| i.key_pressed(egui::Key::ArrowDown)) && !commands.is_empty() {
            self.palette_index = (self.palette_index + 1) % commands.len();
        }
        if ctx.input(|i| i.key_pressed(egui::Key::ArrowUp)) && !commands.is_empty() {
            self.palette_index = if self.palette_index == 0 {
                commands.len() - 1
            } else {
                self.palette_index - 1
            };
        }
        if ctx.input(|i| i.key_pressed(egui::Key::Enter)) {
            if let Some(command) = commands.get(self.palette_index) {
                run = Some(command.action.clone());
            }
        }
        if close || ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            self.palette_open = false;
        }
        if let Some(action) = run {
            self.palette_open = false;
            self.palette_query.clear();
            self.run_action(action, ctx);
        }
    }

    fn show_toast(&mut self, ctx: &egui::Context) {
        let Some((message, when)) = &self.toast else {
            return;
        };
        let age = when.elapsed().as_secs_f32();
        if age > 3.0 {
            self.toast = None;
            return;
        }
        let c = crate::theme::colors(
            &self.project.settings,
            if self.system_dark {
                theme::EffectiveTheme::Dark
            } else {
                theme::EffectiveTheme::Light
            },
        );
        let enter = if theme::animations() {
            (age / 0.14).clamp(0.0, 1.0)
        } else {
            1.0
        };
        let leave = if theme::animations() {
            1.0 - ((age - 2.7) / 0.3).clamp(0.0, 1.0)
        } else {
            1.0
        };
        let alpha = (enter * leave * 255.0) as u8;
        let offset = (1.0 - enter) * 10.0;
        let screen = ctx.screen_rect();
        egui::Area::new(Id::new("kinora-toast"))
            .order(Order::Tooltip)
            .fixed_pos(egui::pos2(
                screen.right() - 330.0,
                screen.bottom() - 72.0 + offset,
            ))
            .show(ctx, |ui| {
                ui.set_opacity(alpha as f32 / 255.0);
                Frame::none()
                    .fill(c.text)
                    .rounding(theme::round(10.0))
                    .inner_margin(Margin::symmetric(14.0, 9.0))
                    .shadow(egui::epaint::Shadow {
                        offset: Vec2::new(0.0, 6.0),
                        blur: 18.0,
                        spread: 0.0,
                        color: Color32::from_black_alpha(40),
                    })
                    .show(ui, |ui| {
                        ui.label(
                            RichText::new(message)
                                .size(12.0)
                                .color(c.card)
                                .family(theme::strong()),
                        );
                    });
            });
        ctx.request_repaint_after(Duration::from_millis(60));
    }
}

impl eframe::App for KinoraApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.system_dark = matches!(ctx.system_theme(), Some(egui::Theme::Dark));
        self.apply_style(ctx);
        self.sync_title(ctx);
        if !self.welcome {
            self.shortcuts(ctx);
        }
        self.poll_platform();

        let c = theme::colors(
            &self.project.settings,
            theme::effective_theme(self.project.settings.theme, self.system_dark),
        );
        widgets::set_palette(ctx, self.project.settings.palette);

        if !self.welcome {
            if self.last_view != Some(self.view) {
                self.last_view = Some(self.view);
                self.fade = 0.0;
            }
            if self.fade < 1.0 {
                let speed = if theme::animations() {
                    0.14 * theme::animation_speed()
                } else {
                    0.0
                };
                let dt = ctx.input(|i| i.stable_dt).min(0.05);
                self.fade = if speed <= 0.0 {
                    1.0
                } else {
                    (self.fade + dt / speed).min(1.0)
                };
                ctx.request_repaint();
            }
        }

        if self.welcome {
            views::welcome::show(self, ctx, &c);
            self.show_toast(ctx);
            if cfg!(not(target_arch = "wasm32")) {
                paint_window_frame(ctx, &c);
                resize_handles(ctx);
            }
            return;
        }

        self.draw_top(ctx, &c);
        self.draw_status(ctx, &c);
        self.draw_sidebar(ctx, &c);
        self.draw_inspector(ctx, &c);
        self.draw_center(ctx, &c);
        forms::show_modal(self, ctx);
        self.show_palette(ctx);
        self.show_toast(ctx);
        self.autosave(ctx);
        if cfg!(not(target_arch = "wasm32")) {
            paint_window_frame(ctx, &c);
            resize_handles(ctx);
        }
    }

    fn save(&mut self, _storage: &mut dyn eframe::Storage) {
        if let Ok(json) = self.project.to_json() {
            self.platform.save_autosave(&json);
            if let Some(id) = self.active_project.clone() {
                Library::write(self.platform.as_mut(), &id, &json);
                self.library
                    .touch(&id, &self.project.meta.title, self.project.people.len());
                self.library.save(self.platform.as_mut());
            }
        }
    }
}

fn rail_icon(
    ui: &mut egui::Ui,
    c: &Colors,
    view: View,
    active: bool,
    label: &str,
) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(40.0), Sense::click());
    let hover = theme::anim(ui.ctx(), response.id, response.hovered());
    if active {
        ui.painter()
            .rect_filled(rect, theme::round(10.0), c.accent_soft);
    } else if hover > 0.01 {
        ui.painter().rect_filled(
            rect,
            theme::round(10.0),
            theme::alpha(c.panel_alt, (220.0 * hover) as u8),
        );
    }
    crate::lucide::paint(
        ui.painter(),
        egui::Rect::from_center_size(rect.center(), Vec2::splat(theme::ICON_MD)),
        view.glyph(),
        if active {
            c.accent
        } else {
            theme::mix(c.muted, c.text, hover)
        },
    );
    response
        .on_hover_cursor(egui::CursorIcon::PointingHand)
        .on_hover_text(label)
}

fn nav_item(
    ui: &mut egui::Ui,
    c: &Colors,
    view: View,
    label: &str,
    active: bool,
) -> egui::Response {
    nav_item_custom(ui, c, Some(view), label, active)
}

fn nav_item_custom(
    ui: &mut egui::Ui,
    c: &Colors,
    view: Option<View>,
    label: &str,
    active: bool,
) -> egui::Response {
    let width = ui.available_width();
    let (rect, response) = ui.allocate_exact_size(Vec2::new(width, 34.0), Sense::click());
    let response = response.on_hover_cursor(egui::CursorIcon::PointingHand);
    if active {
        ui.painter()
            .rect_filled(rect, theme::round(9.0), c.accent_soft);
        ui.painter().rect_filled(
            egui::Rect::from_min_size(
                egui::pos2(rect.left() + 1.0, rect.center().y - 9.0),
                Vec2::new(3.0, 18.0),
            ),
            theme::round(2.0),
            c.accent,
        );
    } else if response.hovered() {
        ui.painter()
            .rect_filled(rect, theme::round(9.0), c.panel_alt);
    }
    let icon_rect = egui::Rect::from_center_size(
        egui::pos2(rect.left() + 22.0, rect.center().y),
        Vec2::splat(15.0),
    );
    paint_nav_icon(
        ui.painter(),
        icon_rect,
        view,
        if active { c.accent } else { c.muted },
    );
    ui.painter().text(
        egui::pos2(rect.left() + 38.0, rect.center().y),
        Align2::LEFT_CENTER,
        label,
        if active {
            theme::strong_font(13.0)
        } else {
            theme::font(13.0)
        },
        if active { c.accent } else { c.text },
    );
    response
}

fn paint_nav_icon(
    painter: &egui::Painter,
    rect: egui::Rect,
    view: Option<View>,
    color: egui::Color32,
) {
    let name = match view {
        Some(View::Home) => "house",
        Some(View::People) => "users",
        Some(View::Charts) => "network",
        Some(View::Timeline) => "list-tree",
        Some(View::Places) => "map-pin",
        Some(View::Sources) => "book-open",
        Some(View::Media) => "image",
        Some(View::Research) => "notebook-pen",
        Some(View::Reports) => "file-text",
        Some(View::Statistics) => "chart-pie",
        Some(View::Settings) => "settings",
        Some(View::Person) | None => "user-round",
    };
    crate::lucide::paint(painter, rect, name, color);
}

/// Minimise, maximise/restore and close, in that order from the right edge.
pub(crate) fn window_controls(ui: &mut egui::Ui, ctx: &egui::Context, c: &Colors) {
    if cfg!(target_arch = "wasm32") {
        return;
    }
    if window_control(ui, "x", true, c, "Close").clicked() {
        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
    }
    let maximized = ctx.input(|i| i.viewport().maximized.unwrap_or(false));
    if window_control(
        ui,
        if maximized { "copy" } else { "square" },
        false,
        c,
        if maximized { "Restore" } else { "Maximize" },
    )
    .clicked()
    {
        ctx.send_viewport_cmd(egui::ViewportCommand::Maximized(!maximized));
    }
    if window_control(ui, "minus", false, c, "Minimize").clicked() {
        ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(true));
    }
}

fn window_control(
    ui: &mut egui::Ui,
    name: &str,
    danger: bool,
    c: &Colors,
    tooltip: &str,
) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(Vec2::new(40.0, 34.0), Sense::click());
    let hover = if danger { c.danger } else { c.panel_alt };
    if response.hovered() {
        ui.painter().rect_filled(rect, theme::round(0.0), hover);
    }
    crate::lucide::paint(
        ui.painter(),
        rect.shrink2(Vec2::new(13.0, 10.0)),
        name,
        if danger && response.hovered() {
            c.on_accent
        } else {
            c.text
        },
    );
    response.on_hover_text(tooltip)
}

fn resize_handles(ctx: &egui::Context) {
    let maximized = ctx.input(|i| i.viewport().maximized.unwrap_or(false));
    if maximized {
        return;
    }
    let screen = ctx.screen_rect();
    let edges: [(&str, egui::Rect, egui::ResizeDirection, egui::CursorIcon); 8] = [
        (
            "resize-n",
            egui::Rect::from_min_size(screen.min, Vec2::new(screen.width(), 5.0)),
            egui::ResizeDirection::North,
            egui::CursorIcon::ResizeVertical,
        ),
        (
            "resize-s",
            egui::Rect::from_min_size(
                egui::pos2(screen.left(), screen.bottom() - 5.0),
                Vec2::new(screen.width(), 5.0),
            ),
            egui::ResizeDirection::South,
            egui::CursorIcon::ResizeVertical,
        ),
        (
            "resize-w",
            egui::Rect::from_min_size(screen.min, Vec2::new(5.0, screen.height())),
            egui::ResizeDirection::West,
            egui::CursorIcon::ResizeHorizontal,
        ),
        (
            "resize-e",
            egui::Rect::from_min_size(
                egui::pos2(screen.right() - 5.0, screen.top()),
                Vec2::new(5.0, screen.height()),
            ),
            egui::ResizeDirection::East,
            egui::CursorIcon::ResizeHorizontal,
        ),
        (
            "resize-nw",
            egui::Rect::from_min_size(screen.min, Vec2::splat(12.0)),
            egui::ResizeDirection::NorthWest,
            egui::CursorIcon::ResizeNwSe,
        ),
        (
            "resize-ne",
            egui::Rect::from_min_size(
                egui::pos2(screen.right() - 12.0, screen.top()),
                Vec2::splat(12.0),
            ),
            egui::ResizeDirection::NorthEast,
            egui::CursorIcon::ResizeNeSw,
        ),
        (
            "resize-sw",
            egui::Rect::from_min_size(
                egui::pos2(screen.left(), screen.bottom() - 12.0),
                Vec2::splat(12.0),
            ),
            egui::ResizeDirection::SouthWest,
            egui::CursorIcon::ResizeNeSw,
        ),
        (
            "resize-se",
            egui::Rect::from_min_size(
                egui::pos2(screen.right() - 12.0, screen.bottom() - 12.0),
                Vec2::splat(12.0),
            ),
            egui::ResizeDirection::SouthEast,
            egui::CursorIcon::ResizeNwSe,
        ),
    ];
    for (id, rect, direction, cursor) in edges {
        egui::Area::new(Id::new(id))
            .order(egui::Order::Foreground)
            .fixed_pos(rect.min)
            .show(ctx, |ui| {
                let (_, response) = ui.allocate_exact_size(rect.size(), Sense::drag());
                if response.hovered() {
                    ctx.set_cursor_icon(cursor);
                }
                if response.drag_started() {
                    ctx.send_viewport_cmd(egui::ViewportCommand::BeginResize(direction));
                }
            });
    }
}

fn related_row(ui: &mut egui::Ui, c: &Colors, person: &kinora_core::Person) -> egui::Response {
    let (rect, response) =
        ui.allocate_exact_size(Vec2::new(ui.available_width(), 34.0), Sense::click());
    if response.hovered() {
        ui.painter()
            .rect_filled(rect, theme::round(8.0), c.panel_alt);
    }
    let avatar_rect = egui::Rect::from_center_size(
        egui::pos2(rect.left() + 16.0, rect.center().y),
        Vec2::splat(26.0),
    );
    ui.painter().rect_filled(
        avatar_rect,
        theme::round(8.0),
        theme::identity_color(&person.id, c),
    );
    ui.painter().text(
        avatar_rect.center(),
        Align2::CENTER_CENTER,
        person.initials(),
        theme::strong_font(9.5),
        theme::identity_text(c),
    );
    ui.painter().text(
        egui::pos2(rect.left() + 36.0, rect.center().y - 6.0),
        Align2::LEFT_CENTER,
        person.display_name(),
        theme::strong_font(11.5),
        c.text,
    );
    ui.painter().text(
        egui::pos2(rect.left() + 36.0, rect.center().y + 8.0),
        Align2::LEFT_CENTER,
        person.lifespan(),
        theme::font(10.0),
        c.muted,
    );
    response
}

fn parse_project(name: &str, text: &str) -> Result<Project, String> {
    let lower = name.to_lowercase();
    let trimmed = text.trim_start();
    let is_gedcom = lower.ends_with(".ged")
        || lower.ends_with(".gedcom")
        || trimmed.starts_with("0 HEAD")
        || trimmed.starts_with("0 head");
    if is_gedcom {
        kinora_gedcom::from_gedcom(text).map_err(|e| e.to_string())
    } else {
        Project::from_json(text).map_err(|e| e.to_string())
    }
}

fn slug(text: &str) -> String {
    let mut out = String::new();
    let mut last_dash = false;
    for ch in text.chars() {
        if ch.is_ascii_alphanumeric() {
            out.extend(ch.to_lowercase());
            last_dash = false;
        } else if !last_dash && !out.is_empty() {
            out.push('-');
            last_dash = true;
        }
    }
    let out = out.trim_matches('-').to_string();
    if out.is_empty() {
        "kinora-tree".to_string()
    } else {
        out
    }
}

fn short_path(path: &str) -> String {
    let normalized = path.replace('\\', "/");
    let parts: Vec<&str> = normalized.split('/').collect();
    if parts.len() > 2 {
        format!("…/{}/{}", parts[parts.len() - 2], parts[parts.len() - 1])
    } else {
        normalized
    }
}

impl KinoraApp {
    pub fn report_kind(&self) -> CoreReportKind {
        self.report_kind
    }

    pub fn set_report_kind(&mut self, kind: CoreReportKind) {
        self.report_kind = kind;
    }

    pub fn chart_kind(&self) -> ChartKind {
        self.chart.kind
    }

    pub fn task_counts(&self) -> [usize; 4] {
        let mut counts = [0; 4];
        for task in &self.project.research {
            let index = match task.status {
                TaskStatus::Open => 0,
                TaskStatus::InProgress => 1,
                TaskStatus::Blocked => 2,
                TaskStatus::Done => 3,
            };
            counts[index] += 1;
        }
        counts
    }
}

#[allow(dead_code)]
fn _unused(_: &str, _: u8) {}

/// A hairline around the whole window so its edge stays visible without a
/// native title bar.
fn paint_window_frame(ctx: &egui::Context, c: &Colors) {
    let screen = ctx.screen_rect();
    let edge = Color32::from_rgba_unmultiplied(c.muted.r(), c.muted.g(), c.muted.b(), 170);
    let layer = egui::LayerId::new(Order::Foreground, Id::new("kinora-window-frame"));
    let painter = ctx.layer_painter(layer);
    painter.rect_stroke(
        screen.shrink(0.5),
        theme::round(0.0),
        Stroke::new(1.0_f32, edge),
    );
}
