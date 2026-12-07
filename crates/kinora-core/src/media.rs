use serde::{Deserialize, Serialize};

use crate::date::KinDate;
use crate::id::{MediaId, PersonId};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum MediaKind {
    #[default]
    Photo,
    Document,
    Audio,
    Video,
    Other,
}

impl MediaKind {
    pub const ALL: [MediaKind; 5] = [
        MediaKind::Photo,
        MediaKind::Document,
        MediaKind::Audio,
        MediaKind::Video,
        MediaKind::Other,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Photo => "Photo",
            Self::Document => "Document",
            Self::Audio => "Audio",
            Self::Video => "Video",
            Self::Other => "Other",
        }
    }

    pub fn glyph(self) -> &'static str {
        match self {
            Self::Photo => "▣",
            Self::Document => "▤",
            Self::Audio => "♪",
            Self::Video => "▶",
            Self::Other => "◇",
        }
    }
}

/// A local file or URL kept alongside the tree. Kinora never uploads it.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Media {
    pub id: MediaId,
    pub title: String,
    /// Absolute path, relative path, or URL.
    pub path: String,
    pub mime: String,
    pub kind: MediaKind,
    pub caption: String,
    pub date: KinDate,
    pub people: Vec<PersonId>,
    pub tags: Vec<String>,
}

impl Media {
    pub fn new(id: impl Into<String>, title: &str, kind: MediaKind) -> Self {
        Self {
            id: id.into(),
            title: title.trim().to_string(),
            kind,
            ..Self::default()
        }
    }

    pub fn display(&self) -> &str {
        if self.title.trim().is_empty() {
            self.path.as_str()
        } else {
            self.title.trim()
        }
    }
}
