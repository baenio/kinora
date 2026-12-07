use serde::{Deserialize, Serialize};

use crate::event::Confidence;
use crate::id::{PersonId, SourceId};

/// A source: a record group, book, archive entry or website.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Source {
    pub id: SourceId,
    pub title: String,
    pub author: String,
    pub publication: String,
    pub repository: String,
    pub url: String,
    pub notes: String,
    /// Optional person this source is primarily about.
    pub person: Option<PersonId>,
}

impl Source {
    pub fn new(id: impl Into<String>, title: &str) -> Self {
        Self {
            id: id.into(),
            title: title.trim().to_string(),
            ..Self::default()
        }
    }

    pub fn citation_label(&self) -> String {
        let mut bits: Vec<&str> = vec![self.title.trim()];
        if !self.author.trim().is_empty() {
            bits.push(self.author.trim());
        }
        if !self.publication.trim().is_empty() {
            bits.push(self.publication.trim());
        }
        bits.into_iter()
            .filter(|s| !s.is_empty())
            .collect::<Vec<_>>()
            .join(" · ")
    }
}

/// A citation of a source for a specific fact or event.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Citation {
    pub source: SourceId,
    /// Page, entry or film number.
    pub page: String,
    pub quality: Confidence,
    pub note: String,
}
