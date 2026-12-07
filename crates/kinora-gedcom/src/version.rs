use serde::{Deserialize, Serialize};

/// The GEDCOM line grammar Kinora can read and write.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum GedcomVersion {
    V551,
    #[default]
    V7018,
}

impl GedcomVersion {
    pub const ALL: [GedcomVersion; 2] = [GedcomVersion::V7018, GedcomVersion::V551];

    pub fn label(self) -> &'static str {
        match self {
            Self::V551 => "5.5.1",
            Self::V7018 => "7.0.18",
        }
    }

    pub fn short_label(self) -> &'static str {
        match self {
            Self::V551 => "5.5.1",
            Self::V7018 => "7.0.18",
        }
    }

    pub fn parse(value: &str) -> Self {
        let value = value.trim().to_ascii_lowercase();
        if value.starts_with("7") {
            Self::V7018
        } else {
            Self::V551
        }
    }

    /// Find `HEAD.GEDC.VERS` without fully parsing the document.
    pub fn detect(input: &str) -> Self {
        let mut in_gedc = false;
        for line in input.lines().take(200) {
            let Some((level, rest)) = line.split_once(' ') else {
                continue;
            };
            let level = level.trim().parse::<usize>().unwrap_or(99);
            let rest = rest.trim_start();
            let rest = if rest.starts_with('@') {
                rest.split_once(' ').map(|(_, tail)| tail).unwrap_or(rest)
            } else {
                rest
            };
            let (tag, value) = match rest.split_once(' ') {
                Some((tag, value)) => (tag.trim(), value.trim()),
                None => (rest.trim(), ""),
            };
            if level == 1 && tag.eq_ignore_ascii_case("GEDC") {
                in_gedc = true;
                continue;
            }
            if in_gedc && level == 2 && tag.eq_ignore_ascii_case("VERS") {
                return Self::parse(value);
            }
            if level <= 1 {
                in_gedc = false;
            }
        }
        // Header-less but 7-specific records are a strong signal.
        if input.lines().any(|line| {
            let upper = line.to_ascii_uppercase();
            upper.contains(" SNOTE ") || upper.contains("2 VERS 7.")
        }) {
            Self::V7018
        } else {
            Self::V551
        }
    }
}

impl std::fmt::Display for GedcomVersion {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.label())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_versions() {
        assert_eq!(
            GedcomVersion::detect("0 HEAD\n1 GEDC\n2 VERS 5.5.1\n2 FORM LINEAGE-LINKED\n"),
            GedcomVersion::V551
        );
        assert_eq!(
            GedcomVersion::detect("0 HEAD\n1 GEDC\n2 VERS 7.0.18\n1 CHAR UTF-8\n"),
            GedcomVersion::V7018
        );
        assert_eq!(
            GedcomVersion::detect("0 HEAD\n1 CHAR UTF-8\n0 @N1@ SNOTE a note\n"),
            GedcomVersion::V7018
        );
    }
}
