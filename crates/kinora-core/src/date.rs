use serde::{Deserialize, Serialize};

/// How certain a date is. Mirrors GEDCOM's date modifiers.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum DateQualifier {
    #[default]
    Exact,
    About,
    Before,
    After,
    Between,
    Estimated,
    Calculated,
    Unknown,
}

impl DateQualifier {
    pub fn label(self) -> &'static str {
        match self {
            Self::Exact => "Exact",
            Self::About => "About",
            Self::Before => "Before",
            Self::After => "After",
            Self::Between => "Between",
            Self::Estimated => "Estimated",
            Self::Calculated => "Calculated",
            Self::Unknown => "Unknown",
        }
    }
}

/// A genealogy date: structured where possible, free text where not.
///
/// The original text is always preserved, so nothing a researcher typed is
/// lost when a date is only partially understood.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct KinDate {
    pub qualifier: DateQualifier,
    pub year: Option<i32>,
    pub month: Option<u8>,
    pub day: Option<u8>,
    pub end_year: Option<i32>,
    pub end_month: Option<u8>,
    pub end_day: Option<u8>,
    /// Original input; retained verbatim for search and audit.
    pub text: String,
}

impl Default for KinDate {
    fn default() -> Self {
        Self {
            qualifier: DateQualifier::Unknown,
            year: None,
            month: None,
            day: None,
            end_year: None,
            end_month: None,
            end_day: None,
            text: String::new(),
        }
    }
}

impl KinDate {
    pub fn from_ymd(year: i32, month: u8, day: u8) -> Self {
        Self {
            qualifier: DateQualifier::Exact,
            year: Some(year),
            month: Some(month),
            day: Some(day),
            end_year: None,
            end_month: None,
            end_day: None,
            text: format_year_month_day(year, month, day, false),
        }
    }

    pub fn from_year(year: i32) -> Self {
        Self {
            qualifier: DateQualifier::Exact,
            year: Some(year),
            ..Self::default()
        }
    }

    pub fn about(year: i32, month: u8, day: u8) -> Self {
        let mut date = Self::from_ymd(year, month, day);
        date.qualifier = DateQualifier::About;
        date
    }

    /// Parse a free-form date. Never fails: unknown text is retained.
    pub fn parse(input: &str) -> Self {
        let original = input.trim().to_string();
        if original.is_empty() || original == "?" {
            return Self {
                text: original,
                ..Self::default()
            };
        }

        let lower = original.to_lowercase();
        let mut qualifier = DateQualifier::Exact;
        let mut body = lower.as_str();

        let qualifier_prefixes: &[(&str, DateQualifier)] = &[
            ("about ", DateQualifier::About),
            ("abt ", DateQualifier::About),
            ("abt. ", DateQualifier::About),
            ("circa ", DateQualifier::About),
            ("c. ", DateQualifier::About),
            ("ca. ", DateQualifier::About),
            ("ca ", DateQualifier::About),
            ("~", DateQualifier::About),
            ("before ", DateQualifier::Before),
            ("bef ", DateQualifier::Before),
            ("bef. ", DateQualifier::Before),
            ("<", DateQualifier::Before),
            ("after ", DateQualifier::After),
            ("aft ", DateQualifier::After),
            ("aft. ", DateQualifier::After),
            (">", DateQualifier::After),
            ("estimated ", DateQualifier::Estimated),
            ("est. ", DateQualifier::Estimated),
            ("est ", DateQualifier::Estimated),
            ("calculated ", DateQualifier::Calculated),
            ("calc. ", DateQualifier::Calculated),
            ("calc ", DateQualifier::Calculated),
        ];
        for (prefix, q) in qualifier_prefixes {
            if let Some(rest) = body.strip_prefix(prefix) {
                qualifier = *q;
                body = rest.trim();
                break;
            }
        }

        // Between / from-to / range.
        for (a, b) in [
            ("between ", " and "),
            ("bet. ", " and "),
            ("bet ", " and "),
            ("from ", " to "),
        ] {
            if let Some(rest) = body.strip_prefix(a) {
                if let Some((left, right)) = rest.split_once(b) {
                    let (y1, m1, d1, ok1) = parse_single(left.trim());
                    let (y2, m2, d2, ok2) = parse_single(right.trim());
                    if ok1 || ok2 {
                        return Self {
                            qualifier: DateQualifier::Between,
                            year: y1,
                            month: m1,
                            day: d1,
                            end_year: y2,
                            end_month: m2,
                            end_day: d2,
                            text: original,
                        };
                    }
                }
            }
        }

        let (year, month, day, ok) = parse_single(body);
        if !ok {
            return Self {
                text: original,
                ..Self::default()
            };
        }

        Self {
            qualifier,
            year,
            month,
            day,
            end_year: None,
            end_month: None,
            end_day: None,
            text: original,
        }
    }

