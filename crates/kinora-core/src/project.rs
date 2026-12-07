use std::collections::{BTreeMap, BTreeSet, HashSet};

use serde::{Deserialize, Serialize};

use crate::date::{DateQualifier, KinDate};
use crate::event::{Event, EventKind};
use crate::family::Family;
use crate::id::{next_id, EventId, FamilyId, MediaId, PersonId, PlaceId, SourceId, TaskId};
use crate::media::Media;
use crate::person::{Name, Person, Sex};
use crate::place::Place;
use crate::research::{ResearchTask, TaskStatus};
use crate::source::Source;
use crate::stats::{compute_stats, ProjectStats};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum ThemeMode {
    #[default]
    System,
    Light,
    Dark,
}

impl ThemeMode {
    pub const ALL: [ThemeMode; 3] = [ThemeMode::System, ThemeMode::Light, ThemeMode::Dark];

    pub fn label(self) -> &'static str {
        match self {
            Self::System => "System",
            Self::Light => "Light",
            Self::Dark => "Dark",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum Palette {
    #[default]
    Forest,
    Parchment,
    Slate,
    Ocean,
    Plum,
}

/// How much the interface rounds its corners.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CornerStyle {
    /// Square corners.
    Sharp,
    /// A small, quiet radius.
    Soft,
    /// The default, friendly radius.
    #[default]
    Rounded,
    /// A generous radius for a softer interface.
    Extra,
}

impl CornerStyle {
    pub const ALL: [CornerStyle; 4] = [
        CornerStyle::Sharp,
        CornerStyle::Soft,
        CornerStyle::Rounded,
        CornerStyle::Extra,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Sharp => "Sharp",
            Self::Soft => "Soft",
            Self::Rounded => "Rounded",
            Self::Extra => "Extra round",
        }
    }

    /// Multiplier applied to the design's corner radii.
    pub fn scale(self) -> f32 {
        match self {
            Self::Sharp => 0.0,
            Self::Soft => 0.55,
            Self::Rounded => 1.0,
            Self::Extra => 1.6,
        }
    }
}

/// When a tree is written back to disk or browser storage.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AutosaveMode {
    /// Shortly after every change, with a short debounce.
    #[default]
    OnChange,
    /// At a fixed interval while there are unsaved changes.
    Interval,
    /// When the window loses focus, and when the app closes.
    Focus,
}

impl AutosaveMode {
    pub const ALL: [AutosaveMode; 3] = [
        AutosaveMode::OnChange,
        AutosaveMode::Interval,
        AutosaveMode::Focus,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::OnChange => "On every change",
            Self::Interval => "Every few seconds",
            Self::Focus => "When the window loses focus",
        }
    }
}

impl Palette {
    pub const ALL: [Palette; 5] = [
        Palette::Forest,
        Palette::Parchment,
        Palette::Slate,
        Palette::Ocean,
        Palette::Plum,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Forest => "Forest",
            Self::Parchment => "Parchment",
            Self::Slate => "Slate",
            Self::Ocean => "Ocean",
            Self::Plum => "Plum",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum Density {
    Compact,
    #[default]
    Comfortable,
    Spacious,
}

impl Density {
    pub const ALL: [Density; 3] = [Density::Compact, Density::Comfortable, Density::Spacious];

    pub fn label(self) -> &'static str {
        match self {
            Self::Compact => "Compact",
            Self::Comfortable => "Comfortable",
            Self::Spacious => "Spacious",
        }
    }

    pub fn scale(self) -> f32 {
        match self {
            Self::Compact => 0.86,
            Self::Comfortable => 1.0,
            Self::Spacious => 1.14,
        }
    }
}

/// Preferences stored with the project, so they travel with the file.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ProjectSettings {
    pub theme: ThemeMode,
    pub palette: Palette,
    pub density: Density,
    pub chart_depth: u8,
    pub show_birth_years: bool,
    pub privacy_mode: bool,
    pub default_view: String,
    pub font_scale: f32,
    /// BCP-47-ish code for the interface language, e.g. `en` or `de`.
    pub language: String,
    /// Optional accent colour override as `#rrggbb`.
    pub accent: Option<String>,
    /// Corner treatment for the whole interface.
    pub corners: CornerStyle,
    /// UI and display typeface keys, resolved by the interface.
    pub ui_font: String,
    pub display_font: String,
    /// Motion in the interface.
    pub animations: bool,
    pub animation_speed: f32,
    /// Start with the navigation rail closed.
    pub sidebar_open: bool,
    /// Start with the context inspector open.
    pub inspector_open: bool,
    /// Put the window buttons on the left, macOS style.
    pub window_controls_left: bool,
    /// How and when autosave runs.
    pub autosave: AutosaveMode,
    pub autosave_seconds: u32,
}

