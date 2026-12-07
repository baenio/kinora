//! Kinora core: the shared, dependency-light genealogy model.
//!
//! Everything in this crate is pure data and pure functions. The desktop app,
//! the browser build, the CLI and the MCP server all speak exactly this model,
//! and a project is a single portable JSON document.

pub mod charts;
pub mod date;
pub mod demo;
pub mod event;
pub mod family;
pub mod id;
pub mod media;
pub mod person;
pub mod place;
pub mod project;
pub mod relation;
pub mod reports;
pub mod research;
pub mod source;
pub mod stats;

pub use charts::{ChartEdge, ChartKind, ChartLayout, ChartNode, ChartOptions, EdgeKind};
pub use date::{DateQualifier, KinDate};
pub use event::{Confidence, Event, EventKind};
pub use family::Family;
pub use id::{
    EntityKind, EventId, FamilyId, MediaId, PersonId, PlaceId, ProjectId, SourceId, TaskId,
};
pub use media::{Media, MediaKind};
pub use person::{Name, Person, Sex};
pub use place::Place;
pub use project::{
    AutosaveMode, CornerStyle, Density, EventOwner, Meta, Palette, ParentKind, Project,
    ProjectSettings, SearchHit, SearchKind, Severity, ThemeMode, ValidationIssue,
};
pub use relation::Relation;
pub use reports::ReportKind;
pub use research::{ResearchTask, TaskStatus};
pub use source::{Citation, Source};
pub use stats::{Count, ProjectStats};

/// The file format identifier written into every `.kin` project.
pub const FORMAT: &str = "kinora/1";
/// Human-readable application version.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// A short ISO-8601 local timestamp, e.g. `2026-12-07T14:03:11`.
pub fn now_iso() -> String {
    let (y, m, d, hh, mm, ss) = id::now_parts();
    format!("{y:04}-{m:02}-{d:02}T{hh:02}:{mm:02}:{ss:02}")
}

/// Today as `(year, month, day)`.
pub fn today() -> (i32, u8, u8) {
    let (y, m, d, _, _, _) = id::now_parts();
    (y, m, d)
}