    pub fn is_empty(&self) -> bool {
        self.year.is_none() && self.text.trim().is_empty()
    }

    pub fn year(&self) -> Option<i32> {
        self.year
    }

    pub fn end_year(&self) -> Option<i32> {
        self.end_year.or(self.year)
    }

    /// Sort key; unknown dates sort last within a group.
    pub fn sort_key(&self) -> (i32, i32, i32, i32) {
        let y = self.year.unwrap_or(i32::MAX);
        let m = self.month.map(i32::from).unwrap_or(0);
        let d = self.day.map(i32::from).unwrap_or(0);
        let q = match self.qualifier {
            DateQualifier::Exact => 0,
            DateQualifier::About => 1,
            DateQualifier::Between => 2,
            DateQualifier::Before => 3,
            DateQualifier::After => 4,
            DateQualifier::Estimated => 5,
            DateQualifier::Calculated => 6,
            DateQualifier::Unknown => 7,
        };
        (y, m, d, q)
    }

    pub fn display(&self) -> String {
        if self.year.is_none() {
            return if self.text.trim().is_empty() {
                "Unknown".to_string()
            } else {
                self.text.trim().to_string()
            };
        }
        let single = format_parts(self.year, self.month, self.day);
        match self.qualifier {
            DateQualifier::Exact => single,
            DateQualifier::About => format!("c. {single}"),
            DateQualifier::Before => format!("before {single}"),
            DateQualifier::After => format!("after {single}"),
            DateQualifier::Between => {
                let end = format_parts(self.end_year, self.end_month, self.end_day);
                format!("{single} – {end}")
            }
            DateQualifier::Estimated => format!("est. {single}"),
            DateQualifier::Calculated => format!("calc. {single}"),
            DateQualifier::Unknown => single,
        }
    }

    /// Compact form for dense tables and chart nodes.
    pub fn short(&self) -> String {
        match (self.year, self.month, self.day) {
            (Some(y), _, _) => {
                if matches!(self.qualifier, DateQualifier::About) {
                    format!("c.{y}")
                } else if matches!(self.qualifier, DateQualifier::Before) {
                    format!("<{y}")
                } else if matches!(self.qualifier, DateQualifier::After) {
                    format!(">{y}")
                } else {
                    y.to_string()
                }
            }
            _ => "—".to_string(),
        }
    }

    /// Age at a later date, in whole years, when both years are known.
    pub fn age_at(&self, later: &KinDate) -> Option<i32> {
        let by = self.year?;
        let dy = later.year?;
        if dy < by {
            return None;
        }
        let mut age = dy - by;
        if let (Some(bm), Some(dm)) = (self.month, later.month) {
            if dm < bm {
                age -= 1;
            } else if dm == bm {
                if let (Some(bd), Some(dd)) = (self.day, later.day) {
                    if dd < bd {
                        age -= 1;
                    }
                }
            }
        }
        Some(age.max(0))
    }

    /// Swap in a normalized date while keeping the user's original text.
    pub fn set_from_text(&mut self, text: &str) {
        let parsed = Self::parse(text);
        let original = text.trim().to_string();
        *self = parsed;
        self.text = original;
    }
}

