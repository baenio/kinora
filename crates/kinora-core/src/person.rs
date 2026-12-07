use serde::{Deserialize, Serialize};

use crate::date::KinDate;
use crate::id::PersonId;
use crate::source::Citation;

/// Sex as recorded by the researcher. `Other` and `Unknown` are first-class.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum Sex {
    Male,
    Female,
    Other,
    #[default]
    Unknown,
}

impl Sex {
    pub const ALL: [Sex; 4] = [Sex::Male, Sex::Female, Sex::Other, Sex::Unknown];

    pub fn label(self) -> &'static str {
        match self {
            Self::Male => "Male",
            Self::Female => "Female",
            Self::Other => "Other",
            Self::Unknown => "Unknown",
        }
    }

    pub fn short(self) -> &'static str {
        match self {
            Self::Male => "M",
            Self::Female => "F",
            Self::Other => "O",
            Self::Unknown => "?",
        }
    }
}

/// One name for a person. The first name in [`Person::names`] is primary.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Name {
    pub prefix: String,
    pub given: String,
    pub middle: String,
    pub surname: String,
    pub suffix: String,
    pub nickname: String,
    pub note: String,
}

impl Name {
    pub fn new(given: &str, surname: &str) -> Self {
        Self {
            given: given.trim().to_string(),
            surname: surname.trim().to_string(),
            ..Self::default()
        }
    }

    /// Parse `John /Smith/` (GEDCOM), `John Smith`, or a single token.
    pub fn parse(input: &str) -> Self {
        let input = input.trim();
        if input.is_empty() {
            return Self::default();
        }
        if let (Some(start), Some(end)) = (input.find('/'), input.rfind('/')) {
            if end > start {
                let before = input[..start].trim();
                let surname = input[start + 1..end].trim();
                let after = input[end + 1..].trim();
                let mut name = Self::new(before, surname);
                if !after.is_empty() {
                    name.suffix = after.to_string();
                }
                return name;
            }
        }
        let mut parts: Vec<&str> = input.split_whitespace().collect();
        if parts.len() == 1 {
            return Self {
                given: parts[0].to_string(),
                ..Self::default()
            };
        }
        let surname = parts.pop().unwrap_or_default().to_string();
        let given = parts.join(" ");
        Self {
            given,
            surname,
            ..Self::default()
        }
    }

    pub fn display(&self) -> String {
        let mut parts: Vec<&str> = Vec::new();
        if !self.prefix.trim().is_empty() {
            parts.push(self.prefix.trim());
        }
        if !self.given.trim().is_empty() {
            parts.push(self.given.trim());
        }
        if !self.middle.trim().is_empty() {
            parts.push(self.middle.trim());
        }
        if !self.surname.trim().is_empty() {
            parts.push(self.surname.trim());
        }
        if !self.suffix.trim().is_empty() {
            parts.push(self.suffix.trim());
        }
        parts.join(" ")
    }

    pub fn soft_display(&self) -> String {
        let display = self.display();
        if display.is_empty() {
            "(unnamed person)".to_string()
        } else {
            display
        }
    }

    /// `Smith, John` for sorted lists.
    pub fn index_display(&self) -> String {
        let given = [self.given.trim(), self.middle.trim()]
            .iter()
            .filter(|s| !s.is_empty())
            .copied()
            .collect::<Vec<_>>()
            .join(" ");
        match (self.surname.trim(), given.as_str()) {
            ("", "") => "(unnamed person)".to_string(),
            ("", g) => g.to_string(),
            (s, "") => s.to_string(),
            (s, g) => format!("{s}, {g}"),
        }
    }

    pub fn initials(&self) -> String {
        let mut out = String::new();
        for part in [self.given.trim(), self.surname.trim()] {
            if let Some(c) = part.chars().next() {
                out.extend(c.to_uppercase());
            }
        }
        if out.is_empty() {
            "?".to_string()
        } else {
            out
        }
    }

    pub fn is_empty(&self) -> bool {
        self.display().is_empty()
    }
}

/// A person and their direct links. Relationships themselves live in families.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Person {
    pub id: PersonId,
    pub names: Vec<Name>,
    pub sex: Sex,
    pub events: Vec<crate::event::Event>,
    pub notes: String,
    pub media: Vec<crate::id::MediaId>,
    pub tags: Vec<String>,
    /// `None` lets Kinora infer from dates.
    pub living: Option<bool>,
    pub private: bool,
    /// Families in which this person is a child (adoptive families included).
    pub famc: Vec<crate::id::FamilyId>,
    /// Families in which this person is a partner.
    pub fams: Vec<crate::id::FamilyId>,
    pub citations: Vec<Citation>,
    pub created: String,
    pub modified: String,
}

