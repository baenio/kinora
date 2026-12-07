use std::collections::HashMap;
use std::fmt::Write as _;

use kinora_core::date::{DateQualifier, KinDate};
use kinora_core::event::{Confidence, Event, EventKind};
use kinora_core::person::{Person, Sex};
use kinora_core::{Family, Media, Project, Source};

use crate::GedcomVersion;

/// Export state shared across records. In GEDCOM 7 free text lives in shared
/// `SNOTE` records, so notes are collected while the tree is written.
struct ExportContext {
    version: GedcomVersion,
    notes: Vec<(String, String)>,
    note_ids: HashMap<String, String>,
}

impl ExportContext {
    fn new(version: GedcomVersion) -> Self {
        Self {
            version,
            notes: Vec::new(),
            note_ids: HashMap::new(),
        }
    }

    fn note_ref(&mut self, text: &str) -> String {
        let text = text.trim();
        if let Some(id) = self.note_ids.get(text) {
            return id.clone();
        }
        let id = format!("N{}", self.notes.len() + 1);
        self.notes.push((id.clone(), text.to_string()));
        self.note_ids.insert(text.to_string(), id.clone());
        id
    }
}

/// Serialize a project as GEDCOM. `version` selects 5.5.1 or 7.0.18.
///
/// Standard tags are used wherever GEDCOM has one; a small, namespaced set of
/// `_KINORA_*` tags preserves what GEDCOM cannot express (tags, privacy, media
/// kind, the home person, the project subtitle).
pub fn to_gedcom(project: &Project, version: GedcomVersion) -> String {
    let mut out = String::new();
    let mut ctx = ExportContext::new(version);
    let now = kinora_core::today();
    let today = format!("{} {} {}", now.2, month(now.1), now.0);

    line(&mut out, 0, None, "HEAD", "");
    line(&mut out, 1, None, "SOUR", "KINORA");
    line(&mut out, 2, None, "VERS", kinora_core::VERSION);
    line(&mut out, 2, None, "NAME", "Kinora");
    line(&mut out, 1, None, "DATE", &today);
    line(&mut out, 1, None, "SUBM", "@U1@");
    line(&mut out, 1, None, "GEDC", "");
    line(&mut out, 2, None, "VERS", version.label());
    if version == GedcomVersion::V551 {
        line(&mut out, 2, None, "FORM", "LINEAGE-LINKED");
    }
    line(&mut out, 1, None, "CHAR", "UTF-8");
    if version == GedcomVersion::V7018 {
        line(&mut out, 1, None, "LANG", "en");
    }
    value(&mut out, 1, "_KINORA_TITLE", &project.meta.title);
    value(&mut out, 1, "_KINORA_SUBTITLE", &project.meta.subtitle);
    value(&mut out, 1, "_KINORA_AUTHOR", &project.meta.author);
    value(
        &mut out,
        1,
        "_KINORA_DESCRIPTION",
        &project.meta.description,
    );
    if let Some(home) = &project.meta.home_person {
        line(&mut out, 1, None, "_KINORA_HOME", &format!("@{home}@"));
    }

    line(&mut out, 0, Some("@U1@"), "SUBM", "");
    line(&mut out, 1, None, "NAME", "Kinora");
    if version == GedcomVersion::V7018 {
        line(&mut out, 1, None, "LANG", "en");
    }

    for person in sorted_people(project) {
        person_record(&mut out, project, person, &mut ctx);
    }
    for family in sorted_families(project) {
        family_record(&mut out, project, family, &mut ctx);
    }
    for source in sorted_sources(project) {
        source_record(&mut out, source, &mut ctx);
    }
    for media in sorted_media(project) {
        media_record(&mut out, media);
    }
    if version == GedcomVersion::V7018 {
        for (id, text) in &ctx.notes {
            snote_record(&mut out, id, text);
        }
    }

    line(&mut out, 0, None, "TRLR", "");
    out
}