fn format_parts(year: Option<i32>, month: Option<u8>, day: Option<u8>) -> String {
    match (year, month, day) {
        (Some(y), Some(m), Some(d)) => format!("{d} {} {y}", month_name(m)),
        (Some(y), Some(m), None) => format!("{} {y}", month_name(m)),
        (Some(y), None, _) => y.to_string(),
        (None, Some(m), Some(d)) => format!("{d} {}", month_name(m)),
        (None, Some(m), None) => month_name(m).to_string(),
        _ => "Unknown".to_string(),
    }
}

fn format_year_month_day(year: i32, month: u8, day: u8, with_month: bool) -> String {
    if with_month {
        format!("{day} {} {year}", month_name(month))
    } else {
        format!("{year:04}-{month:02}-{day:02}")
    }
}

pub fn month_name(month: u8) -> &'static str {
    const MONTHS: [&str; 12] = [
        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ];
    MONTHS
        .get((month.saturating_sub(1)) as usize)
        .copied()
        .unwrap_or("Unknown")
}

fn parse_month(token: &str) -> Option<u8> {
    let t = token
        .trim_matches(|c: char| !c.is_alphabetic())
        .to_lowercase();
    if t.len() < 3 {
        return None;
    }
    let key = &t[..3];
    let months = [
        (["jan", "ene", "jän", "jan"].as_slice(), 1u8),
        (["feb", "fév", "fev"].as_slice(), 2),
        (["mar", "mär", "mrz"].as_slice(), 3),
        (["apr", "avr", "abr"].as_slice(), 4),
        (["may", "mai", "may", "mayo"].as_slice(), 5),
        (["jun", "juin", "jun"].as_slice(), 6),
        (["jul", "juil", "jul"].as_slice(), 7),
        (["aug", "aou", "ago"].as_slice(), 8),
        (["sep", "sept", "set"].as_slice(), 9),
        (["oct", "okt", "oct"].as_slice(), 10),
        (["nov"].as_slice(), 11),
        (["dec", "déc", "dez", "dic"].as_slice(), 12),
    ];
    for (aliases, value) in months {
        if aliases.iter().any(|a| a.starts_with(key) || key == *a) {
            return Some(value);
        }
    }
    None
}

fn parse_number(token: &str) -> Option<i32> {
    let t = token
        .trim_matches(|c: char| !c.is_ascii_digit() && c != '-')
        .trim();
    if t.is_empty() {
        return None;
    }
    t.parse::<i32>().ok()
}