impl Default for Person {
    fn default() -> Self {
        Self {
            id: String::new(),
            names: vec![Name::default()],
            sex: Sex::Unknown,
            events: Vec::new(),
            notes: String::new(),
            media: Vec::new(),
            tags: Vec::new(),
            living: None,
            private: false,
            famc: Vec::new(),
            fams: Vec::new(),
            citations: Vec::new(),
            created: String::new(),
            modified: String::new(),
        }
    }
}

impl Person {
    pub fn new(id: impl Into<String>, name: Name, sex: Sex) -> Self {
        let now = crate::now_iso();
        Self {
            id: id.into(),
            names: vec![name],
            sex,
            created: now.clone(),
            modified: now,
            ..Self::default()
        }
    }

    pub fn name(&self) -> Option<&Name> {
        self.names.first()
    }

    pub fn display_name(&self) -> String {
        self.name()
            .map(Name::soft_display)
            .unwrap_or_else(|| "(unnamed person)".to_string())
    }

    pub fn index_name(&self) -> String {
        self.name()
            .map(Name::index_display)
            .unwrap_or_else(|| "(unnamed person)".to_string())
    }

    pub fn initials(&self) -> String {
        self.name()
            .map(Name::initials)
            .unwrap_or_else(|| "?".into())
    }

    pub fn birth(&self) -> Option<&crate::event::Event> {
        self.events
            .iter()
            .find(|e| e.kind == crate::event::EventKind::Birth)
    }

    pub fn death(&self) -> Option<&crate::event::Event> {
        self.events
            .iter()
            .find(|e| e.kind == crate::event::EventKind::Death)
    }

    pub fn burial(&self) -> Option<&crate::event::Event> {
        self.events.iter().find(|e| {
            matches!(
                e.kind,
                crate::event::EventKind::Burial | crate::event::EventKind::Cremation
            )
        })
    }

    pub fn birth_year(&self) -> Option<i32> {
        self.birth().and_then(|e| e.date.year)
    }

    pub fn death_year(&self) -> Option<i32> {
        self.death().and_then(|e| e.date.year)
    }

    pub fn has_died(&self) -> bool {
        self.living == Some(false) || self.death().is_some()
    }

    pub fn is_living(&self) -> bool {
        match self.living {
            Some(v) => v,
            None => {
                if self.death().is_some() {
                    false
                } else if let Some(birth) = self.birth_year() {
                    let (today_year, _, _) = crate::today();
                    birth > today_year - 110
                } else {
                    true
                }
            }
        }
    }

    /// `1900–1980`, `b. 1900`, `d. 1980`, or an empty string.
    pub fn lifespan(&self) -> String {
        match (self.birth_year(), self.death_year()) {
            (Some(b), Some(d)) => {
                if b == d {
                    b.to_string()
                } else {
                    format!("{b}–{d}")
                }
            }
            (Some(b), None) => format!("b. {b}"),
            (None, Some(d)) => format!("d. {d}"),
            (None, None) => String::new(),
        }
    }

    /// Age at death, or current age for living people.
    pub fn age(&self) -> Option<i32> {
        let birth = self.birth()?.date.clone();
        if let Some(death) = self.death() {
            return birth.age_at(&death.date);
        }
        if !self.is_living() {
            return None;
        }
        let (y, m, d) = crate::today();
        birth.age_at(&KinDate::from_ymd(y, m, d))
    }

    pub fn event(&self, id: &str) -> Option<&crate::event::Event> {
        self.events.iter().find(|e| e.id == id)
    }

    pub fn event_mut(&mut self, id: &str) -> Option<&mut crate::event::Event> {
        self.events.iter_mut().find(|e| e.id == id)
    }

    pub fn primary_name_mut(&mut self) -> &mut Name {
        if self.names.is_empty() {
            self.names.push(Name::default());
        }
        &mut self.names[0]
    }

    pub fn sort_key(&self) -> (String, String, i32) {
        let name = self.name();
        let surname = name.map(|n| n.surname.to_lowercase()).unwrap_or_default();
        let given = name.map(|n| n.given.to_lowercase()).unwrap_or_default();
        (surname, given, self.birth_year().unwrap_or(i32::MAX))
    }

    /// Replace a person's names with one parsed free-form name when empty.
    pub fn ensure_name(&mut self, fallback: &str) {
        if self.names.is_empty() || self.names.iter().all(Name::is_empty) {
            self.names = vec![Name::parse(fallback)];
        }
    }
}