fn person_record(out: &mut String, project: &Project, person: &Person, ctx: &mut ExportContext) {
    let xref = format!("@{}@", person.id);
    line(out, 0, Some(&xref), "INDI", "");
    if person.names.is_empty() {
        line(out, 1, None, "NAME", "(unnamed person)");
    }
    for name in &person.names {
        let display = name.display();
        let gedcom_name = if name.surname.trim().is_empty() {
            display
        } else {
            let prefix = if name.prefix.trim().is_empty() {
                String::new()
            } else {
                format!("{} ", name.prefix.trim())
            };
            let given = if name.given.trim().is_empty() {
                String::new()
            } else {
                format!("{} ", name.given.trim())
            };
            let middle = if name.middle.trim().is_empty() {
                String::new()
            } else {
                format!("{} ", name.middle.trim())
            };
            let suffix = if name.suffix.trim().is_empty() {
                String::new()
            } else {
                format!(" {}", name.suffix.trim())
            };
            format!("{prefix}{given}{middle}/{}/{suffix}", name.surname.trim())
        };
        line(out, 1, None, "NAME", gedcom_name.trim());
        let level = 2;
        if !name.given.trim().is_empty() {
            line(out, level, None, "GIVN", name.given.trim());
        }
        if !name.middle.trim().is_empty() {
            line(out, level, None, "_MIDN", name.middle.trim());
        }
        if !name.surname.trim().is_empty() {
            line(out, level, None, "SURN", name.surname.trim());
        }
        if !name.prefix.trim().is_empty() {
            line(out, level, None, "NPFX", name.prefix.trim());
        }
        if !name.suffix.trim().is_empty() {
            line(out, level, None, "NSFX", name.suffix.trim());
        }
        if !name.nickname.trim().is_empty() {
            line(out, level, None, "NICK", name.nickname.trim());
        }
        write_note(out, level, "NOTE", &name.note, ctx);
    }

    let sex = match person.sex {
        Sex::Male => "M",
        Sex::Female => "F",
        Sex::Other => "O",
        Sex::Unknown => "U",
    };
    line(out, 1, None, "SEX", sex);

    for event in &person.events {
        event_record(out, 1, event, project, ctx);
    }

    for family in &person.famc {
        if project.families.contains_key(family) {
            line(out, 1, None, "FAMC", &format!("@{family}@"));
        }
    }
    for family in &person.fams {
        if project.families.contains_key(family) {
            line(out, 1, None, "FAMS", &format!("@{family}@"));
        }
    }

    if person.private {
        line(out, 1, None, "_KINORA_PRIVATE", "Y");
    }
    if let Some(living) = person.living {
        line(
            out,
            1,
            None,
            "_KINORA_LIVING",
            if living { "Y" } else { "N" },
        );
    }
    for tag in &person.tags {
        value(out, 1, "_KINORA_TAG", tag);
    }
    for citation in &person.citations {
        citation_record(out, 1, citation, ctx);
    }
    write_note(out, 1, "NOTE", &person.notes, ctx);
    for media in &person.media {
        if project.media.contains_key(media) {
            line(out, 1, None, "OBJE", &format!("@{media}@"));
        }
    }
}

fn family_record(out: &mut String, project: &Project, family: &Family, ctx: &mut ExportContext) {
    let xref = format!("@{}@", family.id);
    line(out, 0, Some(&xref), "FAM", "");
    let mut partners = family.partners.clone();
    partners.sort_by_key(|id| {
        project
            .person(id)
            .map(|p| match p.sex {
                Sex::Male => 0,
                Sex::Female => 1,
                _ => 2,
            })
            .unwrap_or(3)
    });
    let mut used_husb = false;
    let mut used_wife = false;
    for partner in &partners {
        let sex = project.person(partner).map(|p| p.sex).unwrap_or_default();
        let tag = match sex {
            Sex::Male if !used_husb => {
                used_husb = true;
                "HUSB"
            }
            Sex::Female if !used_wife => {
                used_wife = true;
                "WIFE"
            }
            _ if !used_husb => {
                used_husb = true;
                "HUSB"
            }
            _ => "WIFE",
        };
        line(out, 1, None, tag, &format!("@{partner}@"));
    }
    for child in &family.children {
        line(out, 1, None, "CHIL", &format!("@{child}@"));
    }
    for event in &family.events {
        event_record(out, 1, event, project, ctx);
    }
    if family.private {
        line(out, 1, None, "_KINORA_PRIVATE", "Y");
    }
    for citation in &family.citations {
        citation_record(out, 1, citation, ctx);
    }
    write_note(out, 1, "NOTE", &family.notes, ctx);
}

fn source_record(out: &mut String, source: &Source, ctx: &mut ExportContext) {
    let xref = format!("@{}@", source.id);
    line(out, 0, Some(&xref), "SOUR", "");
    value(out, 1, "TITL", &source.title);
    if !source.author.trim().is_empty() {
        value(out, 1, "AUTH", &source.author);
    }
    if !source.publication.trim().is_empty() {
        value(out, 1, "PUBL", &source.publication);
    }
    if !source.repository.trim().is_empty() {
        value(out, 1, "REPO", &source.repository);
    }
    if !source.url.trim().is_empty() {
        value(out, 1, "_KINORA_URL", &source.url);
    }
    if let Some(person) = &source.person {
        line(out, 1, None, "_KINORA_PERSON", &format!("@{person}@"));
    }
    write_note(out, 1, "NOTE", &source.notes, ctx);
}

