use serde::{Deserialize, Serialize};

use crate::date::KinDate;
use crate::id::{EventId, MediaId, PlaceId};
use crate::source::Citation;

/// The confidence a researcher assigns to a fact.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum Confidence {
    #[default]
    Normal,
    High,
    Low,
    Disputed,
}

impl Confidence {
    pub fn label(self) -> &'static str {
        match self {
            Self::Normal => "Normal",
            Self::High => "High",
            Self::Low => "Low",
            Self::Disputed => "Disputed",
        }
    }
}

/// Life events and facts. `Other` carries a free label in [`Event::other_label`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum EventKind {
    #[default]
    Other,
    Birth,
    Death,
    Burial,
    Cremation,
    Baptism,
    Christening,
    Marriage,
    Divorce,
    Engagement,
    Residence,
    Occupation,
    Education,
    Military,
    Immigration,
    Emigration,
    Census,
    Confirmation,
    Graduation,
    Retirement,
    Will,
    Probate,
    Award,
    Religion,
    Nationality,
}

impl EventKind {
    pub const ALL: [EventKind; 25] = [
        EventKind::Birth,
        EventKind::Death,
        EventKind::Burial,
        EventKind::Cremation,
        EventKind::Baptism,
        EventKind::Christening,
        EventKind::Marriage,
        EventKind::Divorce,
        EventKind::Engagement,
        EventKind::Residence,
        EventKind::Occupation,
        EventKind::Education,
        EventKind::Military,
        EventKind::Immigration,
        EventKind::Emigration,
        EventKind::Census,
        EventKind::Confirmation,
        EventKind::Graduation,
        EventKind::Retirement,
        EventKind::Will,
        EventKind::Probate,
        EventKind::Award,
        EventKind::Religion,
        EventKind::Nationality,
        EventKind::Other,
    ];

    /// Events that belong on a couple/family rather than one person.
    pub fn is_family_event(self) -> bool {
        matches!(
            self,
            EventKind::Marriage | EventKind::Divorce | EventKind::Engagement | EventKind::Residence
        )
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Other => "Fact",
            Self::Birth => "Birth",
            Self::Death => "Death",
            Self::Burial => "Burial",
            Self::Cremation => "Cremation",
            Self::Baptism => "Baptism",
            Self::Christening => "Christening",
            Self::Marriage => "Marriage",
            Self::Divorce => "Divorce",
            Self::Engagement => "Engagement",
            Self::Residence => "Residence",
            Self::Occupation => "Occupation",
            Self::Education => "Education",
            Self::Military => "Military service",
            Self::Immigration => "Immigration",
            Self::Emigration => "Emigration",
            Self::Census => "Census",
            Self::Confirmation => "Confirmation",
            Self::Graduation => "Graduation",
            Self::Retirement => "Retirement",
            Self::Will => "Will",
            Self::Probate => "Probate",
            Self::Award => "Award",
            Self::Religion => "Religion",
            Self::Nationality => "Nationality",
        }
    }

    /// A short glyph used in the UI instead of an icon font.
    pub fn glyph(self) -> &'static str {
        match self {
            Self::Birth => "✳",
            Self::Death => "✝",
            Self::Burial | Self::Cremation => "⚰",
            Self::Marriage | Self::Engagement => "⚭",
            Self::Divorce => "␣",
            Self::Baptism | Self::Christening | Self::Confirmation => "≈",
            Self::Residence => "⌂",
            Self::Occupation => "✎",
            Self::Education => "✎",
            Self::Military => "⚔",
            Self::Immigration => "→",
            Self::Emigration => "←",
            Self::Census => "▤",
            Self::Graduation => "✦",
            Self::Retirement => "☕",
            Self::Will | Self::Probate => "§",
            Self::Award => "★",
            Self::Religion => "☩",
            Self::Nationality => "◍",
            Self::Other => "•",
        }
    }

    pub fn english_name(self) -> &'static str {
        self.label()
    }
}

/// A single dated event or fact.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Event {
    pub id: EventId,
    pub kind: EventKind,
    /// Free label for `EventKind::Other`.
    pub other_label: String,
    pub date: KinDate,
    pub place: Option<PlaceId>,
    pub description: String,
    pub citations: Vec<Citation>,
    pub media: Vec<MediaId>,
    pub confidence: Confidence,
    pub private: bool,
}

impl Default for Event {
    fn default() -> Self {
        Self {
            id: String::new(),
            kind: EventKind::Other,
            other_label: String::new(),
            date: KinDate::default(),
            place: None,
            description: String::new(),
            citations: Vec::new(),
            media: Vec::new(),
            confidence: Confidence::Normal,
            private: false,
        }
    }
}

impl Event {
    pub fn new(id: impl Into<String>, kind: EventKind, date: KinDate) -> Self {
        Self {
            id: id.into(),
            kind,
            date,
            ..Self::default()
        }
    }

    pub fn label(&self) -> &str {
        if self.kind == EventKind::Other && !self.other_label.trim().is_empty() {
            self.other_label.trim()
        } else {
            self.kind.label()
        }
    }

    /// `Birth · 1900 · Chicago` style line without a trailing separator.
    pub fn summary(&self, place: Option<&str>) -> String {
        let mut bits = Vec::new();
        let date = self.date.display();
        if date != "Unknown" {
            bits.push(date);
        }
        if let Some(place) = place.filter(|p| !p.trim().is_empty()) {
            bits.push(place.to_string());
        }
        if !self.description.trim().is_empty() {
            bits.push(self.description.trim().to_string());
        }
        bits.join(" · ")
    }
}