/// Parse one date expression. Returns `(year, month, day, understood)`.
fn parse_single(input: &str) -> (Option<i32>, Option<u8>, Option<u8>, bool) {
    let s = input.trim().trim_matches(',').trim();
    if s.is_empty() {
        return (None, None, None, false);
    }

    // ISO: 1900-01-12
    if s.contains('-') && !s.starts_with('-') {
        let parts: Vec<&str> = s.split('-').filter(|p| !p.is_empty()).collect();
        if (2..=3).contains(&parts.len()) {
            if let (Some(y), Some(m)) = (parse_number(parts[0]), parse_number(parts[1])) {
                if (1..=12).contains(&m) && (1..=2200).contains(&y) {
                    let d = parts.get(2).and_then(|p| parse_number(p)).unwrap_or(1);
                    return (
                        Some(y),
                        Some(m as u8),
                        if (1..=31).contains(&d) {
                            Some(d as u8)
                        } else {
                            None
                        },
                        true,
                    );
                }
            }
        }
    }

    // Numeric with . / separators: 12.01.1900, 1/12/1900
    if (s.contains('.') || s.contains('/')) && s.chars().any(|c| c.is_ascii_digit()) {
        let sep = if s.contains('.') { '.' } else { '/' };
        let parts: Vec<&str> = s.split(sep).collect();
        if (2..=3).contains(&parts.len()) {
            let nums: Vec<i32> = parts.iter().filter_map(|p| parse_number(p)).collect();
            if nums.len() >= 2 {
                if parts.len() == 2 && nums[0] <= 12 && nums[1] > 31 {
                    return (Some(nums[1]), Some(nums[0] as u8), None, true);
                }
                if parts.len() == 3 {
                    let (y, m, d) = if nums[0] > 31 {
                        (nums[0], nums[1], nums[2])
                    } else if nums[2] > 31 {
                        (nums[2], nums[1], nums[0])
                    } else if nums[1] > 12 {
                        // MM/DD/YY
                        (nums[2], nums[0], nums[1])
                    } else {
                        (nums[2], nums[1], nums[0])
                    };
                    if (1..=12).contains(&m) && (1..=31).contains(&d) && (1..=2200).contains(&y) {
                        return (Some(y), Some(m as u8), Some(d as u8), true);
                    }
                }
            }
        }
    }

    let tokens: Vec<&str> = s
        .split_whitespace()
        .map(|t| t.trim_matches(','))
        .filter(|t| !t.is_empty())
        .filter(|t| {
            !matches!(
                t.to_lowercase().as_str(),
                "de" | "of" | "the" | "in" | "on" | "den" | "der"
            )
        })
        .collect();

    let mut year = None;
    let mut month = None;
    let mut day = None;
    let mut seen = false;

    for token in &tokens {
        if let Some(m) = parse_month(token) {
            if month.is_none() {
                month = Some(m);
                seen = true;
                continue;
            }
        }
        if let Some(n) = parse_number(token) {
            if (1..=12).contains(&n) && month.is_none() && token.len() <= 2 && tokens.len() == 3 {
                // Ambiguous two-digit token in `12 01 1900`: treat as day unless
                // a month name was also present.
                if day.is_none() && n <= 31 {
                    day = Some(n as u8);
                    seen = true;
                    continue;
                }
            }
            if n > 31 || (1000..=2200).contains(&n) {
                if year.is_none() {
                    year = Some(n);
                }
                seen = true;
            } else if (1..=31).contains(&n) && day.is_none() {
                day = Some(n as u8);
                seen = true;
            }
        }
    }

    // A single numeric token such as `1900` was picked up as the year.
    if tokens.len() == 1 {
        if let Some(n) = parse_number(tokens[0]) {
            if (1..=31).contains(&n) && month.is_none() {
                // Bare day without month is not a usable structured date.
                return (None, None, None, false);
            }
        }
    }

    if year.is_none() && month.is_none() {
        return (None, None, None, false);
    }
    if let (Some(d), None) = (day, month) {
        day = if d <= 31 { Some(d) } else { None };
    }
    (year, month, day, seen)
}

/// Formats a `(year, month, day)` for a compact UI label.
pub fn ymd_label(year: Option<i32>, month: Option<u8>, day: Option<u8>) -> String {
    format_parts(year, month, day)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_gedcom_dates() {
        let d = KinDate::parse("12 JAN 1900");
        assert_eq!(d.year, Some(1900));
        assert_eq!(d.month, Some(1));
        assert_eq!(d.day, Some(12));
        assert_eq!(d.qualifier, DateQualifier::Exact);

        let d = KinDate::parse("ABT 1880");
        assert_eq!(d.qualifier, DateQualifier::About);
        assert_eq!(d.year, Some(1880));

        let d = KinDate::parse("BEF 12 MAR 1901");
        assert_eq!(d.qualifier, DateQualifier::Before);
        assert_eq!(d.day, Some(12));

        let d = KinDate::parse("BET 1900 AND 1910");
        assert_eq!(d.qualifier, DateQualifier::Between);
        assert_eq!(d.end_year, Some(1910));
    }

    #[test]
    fn parses_iso_and_numeric() {
        assert_eq!(KinDate::parse("1900-01-12").day, Some(12));
        assert_eq!(KinDate::parse("12.01.1900").month, Some(1));
        assert_eq!(KinDate::parse("1/12/1900").year, Some(1900));
    }

    #[test]
    fn keeps_unknown_text() {
        let d = KinDate::parse("sometime after the war");
        assert_eq!(d.year, None);
        assert_eq!(d.display(), "sometime after the war");
    }

    #[test]
    fn age_handles_month_boundary() {
        let birth = KinDate::from_ymd(1900, 12, 31);
        let death = KinDate::from_ymd(1980, 6, 1);
        assert_eq!(birth.age_at(&death), Some(79));
    }
}
