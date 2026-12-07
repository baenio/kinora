use std::fmt;

use serde::{Deserialize, Serialize};

macro_rules! id_type {
    ($name:ident, $doc:literal) => {
        #[doc = $doc]
        pub type $name = String;
    };
}

id_type!(ProjectId, "Identifier of a project document.");
id_type!(PersonId, "Identifier of a person, e.g. `P12`.");
id_type!(FamilyId, "Identifier of a family/union, e.g. `F3`.");
id_type!(EventId, "Identifier of an event, e.g. `E7`.");
id_type!(PlaceId, "Identifier of a place, e.g. `L2`.");
id_type!(SourceId, "Identifier of a source, e.g. `S4`.");
id_type!(MediaId, "Identifier of a media item, e.g. `M9`.");
id_type!(TaskId, "Identifier of a research task, e.g. `T1`.");

/// Next free identifier for a prefix, given existing keys.
///
/// IDs are intentionally human-readable and stable (`P1`, `P2`, ...) so they
/// work well in a CLI, a JSON control channel and an agent's prompt.
pub fn next_id<'a>(prefix: &str, existing: impl Iterator<Item = &'a String>) -> String {
    let mut highest = 0u64;
    for key in existing {
        let Some(rest) = key.strip_prefix(prefix) else {
            continue;
        };
        if let Ok(n) = rest.parse::<u64>() {
            highest = highest.max(n);
        }
    }
    format!("{prefix}{}", highest + 1)
}

/// Compact structural fingerprint used to detect genuine changes before
/// recording an undo step. Two projects with the same fingerprint are equal.
pub fn fingerprint<T: Serialize>(value: &T) -> u64 {
    use std::hash::{Hash, Hasher};
    let json = serde_json::to_string(value).unwrap_or_default();
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    json.hash(&mut hasher);
    hasher.finish()
}

/// Milliseconds since the Unix epoch, on native and on wasm.
pub fn now_millis() -> u64 {
    #[cfg(target_arch = "wasm32")]
    {
        js_sys::Date::now() as u64
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        use std::time::{SystemTime, UNIX_EPOCH};
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_millis() as u64)
            .unwrap_or(0)
    }
}

/// A tiny deterministic id for UI widgets or ephemeral records.
pub fn short_uid() -> String {
    format!("{:x}", now_millis())
}

/// Convert a unix day count into a civil `(year, month, day)`.
///
/// Howard Hinnant's `civil_from_days` algorithm. Kept here so the core has no
/// date-library dependency and works identically on desktop and wasm.
pub fn civil_from_days(z: i64) -> (i32, u8, u8) {
    let z = z + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let mut y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    if m <= 2 {
        y += 1;
    }
    (y as i32, m as u8, d as u8)
}

/// Convert a civil date to a unix day count.
pub fn days_from_civil(year: i32, month: u8, day: u8) -> i64 {
    let y = if month <= 2 { year - 1 } else { year } as i64;
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400;
    let mp = (month as i64 + 9) % 12;
    let doy = (153 * mp + 2) / 5 + day as i64 - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

/// `(year, month, day, hour, minute, second)` in UTC.
pub fn now_parts() -> (i32, u8, u8, u8, u8, u8) {
    let secs = (now_millis() / 1000) as i64;
    let days = secs.div_euclid(86_400);
    let rem = secs.rem_euclid(86_400);
    let (y, m, d) = civil_from_days(days);
    (
        y,
        m,
        d,
        (rem / 3600) as u8,
        ((rem % 3600) / 60) as u8,
        (rem % 60) as u8,
    )
}

/// `Jane Doe`
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DisplayName(pub String);

impl fmt::Display for DisplayName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// A stable index of every entity kind in the project, used by the UI.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EntityKind {
    Person,
    Family,
    Event,
    Place,
    Source,
    Media,
    Task,
}

impl EntityKind {
    pub fn id_prefix(self) -> &'static str {
        match self {
            Self::Person => "P",
            Self::Family => "F",
            Self::Event => "E",
            Self::Place => "L",
            Self::Source => "S",
            Self::Media => "M",
            Self::Task => "T",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Person => "Person",
            Self::Family => "Family",
            Self::Event => "Event",
            Self::Place => "Place",
            Self::Source => "Source",
            Self::Media => "Media",
            Self::Task => "Research task",
        }
    }
}