fn media_record(out: &mut String, media: &Media) {
    let xref = format!("@{}@", media.id);
    line(out, 0, Some(&xref), "OBJE", "");
    if !media.path.trim().is_empty() {
        value(out, 1, "FILE", &media.path);
        if !media.mime.trim().is_empty() {
            value(out, 2, "FORM", &media.mime);
        }
    }
    value(out, 1, "TITL", &media.title);
    value(out, 1, "_KINORA_KIND", media.kind.label());
    if !media.caption.trim().is_empty() {
        value(out, 1, "_KINORA_CAPTION", &media.caption);
    }
    if kinora_core::project::date_is_set(&media.date) {
        line(out, 1, None, "_KINORA_DATE", &date_to_gedcom(&media.date));
    }
    for person in &media.people {
        line(out, 1, None, "_KINORA_PERSON", &format!("@{person}@"));
    }
    for tag in &media.tags {
        value(out, 1, "_KINORA_TAG", tag);
    }
}

fn event_record(
    out: &mut String,
    level: usize,
    event: &Event,
    project: &Project,
    ctx: &mut ExportContext,
) {
    let tag = event_tag(event.kind);
    let attribute = matches!(
        event.kind,
        EventKind::Occupation | EventKind::Education | EventKind::Religion | EventKind::Nationality
    );
    if attribute && !event.description.trim().is_empty() {
        value(out, level, tag, event.description.trim());
    } else {
        line(out, level, None, tag, "");
        write_note(out, level + 1, "NOTE", &event.description, ctx);
    }
    if event.kind == EventKind::Other && !event.other_label.trim().is_empty() {
        value(out, level + 1, "TYPE", event.other_label.trim());
    }
    if kinora_core::project::date_is_set(&event.date) {
        line(out, level + 1, None, "DATE", &date_to_gedcom(&event.date));
    }
    if let Some(place) = event.place.as_deref().and_then(|id| project.places.get(id)) {
        value(out, level + 1, "PLAC", &place.display());
    }
    for citation in &event.citations {
        citation_record(out, level + 1, citation, ctx);
    }
    for media in &event.media {
        line(out, level + 1, None, "OBJE", &format!("@{media}@"));
    }
    if event.private {
        line(out, level + 1, None, "_KINORA_PRIVATE", "Y");
    }
}

fn citation_record(
    out: &mut String,
    level: usize,
    citation: &kinora_core::Citation,
    ctx: &mut ExportContext,
) {
    line(out, level, None, "SOUR", &format!("@{}@", citation.source));
    if !citation.page.trim().is_empty() {
        value(out, level + 1, "PAGE", citation.page.trim());
    }
    let quay = match citation.quality {
        Confidence::High => "3",
        Confidence::Normal => "2",
        Confidence::Low => "1",
        Confidence::Disputed => "0",
    };
    line(out, level + 1, None, "QUAY", quay);
    write_note(out, level + 1, "NOTE", &citation.note, ctx);
}

fn event_tag(kind: EventKind) -> &'static str {
    match kind {
        EventKind::Birth => "BIRT",
        EventKind::Death => "DEAT",
        EventKind::Burial => "BURI",
        EventKind::Cremation => "CREM",
        EventKind::Baptism => "BAPM",
        EventKind::Christening => "CHR",
        EventKind::Marriage => "MARR",
        EventKind::Divorce => "DIV",
        EventKind::Engagement => "ENGA",
        EventKind::Residence => "RESI",
        EventKind::Occupation => "OCCU",
        EventKind::Education => "EDUC",
        EventKind::Military => "MILI",
        EventKind::Immigration => "IMMI",
        EventKind::Emigration => "EMIG",
        EventKind::Census => "CENS",
        EventKind::Confirmation => "CONF",
        EventKind::Graduation => "GRAD",
        EventKind::Retirement => "RETI",
        EventKind::Will => "WILL",
        EventKind::Probate => "PROB",
        EventKind::Award => "AWAR",
        EventKind::Religion => "RELI",
        EventKind::Nationality => "NATI",
        EventKind::Other => "EVEN",
    }
}

fn write_note(out: &mut String, level: usize, tag: &str, text: &str, ctx: &mut ExportContext) {
    let text = text.trim();
    if text.is_empty() {
        return;
    }
    if ctx.version == GedcomVersion::V7018 {
        let id = ctx.note_ref(text);
        line(out, level, None, tag, &format!("@{id}@"));
    } else {
        value(out, level, tag, text);
    }
}