impl Default for ProjectSettings {
    fn default() -> Self {
        Self {
            theme: ThemeMode::System,
            palette: Palette::Forest,
            density: Density::Comfortable,
            chart_depth: 4,
            show_birth_years: true,
            privacy_mode: false,
            default_view: "home".to_string(),
            font_scale: 1.0,
            language: "en".to_string(),
            accent: None,
            corners: CornerStyle::Rounded,
            ui_font: "source-sans".to_string(),
            display_font: "source-serif".to_string(),
            animations: true,
            animation_speed: 1.0,
            sidebar_open: true,
            inspector_open: true,
            window_controls_left: false,
            autosave: AutosaveMode::OnChange,
            autosave_seconds: 8,
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Meta {
    pub title: String,
    pub subtitle: String,
    pub description: String,
    pub author: String,
    pub created: String,
    pub modified: String,
    pub home_person: Option<PersonId>,
    /// Last file this project was imported from, for provenance.
    pub imported_from: String,
}

/// A Kinora project. One document contains the entire tree.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Project {
    pub format: String,
    pub app: String,
    pub meta: Meta,
    pub people: BTreeMap<PersonId, Person>,
    pub families: BTreeMap<FamilyId, Family>,
    pub places: BTreeMap<PlaceId, Place>,
    pub sources: BTreeMap<SourceId, Source>,
    pub media: BTreeMap<MediaId, Media>,
    pub research: Vec<ResearchTask>,
    pub settings: ProjectSettings,
}

impl Default for Project {
    fn default() -> Self {
        Self {
            format: crate::FORMAT.to_string(),
            app: crate::VERSION.to_string(),
            meta: Meta {
                title: "Untitled tree".to_string(),
                created: crate::now_iso(),
                modified: crate::now_iso(),
                ..Meta::default()
            },
            people: BTreeMap::new(),
            families: BTreeMap::new(),
            places: BTreeMap::new(),
            sources: BTreeMap::new(),
            media: BTreeMap::new(),
            research: Vec::new(),
            settings: ProjectSettings::default(),
        }
    }
}

impl Project {
    pub fn new(title: &str) -> Self {
        let mut project = Self::default();
        project.meta.title = title.trim().to_string();
        project
    }

    pub fn touch(&mut self) {
        self.meta.modified = crate::now_iso();
        self.app = crate::VERSION.to_string();
        if self.format.is_empty() {
            self.format = crate::FORMAT.to_string();
        }
    }

    pub fn to_json(&self) -> Result<String, serde_json::Error> {
        serde_json::to_string_pretty(self)
    }

    pub fn from_json(text: &str) -> Result<Self, serde_json::Error> {
        let mut project: Project = serde_json::from_str(text)?;
        project.format = if project.format.is_empty() {
            crate::FORMAT.to_string()
        } else {
            project.format
        };
        Ok(project)
    }

    pub fn is_empty(&self) -> bool {
        self.people.is_empty()
    }

    pub fn person_count(&self) -> usize {
        self.people.len()
    }

    pub fn family_count(&self) -> usize {
        self.families.len()
    }

    // ---- identifiers -----------------------------------------------------

    pub fn next_person_id(&self) -> PersonId {
        next_id("P", self.people.keys())
    }

    pub fn next_family_id(&self) -> FamilyId {
        next_id("F", self.families.keys())
    }

    pub fn next_event_id(&self) -> EventId {
        let mut ids: Vec<EventId> = Vec::new();
        for person in self.people.values() {
            ids.extend(person.events.iter().map(|e| e.id.clone()));
        }
        for family in self.families.values() {
            ids.extend(family.events.iter().map(|e| e.id.clone()));
        }
        next_id("E", ids.iter())
    }

    pub fn next_place_id(&self) -> PlaceId {
        next_id("L", self.places.keys())
    }

    pub fn next_source_id(&self) -> SourceId {
        next_id("S", self.sources.keys())
    }

    pub fn next_media_id(&self) -> MediaId {
        next_id("M", self.media.keys())
    }

    pub fn next_task_id(&self) -> TaskId {
        next_id("T", self.research.iter().map(|t| &t.id))
    }

    // ---- people ----------------------------------------------------------

    pub fn person(&self, id: &str) -> Option<&Person> {
        self.people.get(id)
    }

    pub fn person_mut(&mut self, id: &str) -> Option<&mut Person> {
        self.people.get_mut(id)
    }

    pub fn people_sorted(&self) -> Vec<&Person> {
        let mut people: Vec<&Person> = self.people.values().collect();
        people.sort_by_key(|p| p.sort_key());
        people
    }

    pub fn people_recent(&self, limit: usize) -> Vec<&Person> {
        let mut people: Vec<&Person> = self.people.values().collect();
        people.sort_by(|a, b| b.modified.cmp(&a.modified));
        people.into_iter().take(limit).collect()
    }

    /// Create a person with a fresh id and a guaranteed name.
    pub fn create_person(&mut self, name: Name, sex: Sex) -> PersonId {
        let id = self.next_person_id();
        let mut person = Person::new(id.clone(), name, sex);
        person.touch_created();
        self.people.insert(id.clone(), person);
        self.touch();
        id
    }

    pub fn insert_person(&mut self, mut person: Person) -> PersonId {
        if !valid_id(&person.id, "P") || self.people.contains_key(&person.id) {
            person.id = self.next_person_id();
        }
        if person.created.is_empty() {
            person.touch_created();
        }
        person.ensure_name("(unnamed person)");
        let id = person.id.clone();
        self.people.insert(id.clone(), person);
        self.touch();
        id
    }

    pub fn remove_person(&mut self, id: &str) -> Option<Person> {
        let removed = self.people.remove(id)?;
        for family in self.families.values_mut() {
            family.partners.retain(|p| p != id);
            family.children.retain(|p| p != id);
        }
        self.families.retain(|_, f| !f.is_empty());
        let live_families: BTreeSet<FamilyId> = self.families.keys().cloned().collect();
        for person in self.people.values_mut() {
            person.fams.retain(|f| live_families.contains(f));
            person.famc.retain(|f| live_families.contains(f));
        }
        for media in self.media.values_mut() {
            media.people.retain(|p| p != id);
        }
        for source in self.sources.values_mut() {
            if source.person.as_deref() == Some(id) {
                source.person = None;
            }
        }
        for task in &mut self.research {
            if task.person.as_deref() == Some(id) {
                task.person = None;
            }
        }
        if self.meta.home_person.as_deref() == Some(id) {
            self.meta.home_person = None;
        }
        self.touch();
        Some(removed)
    }

    pub fn set_home(&mut self, id: Option<&str>) {
        self.meta.home_person = id.map(str::to_string);
        self.touch();
    }

    pub fn home_person(&self) -> Option<&Person> {
        self.meta
            .home_person
            .as_deref()
            .and_then(|id| self.people.get(id))
            .or_else(|| self.people_sorted().first().copied())
    }

    // ---- relationships ---------------------------------------------------

    pub fn parents(&self, id: &str) -> Vec<PersonId> {
        let Some(person) = self.people.get(id) else {
            return Vec::new();
        };
        let mut out = Vec::new();
        for fam_id in &person.famc {
            if let Some(family) = self.families.get(fam_id) {
                for partner in &family.partners {
                    if partner != id && !out.contains(partner) {
                        out.push(partner.clone());
                    }
                }
            }
        }
        out
    }

    pub fn children(&self, id: &str) -> Vec<PersonId> {
        let Some(person) = self.people.get(id) else {
            return Vec::new();
        };
        let mut out = Vec::new();
        for fam_id in &person.fams {
            if let Some(family) = self.families.get(fam_id) {
                for child in &family.children {
                    if !out.contains(child) {
                        out.push(child.clone());
                    }
                }
            }
        }
        out
    }

    pub fn partners(&self, id: &str) -> Vec<PersonId> {
        let Some(person) = self.people.get(id) else {
            return Vec::new();
        };
        let mut out = Vec::new();
        for fam_id in &person.fams {
            if let Some(family) = self.families.get(fam_id) {
                for partner in &family.partners {
                    if partner != id && !out.contains(partner) {
                        out.push(partner.clone());
                    }
                }
            }
        }
        out
    }

    pub fn siblings(&self, id: &str) -> Vec<PersonId> {
        let Some(person) = self.people.get(id) else {
            return Vec::new();
        };
        let mut out = Vec::new();
        for fam_id in &person.famc {
            if let Some(family) = self.families.get(fam_id) {
                for child in &family.children {
                    if child != id && !out.contains(child) {
                        out.push(child.clone());
                    }
                }
            }
        }
        out
    }

    pub fn spouses_families(&self, id: &str) -> Vec<&Family> {
        let Some(person) = self.people.get(id) else {
            return Vec::new();
        };
        person
            .fams
            .iter()
            .filter_map(|f| self.families.get(f))
            .collect()
    }

    pub fn parent_families(&self, id: &str) -> Vec<&Family> {
        let Some(person) = self.people.get(id) else {
            return Vec::new();
        };
        person
            .famc
            .iter()
            .filter_map(|f| self.families.get(f))
            .collect()
    }

    pub fn find_union(&self, a: &str, b: &str) -> Option<&Family> {
        self.families
            .values()
            .find(|f| f.has_partner(a) && f.has_partner(b))
    }

    pub fn find_union_in(&self, families: &[FamilyId], a: &str, b: &str) -> Option<&Family> {
        families
            .iter()
            .filter_map(|id| self.families.get(id))
            .find(|f| f.has_partner(a) && f.has_partner(b))
    }

    pub fn ensure_union(&mut self, a: &str, b: &str) -> FamilyId {
        if let Some(existing) = self.find_union(a, b) {
            return existing.id.clone();
        }
        let id = self.next_family_id();
        let mut family = Family::new(id.clone());
        family.partners = vec![a.to_string(), b.to_string()];
        self.families.insert(id.clone(), family);
        for person_id in [a, b] {
            if let Some(person) = self.people.get_mut(person_id) {
                if !person.fams.contains(&id) {
                    person.fams.push(id.clone());
                }
            }
        }
        self.touch();
        id
    }

    /// Family used when adding a child to `parent` without naming a partner.
    pub fn family_for_new_child(&mut self, parent: &str) -> FamilyId {
        if let Some(person) = self.people.get(parent) {
            if let Some(first) = person.fams.first() {
                if self.families.contains_key(first) {
                    return first.clone();
                }
            }
        }
        let id = self.next_family_id();
        let mut family = Family::new(id.clone());
        family.partners.push(parent.to_string());
        self.families.insert(id.clone(), family);
        if let Some(person) = self.people.get_mut(parent) {
            person.fams.push(id.clone());
        }
        self.touch();
        id
    }

    pub fn attach_child(&mut self, family: &str, child: &str) {
        if let Some(family) = self.families.get_mut(family) {
            if !family.children.iter().any(|c| c == child) {
                family.children.push(child.to_string());
            }
        }
        if let Some(person) = self.people.get_mut(child) {
            if !person.famc.iter().any(|f| f == family) {
                person.famc.push(family.to_string());
            }
        }
        self.touch();
    }

    pub fn attach_partner(&mut self, family: &str, partner: &str) {
        if let Some(family) = self.families.get_mut(family) {
            if !family.partners.iter().any(|p| p == partner) {
                family.partners.push(partner.to_string());
            }
        }
        if let Some(person) = self.people.get_mut(partner) {
            if !person.fams.iter().any(|f| f == family) {
                person.fams.push(family.to_string());
            }
        }
        self.touch();
    }

    /// Attach a parent to a child, reusing the child's existing parent family.
    ///
    /// Returns the family id. If the child already has two parents, a new
    /// family is created (this models adoptive or step parents honestly).
    pub fn add_parent(&mut self, child: &str, parent: &str, kind: ParentKind) -> FamilyId {
        let existing = self.people.get(child).and_then(|p| p.famc.first()).cloned();
        if let Some(family_id) = existing {
            if let Some(family) = self.families.get(&family_id) {
                if family.partners.len() < 2 && !family.has_partner(parent) {
                    self.attach_partner(&family_id, parent);
                    return family_id;
                }
            }
        }
        let id = self.next_family_id();
        let mut family = Family::new(id.clone());
        family.partners.push(parent.to_string());
        family.children.push(child.to_string());
        if kind == ParentKind::Adoptive {
            family.notes = "Adoptive parent".to_string();
        }
        self.families.insert(id.clone(), family);
        if let Some(person) = self.people.get_mut(parent) {
            if !person.fams.contains(&id) {
                person.fams.push(id.clone());
            }
        }
        if let Some(person) = self.people.get_mut(child) {
            if !person.famc.contains(&id) {
                person.famc.push(id.clone());
            }
        }
        self.touch();
        id
    }

    pub fn add_child(&mut self, parent: &str, child: &str) -> FamilyId {
        let family = self.family_for_new_child(parent);
        self.attach_child(&family, child);
        family
    }

    pub fn unlink_parent(&mut self, child: &str, parent: &str) {
        let family_ids: Vec<FamilyId> = self
            .people
            .get(child)
            .map(|p| p.famc.clone())
            .unwrap_or_default();
        for family_id in family_ids {
            if let Some(family) = self.families.get_mut(&family_id) {
                if family.has_partner(parent) && family.has_child(child) {
                    family.partners.retain(|p| p != parent);
                }
            }
        }
        let still_partner: Vec<FamilyId> = self
            .families
            .values()
            .filter(|f| f.has_partner(parent))
            .map(|f| f.id.clone())
            .collect();
        if let Some(person) = self.people.get_mut(parent) {
            person.fams.retain(|f| still_partner.contains(f));
        }
        self.cleanup_families();
        self.touch();
    }

    pub fn unlink_child(&mut self, parent: &str, child: &str) {
        let family_ids: Vec<FamilyId> = self
            .people
            .get(parent)
            .map(|p| p.fams.clone())
            .unwrap_or_default();
        for family_id in family_ids {
            if let Some(family) = self.families.get_mut(&family_id) {
                if family.has_partner(parent) && family.has_child(child) {
                    family.children.retain(|c| c != child);
                }
            }
        }
        if let Some(person) = self.people.get_mut(child) {
            person.famc.retain(|f| {
                self.families
                    .get(f)
                    .map(|fam| fam.has_child(child))
                    .unwrap_or(false)
            });
        }
        self.cleanup_families();
        self.touch();
    }

    pub fn remove_union(&mut self, family_id: &str) {
        if let Some(family) = self.families.remove(family_id) {
            for id in family.partners.iter().chain(family.children.iter()) {
                if let Some(person) = self.people.get_mut(id) {
                    person.fams.retain(|f| f != family_id);
                    person.famc.retain(|f| f != family_id);
                }
            }
        }
        self.touch();
    }

    pub fn cleanup_families(&mut self) {
        self.families.retain(|_, f| !f.is_empty());
        let live: BTreeSet<FamilyId> = self.families.keys().cloned().collect();
        for person in self.people.values_mut() {
            person.fams.retain(|f| live.contains(f));
            person.famc.retain(|f| live.contains(f));
        }
    }

    // ---- places / sources / media / tasks --------------------------------

    pub fn place_name(&self, id: Option<&str>) -> Option<&str> {
        let id = id?;
        self.places.get(id).map(|p| p.name.as_str())
    }

    pub fn place_display(&self, id: Option<&str>) -> Option<String> {
        let id = id?;
        self.places.get(id).map(|p| p.display())
    }

    pub fn ensure_place(&mut self, text: &str) -> Option<PlaceId> {
        let text = text.trim();
        if text.is_empty() {
            return None;
        }
        let lower = text.to_lowercase();
        if let Some(existing) = self
            .places
            .values()
            .find(|p| p.display().to_lowercase() == lower)
        {
            return Some(existing.id.clone());
        }
        let id = self.next_place_id();
        let place = Place::parse(id.clone(), text);
        self.places.insert(id.clone(), place);
        self.touch();
        Some(id)
    }

    pub fn source_title(&self, id: &str) -> Option<&str> {
        self.sources.get(id).map(|s| s.title.as_str())
    }

    pub fn add_event(&mut self, owner: &str, mut event: Event) -> EventId {
        if event.id.trim().is_empty() || self.event_exists(&event.id) {
            event.id = self.next_event_id();
        }
        let id = event.id.clone();
        if let Some(person) = self.people.get_mut(owner) {
            person.events.push(event);
            person.modified = crate::now_iso();
        } else if let Some(family) = self.families.get_mut(owner) {
            family.events.push(event);
        }
        self.touch();
        id
    }

    pub fn event_exists(&self, id: &str) -> bool {
        self.people
            .values()
            .any(|p| p.events.iter().any(|e| e.id == id))
            || self
                .families
                .values()
                .any(|f| f.events.iter().any(|e| e.id == id))
    }

    pub fn event(&self, id: &str) -> Option<(&Event, EventOwner)> {
        for (pid, person) in &self.people {
            if let Some(event) = person.events.iter().find(|e| e.id == id) {
                return Some((event, EventOwner::Person(pid.clone())));
            }
        }
        for (fid, family) in &self.families {
            if let Some(event) = family.events.iter().find(|e| e.id == id) {
                return Some((event, EventOwner::Family(fid.clone())));
            }
        }
        None
    }

    pub fn event_mut(&mut self, id: &str) -> Option<(&mut Event, EventOwner)> {
        let person_owner = self
            .people
            .iter()
            .find(|(_, p)| p.events.iter().any(|e| e.id == id))
            .map(|(pid, _)| pid.clone());
        if let Some(pid) = person_owner {
            let person = self.people.get_mut(&pid)?;
            let event = person.events.iter_mut().find(|e| e.id == id)?;
            return Some((event, EventOwner::Person(pid)));
        }
        let family_owner = self
            .families
            .iter()
            .find(|(_, f)| f.events.iter().any(|e| e.id == id))
            .map(|(fid, _)| fid.clone());
        if let Some(fid) = family_owner {
            let family = self.families.get_mut(&fid)?;
            let event = family.events.iter_mut().find(|e| e.id == id)?;
            return Some((event, EventOwner::Family(fid)));
        }
        None
    }

    pub fn delete_event(&mut self, id: &str) -> bool {
        for person in self.people.values_mut() {
            let len = person.events.len();
            person.events.retain(|e| e.id != id);
            if person.events.len() != len {
                self.touch();
                return true;
            }
        }
        for family in self.families.values_mut() {
            let len = family.events.len();
            family.events.retain(|e| e.id != id);
            if family.events.len() != len {
                self.touch();
                return true;
            }
        }
        false
    }

    pub fn all_events(&self) -> Vec<(&Event, EventOwner)> {
        let mut events: Vec<(&Event, EventOwner)> = Vec::new();
        for (pid, person) in &self.people {
            for event in &person.events {
                events.push((event, EventOwner::Person(pid.clone())));
            }
        }
        for (fid, family) in &self.families {
            for event in &family.events {
                events.push((event, EventOwner::Family(fid.clone())));
            }
        }
        events.sort_by_key(|(event, _)| event.date.sort_key());
        events
    }

    // ---- search ----------------------------------------------------------

    pub fn search(&self, query: &str, limit: usize) -> Vec<SearchHit> {
        let q = query.trim().to_lowercase();
        if q.is_empty() {
            return Vec::new();
        }
        let mut hits: Vec<SearchHit> = Vec::new();

        for person in self.people.values() {
            let mut fields: Vec<(String, &'static str)> = Vec::new();
            for name in &person.names {
                fields.push((name.display(), "name"));
                if !name.nickname.is_empty() {
                    fields.push((name.nickname.clone(), "nickname"));
                }
            }
            fields.push((person.notes.clone(), "note"));
            fields.push((person.tags.join(" "), "tag"));
            let haystack = fields
                .iter()
                .map(|(v, _)| v.to_lowercase())
                .collect::<Vec<_>>()
                .join(" ");
            if haystack.contains(&q) {
                let score = if person.display_name().to_lowercase().starts_with(&q) {
                    0
                } else if person.display_name().to_lowercase().contains(&q) {
                    1
                } else {
                    2
                };
                let context = if person.lifespan().is_empty() {
                    person.sex.label().to_string()
                } else {
                    format!("{} · {}", person.lifespan(), person.sex.label())
                };
                hits.push(SearchHit {
                    kind: SearchKind::Person,
                    id: person.id.clone(),
                    title: person.display_name(),
                    context,
                    score,
                });
            }
            if person.private && self.settings.privacy_mode {
                // Private people remain searchable only by name in privacy mode.
                continue;
            }
        }

        for place in self.places.values() {
            if place.display().to_lowercase().contains(&q) {
                hits.push(SearchHit {
                    kind: SearchKind::Place,
                    id: place.id.clone(),
                    title: place.display(),
                    context: "Place".to_string(),
                    score: 2,
                });
            }
        }
        for source in self.sources.values() {
            let hay = format!(
                "{} {} {} {}",
                source.title, source.author, source.publication, source.notes
            )
            .to_lowercase();
            if hay.contains(&q) {
                hits.push(SearchHit {
                    kind: SearchKind::Source,
                    id: source.id.clone(),
                    title: source.title.clone(),
                    context: "Source".to_string(),
                    score: 2,
                });
            }
        }
        for media in self.media.values() {
            let hay = format!("{} {} {}", media.title, media.caption, media.tags.join(" "))
                .to_lowercase();
            if hay.contains(&q) {
                hits.push(SearchHit {
                    kind: SearchKind::Media,
                    id: media.id.clone(),
                    title: media.display().to_string(),
                    context: media.kind.label().to_string(),
                    score: 2,
                });
            }
        }
        for task in &self.research {
            let hay = format!("{} {}", task.title, task.detail).to_lowercase();
            if hay.contains(&q) {
                hits.push(SearchHit {
                    kind: SearchKind::Task,
                    id: task.id.clone(),
                    title: task.title.clone(),
                    context: task.status.label().to_string(),
                    score: 2,
                });
            }
        }

        hits.sort_by(|a, b| a.score.cmp(&b.score).then_with(|| a.title.cmp(&b.title)));
        hits.truncate(limit);
        hits
    }

    // ---- merge / validate ------------------------------------------------

    /// Merge `remove` into `keep`, repairing families and references.
    pub fn merge_people(&mut self, keep: &str, remove: &str) -> bool {
        if keep == remove || !self.people.contains_key(keep) || !self.people.contains_key(remove) {
            return false;
        }
        let Some(other) = self.people.get(remove).cloned() else {
            return false;
        };

        // Repair families before dropping the duplicate.
        let family_ids: Vec<FamilyId> = self.families.keys().cloned().collect();
        for family_id in family_ids {
            let Some(family) = self.families.get_mut(&family_id) else {
                continue;
            };
            let mut changed = false;
            for partner in &mut family.partners {
                if partner == remove {
                    *partner = keep.to_string();
                    changed = true;
                }
            }
            for child in &mut family.children {
                if child == remove {
                    *child = keep.to_string();
                    changed = true;
                }
            }
            if changed {
                dedupe(&mut family.partners);
                dedupe(&mut family.children);
            }
        }

        let Some(merged) = self.people.get_mut(keep) else {
            return false;
        };
        for name in other.names {
            if !merged.names.iter().any(|n| n == &name) {
                merged.names.push(name);
            }
        }
        for event in other.events {
            if !merged.events.iter().any(|e| e.id == event.id) {
                merged.events.push(event);
            }
        }
        for citation in other.citations {
            if !merged.citations.iter().any(|c| c.source == citation.source) {
                merged.citations.push(citation);
            }
        }
        if !other.notes.trim().is_empty() {
            if !merged.notes.trim().is_empty() {
                merged.notes.push_str("\n\n");
            }
            merged.notes.push_str(other.notes.trim());
        }
        for tag in other.tags {
            if !merged.tags.contains(&tag) {
                merged.tags.push(tag);
            }
        }
        for media in other.media {
            if !merged.media.contains(&media) {
                merged.media.push(media);
            }
        }
        for family in other.famc {
            if !merged.famc.contains(&family) {
                merged.famc.push(family);
            }
        }
        for family in other.fams {
            if !merged.fams.contains(&family) {
                merged.fams.push(family);
            }
        }
        if merged.living.is_none() {
            merged.living = other.living;
        }
        merged.private &= other.private;

        for media in self.media.values_mut() {
            for person in &mut media.people {
                if person == remove {
                    *person = keep.to_string();
                }
            }
            dedupe(&mut media.people);
        }
        for source in self.sources.values_mut() {
            if source.person.as_deref() == Some(remove) {
                source.person = Some(keep.to_string());
            }
        }
        for task in &mut self.research {
            if task.person.as_deref() == Some(remove) {
                task.person = Some(keep.to_string());
            }
        }
        self.people.remove(remove);
        self.merge_duplicate_families();
        self.cleanup_families();
        self.touch();
        true
    }

    /// Collapse families with the same partner set (created by merges or
    /// imports) into one, carrying children and events across.
    pub fn merge_duplicate_families(&mut self) {
        loop {
            let ids: Vec<FamilyId> = self.families.keys().cloned().collect();
            let mut duplicate: Option<(FamilyId, FamilyId)> = None;
            'search: for (i, a) in ids.iter().enumerate() {
                let Some(fa) = self.families.get(a) else {
                    continue;
                };
                let mut pa = fa.partners.clone();
                pa.sort();
                for b in ids.iter().skip(i + 1) {
                    let Some(fb) = self.families.get(b) else {
                        continue;
                    };
                    let mut pb = fb.partners.clone();
                    pb.sort();
                    if !pa.is_empty() && pa == pb {
                        duplicate = Some((a.clone(), b.clone()));
                        break 'search;
                    }
                }
            }
            let Some((keep, remove)) = duplicate else {
                break;
            };

            let mut used: HashSet<String> = self
                .people
                .values()
                .flat_map(|p| p.events.iter())
                .chain(self.families.values().flat_map(|f| f.events.iter()))
                .map(|e| e.id.clone())
                .collect();
            let mut counter = used
                .iter()
                .filter_map(|id| id.strip_prefix('E'))
                .filter_map(|n| n.parse::<u64>().ok())
                .max()
                .unwrap_or(0)
                + 1;

            let Some(extra) = self.families.remove(&remove) else {
                continue;
            };
            if let Some(family) = self.families.get_mut(&keep) {
                for child in extra.children {
                    if !family.children.contains(&child) {
                        family.children.push(child);
                    }
                }
                for mut event in extra.events {
                    if event.id.is_empty() || used.contains(&event.id) {
                        event.id = format!("E{counter}");
                        counter += 1;
                        used.insert(event.id.clone());
                    }
                    family.events.push(event);
                }
                if !extra.notes.trim().is_empty() {
                    if !family.notes.trim().is_empty() {
                        family.notes.push_str("\n\n");
                    }
                    family.notes.push_str(extra.notes.trim());
                }
            }
            for person in self.people.values_mut() {
                for family in &mut person.fams {
                    if family == &remove {
                        *family = keep.clone();
                    }
                }
                for family in &mut person.famc {
                    if family == &remove {
                        *family = keep.clone();
                    }
                }
                dedupe(&mut person.fams);
                dedupe(&mut person.famc);
            }
        }
    }

    pub fn validate(&self) -> Vec<ValidationIssue> {
        let mut issues = Vec::new();
        let (today_year, _, _) = crate::today();

        for (id, person) in &self.people {
            if person.names.iter().all(|n| n.display().trim().is_empty()) {
                issues.push(ValidationIssue {
                    severity: Severity::Warning,
                    subject: id.clone(),
                    message: "Person has no name".to_string(),
                });
            }
            let birth = person.birth_year();
            let death = person.death_year();
            if let (Some(b), Some(d)) = (birth, death) {
                if d < b {
                    issues.push(ValidationIssue {
                        severity: Severity::Error,
                        subject: id.clone(),
                        message: format!("Death ({d}) is before birth ({b})"),
                    });
                }
            }
            if let Some(b) = birth {
                if b > today_year + 1 {
                    issues.push(ValidationIssue {
                        severity: Severity::Warning,
                        subject: id.clone(),
                        message: format!("Birth year {b} is in the future"),
                    });
                }
            }
            if person.living == Some(true) && person.death().is_some() {
                issues.push(ValidationIssue {
                    severity: Severity::Warning,
                    subject: id.clone(),
                    message: "Marked living but has a death event".to_string(),
                });
            }
            for family in person.famc.iter().chain(person.fams.iter()) {
                if !self.families.contains_key(family) {
                    issues.push(ValidationIssue {
                        severity: Severity::Error,
                        subject: id.clone(),
                        message: format!("References missing family {family}"),
                    });
                }
            }
        }

        for (id, family) in &self.families {
            if family.partners.is_empty() && family.children.is_empty() {
                issues.push(ValidationIssue {
                    severity: Severity::Error,
                    subject: id.clone(),
                    message: "Family has no people".to_string(),
                });
            }
            for partner in &family.partners {
                if !self.people.contains_key(partner) {
                    issues.push(ValidationIssue {
                        severity: Severity::Error,
                        subject: id.clone(),
                        message: format!("Missing partner {partner}"),
                    });
                }
                if family.children.contains(partner) {
                    issues.push(ValidationIssue {
                        severity: Severity::Error,
                        subject: id.clone(),
                        message: format!("{partner} is both partner and child"),
                    });
                }
            }
            for child in &family.children {
                if !self.people.contains_key(child) {
                    issues.push(ValidationIssue {
                        severity: Severity::Error,
                        subject: id.clone(),
                        message: format!("Missing child {child}"),
                    });
                }
            }
            let unique: HashSet<&String> = family.partners.iter().collect();
            if unique.len() != family.partners.len() {
                issues.push(ValidationIssue {
                    severity: Severity::Error,
                    subject: id.clone(),
                    message: "Duplicate partner in family".to_string(),
                });
            }
        }

        // Basic ancestor loop detection: a person cannot be their own ancestor.
        for id in self.people.keys() {
            let mut stack = self.parents(id);
            let mut seen = HashSet::new();
            while let Some(next) = stack.pop() {
                if next == *id {
                    issues.push(ValidationIssue {
                        severity: Severity::Error,
                        subject: id.clone(),
                        message: "Person is their own ancestor".to_string(),
                    });
                    break;
                }
                if seen.insert(next.clone()) {
                    stack.extend(self.parents(&next));
                }
            }
        }

        // Merge candidates: same display name and same birth year.
        let people: Vec<&Person> = self.people.values().collect();
        for (i, a) in people.iter().enumerate() {
            for b in people.iter().skip(i + 1) {
                if a.display_name().to_lowercase() == b.display_name().to_lowercase()
                    && a.birth_year() == b.birth_year()
                    && (a.birth_year().is_some() || a.display_name().trim().len() > 2)
                {
                    issues.push(ValidationIssue {
                        severity: Severity::Info,
                        subject: a.id.clone(),
                        message: format!(
                            "Possibly the same person as {} ({})",
                            b.display_name(),
                            b.id
                        ),
                    });
                }
            }
        }

        issues.sort_by_key(|issue| issue.severity.rank());
        issues
    }

    pub fn stats(&self) -> ProjectStats {
        compute_stats(self)
    }

    // ---- convenience constructors ---------------------------------------

    pub fn add_place(&mut self, place: Place) -> PlaceId {
        let mut place = place;
        if !valid_id(&place.id, "L") || self.places.contains_key(&place.id) {
            place.id = self.next_place_id();
        }
        let id = place.id.clone();
        self.places.insert(id.clone(), place);
        self.touch();
        id
    }

    pub fn add_source(&mut self, source: Source) -> SourceId {
        let mut source = source;
        if !valid_id(&source.id, "S") || self.sources.contains_key(&source.id) {
            source.id = self.next_source_id();
        }
        let id = source.id.clone();
        self.sources.insert(id.clone(), source);
        self.touch();
        id
    }

    pub fn add_media(&mut self, media: Media) -> MediaId {
        let mut media = media;
        if !valid_id(&media.id, "M") || self.media.contains_key(&media.id) {
            media.id = self.next_media_id();
        }
        let id = media.id.clone();
        self.media.insert(id.clone(), media);
        self.touch();
        id
    }

    pub fn add_task(&mut self, task: ResearchTask) -> TaskId {
        let mut task = task;
        if !valid_id(&task.id, "T") || self.research.iter().any(|t| t.id == task.id) {
            task.id = self.next_task_id();
        }
        let id = task.id.clone();
        self.research.push(task);
        self.touch();
        id
    }

    pub fn tasks_for(&self, person: &str) -> Vec<&ResearchTask> {
        self.research
            .iter()
            .filter(|t| t.person.as_deref() == Some(person))
            .collect()
    }

    pub fn open_tasks(&self) -> usize {
        self.research
            .iter()
            .filter(|t| t.status != TaskStatus::Done)
            .count()
    }

    /// All years mentioned by dated events, oldest first.
    pub fn date_range(&self) -> (Option<i32>, Option<i32>) {
        let mut min = None;
        let mut max = None;
        for (event, _) in self.all_events() {
            if let Some(year) = event.date.year {
                min = Some(min.map_or(year, |m: i32| m.min(year)));
                max = Some(max.map_or(year, |m: i32| m.max(year)));
            }
            if let Some(year) = event.date.end_year {
                max = Some(max.map_or(year, |m: i32| m.max(year)));
            }
        }
        (min, max)
    }
}

/// Where an event is stored.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EventOwner {
    Person(PersonId),
    Family(FamilyId),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ParentKind {
    Biological,
    Adoptive,
    Foster,
    Step,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SearchKind {
    Person,
    Place,
    Source,
    Media,
    Task,
}

impl SearchKind {
    pub fn label(self) -> &'static str {
        match self {
            Self::Person => "Person",
            Self::Place => "Place",
            Self::Source => "Source",
            Self::Media => "Media",
            Self::Task => "Task",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SearchHit {
    pub kind: SearchKind,
    pub id: String,
    pub title: String,
    pub context: String,
    pub score: u8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Severity {
    Error,
    Warning,
    Info,
}

impl Severity {
    pub fn label(self) -> &'static str {
        match self {
            Self::Error => "Error",
            Self::Warning => "Warning",
            Self::Info => "Info",
        }
    }

    pub fn rank(self) -> u8 {
        match self {
            Self::Error => 0,
            Self::Warning => 1,
            Self::Info => 2,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ValidationIssue {
    pub severity: Severity,
    pub subject: String,
    pub message: String,
}

fn dedupe<T: PartialEq + Clone>(values: &mut Vec<T>) {
    let mut result: Vec<T> = Vec::new();
    for value in values.iter() {
        if !result.contains(value) {
            result.push(value.clone());
        }
    }
    *values = result;
}

/// IDs are exported as GEDCOM xrefs, so keep them ASCII and space-free.
fn valid_id(id: &str, prefix: &str) -> bool {
    id.starts_with(prefix)
        && id.len() > prefix.len()
        && id.chars().all(|c| c.is_ascii_alphanumeric())
}

impl Person {
    pub(crate) fn touch_created(&mut self) {
        let now = crate::now_iso();
        if self.created.is_empty() {
            self.created = now.clone();
        }
        self.modified = now;
    }
}

/// A simple, deterministic display of a date range for headings.
pub fn range_label(project: &Project) -> String {
    let (min, max) = project.date_range();
    match (min, max) {
        (Some(a), Some(b)) if a != b => format!("{a}–{b}"),
        (Some(a), _) => a.to_string(),
        _ => "Dates not recorded".to_string(),
    }
}

/// Whether a date is empty in a way the UI can treat as "unset".
pub fn date_is_set(date: &KinDate) -> bool {
    date.year.is_some() || date.qualifier != DateQualifier::Unknown || !date.text.trim().is_empty()
}

/// Whether the event kind usually belongs to a couple.
pub fn family_event_kind(kind: EventKind) -> bool {
    kind.is_family_event()
}
