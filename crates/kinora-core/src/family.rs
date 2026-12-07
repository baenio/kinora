use serde::{Deserialize, Serialize};

use crate::event::Event;
use crate::id::{FamilyId, PersonId};
use crate::source::Citation;

/// A union: up to two (or more) partners and their children.
///
/// Keeping the family as the relationship object means step, adoptive and
/// multiple unions work without special cases in the person record.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Family {
    pub id: FamilyId,
    pub partners: Vec<PersonId>,
    pub children: Vec<PersonId>,
    pub events: Vec<Event>,
    pub notes: String,
    pub private: bool,
    pub citations: Vec<Citation>,
}

impl Family {
    pub fn new(id: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            ..Self::default()
        }
    }

    pub fn has_partner(&self, person: &str) -> bool {
        self.partners.iter().any(|p| p == person)
    }

    pub fn has_child(&self, person: &str) -> bool {
        self.children.iter().any(|p| p == person)
    }

    pub fn partner_other_than(&self, person: &str) -> Option<&PersonId> {
        self.partners.iter().find(|p| p.as_str() != person)
    }

    pub fn marriage(&self) -> Option<&Event> {
        self.events
            .iter()
            .find(|e| e.kind == crate::event::EventKind::Marriage)
    }

    pub fn is_empty(&self) -> bool {
        self.partners.is_empty() && self.children.is_empty() && self.events.is_empty()
    }
}