fn snote_record(out: &mut String, id: &str, text: &str) {
    let xref = format!("@{id}@");
    let normalized = text.replace("\r\n", "\n").replace('\r', "\n");
    let mut first_line = true;
    for physical in normalized.split('\n') {
        let mut rest = physical;
        let mut current_tag = if first_line { "SNOTE" } else { "CONT" };
        loop {
            let take = 200;
            let (chunk, tail) = if rest.chars().count() > take {
                let mut cut = 0;
                for (idx, _) in rest.char_indices() {
                    if idx >= take {
                        cut = idx;
                        break;
                    }
                }
                if cut == 0 {
                    cut = rest.len();
                }
                (&rest[..cut], Some(&rest[cut..]))
            } else {
                (rest, None)
            };
            if first_line && current_tag == "SNOTE" {
                line(out, 0, Some(&xref), "SNOTE", chunk.trim_end());
                first_line = false;
            } else {
                line(out, 1, None, current_tag, chunk.trim_end());
            }
            match tail {
                Some(tail) if !tail.is_empty() => {
                    current_tag = "CONC";
                    rest = tail;
                }
                _ => break,
            }
        }
    }
}

/// A GEDCOM date expression, preserving modifiers.
pub fn date_to_gedcom(date: &KinDate) -> String {
    let single = |y: Option<i32>, m: Option<u8>, d: Option<u8>| -> String {
        match (y, m, d) {
            (Some(y), Some(m), Some(d)) => format!("{d} {} {y}", month(m)),
            (Some(y), Some(m), None) => format!("{} {y}", month(m)),
            (Some(y), None, _) => y.to_string(),
            _ => String::new(),
        }
    };
    let body = single(date.year, date.month, date.day);
    if body.is_empty() {
        return if date.text.trim().is_empty() {
            String::new()
        } else {
            format!("({})", date.text.trim())
        };
    }
    match date.qualifier {
        DateQualifier::Exact => body,
        DateQualifier::About => format!("ABT {body}"),
        DateQualifier::Before => format!("BEF {body}"),
        DateQualifier::After => format!("AFT {body}"),
        DateQualifier::Estimated => format!("EST {body}"),
        DateQualifier::Calculated => format!("CAL {body}"),
        DateQualifier::Between => {
            let end = single(date.end_year, date.end_month, date.end_day);
            format!("BET {body} AND {end}")
        }
        DateQualifier::Unknown => format!("({})", date.text.trim()),
    }
}

fn month(month: u8) -> &'static str {
    const MONTHS: [&str; 12] = [
        "JAN", "FEB", "MAR", "APR", "MAY", "JUN", "JUL", "AUG", "SEP", "OCT", "NOV", "DEC",
    ];
    MONTHS
        .get(month.saturating_sub(1) as usize)
        .copied()
        .unwrap_or("JAN")
}

fn line(out: &mut String, level: usize, xref: Option<&str>, tag: &str, value: &str) {
    let _ = write!(out, "{level} ");
    if let Some(xref) = xref {
        let _ = write!(out, "{xref} ");
    }
    let _ = write!(out, "{tag}");
    if !value.is_empty() {
        let _ = write!(out, " {value}");
    }
    out.push('\n');
}

/// Write a value, wrapping long lines and encoding embedded newlines as CONT.
fn value(out: &mut String, level: usize, tag: &str, text: &str) {
    let normalized = text.replace("\r\n", "\n").replace('\r', "\n");
    for (line_index, physical) in normalized.split('\n').enumerate() {
        let mut rest = physical;
        let mut current_tag = if line_index == 0 { tag } else { "CONT" };
        loop {
            let take = 220;
            let (chunk, tail) = if rest.chars().count() > take {
                let mut cut = 0;
                for (idx, _) in rest.char_indices() {
                    if idx >= take {
                        cut = idx;
                        break;
                    }
                }
                if cut == 0 {
                    cut = rest.len();
                }
                (&rest[..cut], Some(&rest[cut..]))
            } else {
                (rest, None)
            };
            line(out, level, None, current_tag, chunk.trim_end());
            match tail {
                Some(tail) if !tail.is_empty() => {
                    current_tag = "CONC";
                    rest = tail;
                }
                _ => break,
            }
        }
    }
}

fn sorted_people(project: &Project) -> Vec<&Person> {
    let mut people: Vec<&Person> = project.people.values().collect();
    people.sort_by_key(|p| numeric_id(&p.id));
    people
}

fn sorted_families(project: &Project) -> Vec<&Family> {
    let mut families: Vec<&Family> = project.families.values().collect();
    families.sort_by_key(|f| numeric_id(&f.id));
    families
}

fn sorted_sources(project: &Project) -> Vec<&Source> {
    let mut sources: Vec<&Source> = project.sources.values().collect();
    sources.sort_by_key(|s| numeric_id(&s.id));
    sources
}

fn sorted_media(project: &Project) -> Vec<&Media> {
    let mut media: Vec<&Media> = project.media.values().collect();
    media.sort_by_key(|m| numeric_id(&m.id));
    media
}

fn numeric_id(id: &str) -> (u64, String) {
    let number = id
        .chars()
        .skip_while(|c| c.is_ascii_alphabetic() || *c == '_')
        .collect::<String>()
        .parse::<u64>()
        .unwrap_or(u64::MAX);
    (number, id.to_string())
}
