use std::collections::HashMap;

use kinora_core::date::KinDate;
use kinora_core::event::{Confidence, Event, EventKind};
use kinora_core::id::{FamilyId, MediaId, PersonId, PlaceId, SourceId};
use kinora_core::media::{Media, MediaKind};
use kinora_core::person::{Name, Person, Sex};
use kinora_core::place::Place;
use kinora_core::project::Project;
use kinora_core::source::{Citation, Source};
use kinora_core::Family;

use crate::GedcomVersion;

use crate::GedcomError;

struct Raw {
    level: usize,
    xref: Option<String>,
    tag: String,
    value: String,
    children: Vec<usize>,
}

pub fn detect_version(input: &str) -> GedcomVersion {
    GedcomVersion::detect(input)
}

pub fn from_gedcom(input: &str) -> Result<Project, GedcomError> {
    from_gedcom_with_version(input).map(|(project, _)| project)
}

pub fn from_gedcom_with_version(input: &str) -> Result<(Project, GedcomVersion), GedcomError> {
    let version = GedcomVersion::detect(input);
    let (arena, roots) = tokenize(input)?;
    let has_head = roots.iter().any(|i| arena[*i].tag == "HEAD");
    let indi: Vec<usize> = roots
        .iter()
        .copied()
        .filter(|i| arena[*i].tag == "INDI")
        .collect();
    let fam: Vec<usize> = roots
        .iter()
        .copied()
        .filter(|i| arena[*i].tag == "FAM")
        .collect();
    if !has_head && indi.is_empty() && fam.is_empty() {
        return Err(GedcomError::NotGedcom);
    }

    let mut project = Project::new("Imported tree");
    let mut shared_notes: HashMap<String, String> = HashMap::new();
    for root in &roots {
        if arena[*root].tag == "SNOTE" || arena[*root].tag == "NOTE" {
            if let Some(xref) = &arena[*root].xref {
                shared_notes.insert(xref.clone(), text(&arena, *root));
            }
        }
    }
    if let Some(head) = roots.iter().copied().find(|i| arena[*i].tag == "HEAD") {
        apply_header(&mut project, &arena, head);
    }

    let mut person_map: HashMap<String, PersonId> = HashMap::new();
    for idx in &indi {
        let Some(xref) = arena[*idx].xref.clone() else {
            continue;
        };
        if person_map.contains_key(&xref) {
            continue;
        }
        let id = project.next_person_id();
        let person = Person {
            id: id.clone(),
            names: Vec::new(),
            created: kinora_core::now_iso(),
            modified: kinora_core::now_iso(),
            ..Person::default()
        };
        project.people.insert(id.clone(), person);
        person_map.insert(xref, id);
    }

    let mut family_map: HashMap<String, FamilyId> = HashMap::new();
    for idx in &fam {
        let Some(xref) = arena[*idx].xref.clone() else {
            continue;
        };
        if family_map.contains_key(&xref) {
            continue;
        }
        let id = project.next_family_id();
        project.families.insert(id.clone(), Family::new(id.clone()));
        family_map.insert(xref, id);
    }

    let mut source_map: HashMap<String, SourceId> = HashMap::new();
    for root in &roots {
        if arena[*root].tag != "SOUR" {
            continue;
        }
        if let Some(xref) = &arena[*root].xref {
            let id = project.next_source_id();
            let mut source = Source::new(id.clone(), "");
            source.title = format!("Source {id}");
            project.sources.insert(id.clone(), source);
            source_map.insert(xref.clone(), id);
        }
    }

    let mut media_map: HashMap<String, MediaId> = HashMap::new();
    for root in &roots {
        if arena[*root].tag != "OBJE" {
            continue;
        }
        if let Some(xref) = &arena[*root].xref {
            let id = project.next_media_id();
            project
                .media
                .insert(id.clone(), Media::new(id.clone(), "", MediaKind::Other));
            media_map.insert(xref.clone(), id);
        }
    }

    let mut place_map: HashMap<String, PlaceId> = HashMap::new();
    seed_places(&mut project, &mut place_map);

    // People.
    for idx in &indi {
        let Some(xref) = arena[*idx].xref.clone() else {
            continue;
        };
        let Some(pid) = person_map.get(&xref).cloned() else {
            continue;
        };
        let person = read_person(
            &mut project,
            &arena,
            *idx,
            pid.clone(),
            &family_map,
            &source_map,
            &media_map,
            &mut place_map,
            &shared_notes,
        );
        project.people.insert(pid, person);
    }

    // Families.
    for idx in &fam {
        let Some(xref) = arena[*idx].xref.clone() else {
            continue;
        };
        let Some(fid) = family_map.get(&xref).cloned() else {
            continue;
        };
        let family = read_family(
            &mut project,
            &arena,
            *idx,
            fid.clone(),
            &person_map,
            &source_map,
            &media_map,
            &mut place_map,
            &shared_notes,
        );
        project.families.insert(fid, family);
    }

    // Sources.
    for root in &roots {
        if arena[*root].tag != "SOUR" {
            continue;
        }
        let Some(xref) = &arena[*root].xref else {
            continue;
        };
        let Some(sid) = source_map.get(xref).cloned() else {
            continue;
        };
        let mut source = project
            .sources
            .get(&sid)
            .cloned()
            .unwrap_or_else(|| Source::new(sid.clone(), ""));
        if let Some(child) = child(&arena, *root, "TITL") {
            source.title = text(&arena, child);
        }
        if source.title.trim().is_empty() {
            source.title = format!("Source {sid}");
        }
        if let Some(child) = child(&arena, *root, "AUTH") {
            source.author = text(&arena, child);
        }
        if let Some(child) = child(&arena, *root, "PUBL") {
            source.publication = text(&arena, child);
        }
        if let Some(child) = child(&arena, *root, "REPO") {
            source.repository = text(&arena, child);
        }
        if let Some(child) = child(&arena, *root, "_KINORA_URL") {
            source.url = text(&arena, child);
        } else if let Some(child) = child(&arena, *root, "WWW") {
            source.url = text(&arena, child);
        }
        if let Some(child) = child(&arena, *root, "NOTE") {
            source.notes = note_text(&arena, child, &shared_notes);
        }
        if let Some(child) = child(&arena, *root, "_KINORA_PERSON") {
            if let Some(pid) = reference(&text(&arena, child)).and_then(|r| person_map.get(&r)) {
                source.person = Some(pid.clone());
            }
        }
        project.sources.insert(sid, source);
    }

    // Media.
    for root in &roots {
        if arena[*root].tag != "OBJE" {
            continue;
        }
        let Some(xref) = &arena[*root].xref else {
            continue;
        };
        let Some(mid) = media_map.get(xref).cloned() else {
            continue;
        };
        let mut media = project
            .media
            .get(&mid)
            .cloned()
            .unwrap_or_else(|| Media::new(mid.clone(), "", MediaKind::Other));
        if let Some(file) = child(&arena, *root, "FILE") {
            media.path = text(&arena, file);
            if let Some(form) = child(&arena, file, "FORM") {
                media.mime = text(&arena, form);
            }
        }
        if let Some(child) = child(&arena, *root, "TITL") {
            media.title = text(&arena, child);
        }
        if let Some(child) = child(&arena, *root, "FORM") {
            media.mime = text(&arena, child);
        }
        if let Some(child) = child(&arena, *root, "_KINORA_KIND") {
            media.kind = media_kind(&text(&arena, child));
        }
        if let Some(child) = child(&arena, *root, "_KINORA_CAPTION") {
            media.caption = text(&arena, child);
        }
        if let Some(child) = child(&arena, *root, "_KINORA_DATE") {
            media.date = KinDate::parse(&text(&arena, child));
        }
        for tag_child in children(&arena, *root, "_KINORA_TAG") {
            media.tags.push(text(&arena, tag_child));
        }
        for person_child in children(&arena, *root, "_KINORA_PERSON") {
            if let Some(pid) =
                reference(&text(&arena, person_child)).and_then(|r| person_map.get(&r))
            {
                if !media.people.contains(pid) {
                    media.people.push(pid.clone());
                }
            }
        }
        if media.title.trim().is_empty() {
            media.title = media
                .path
                .rsplit(['/', '\\'])
                .next()
                .unwrap_or("Untitled media")
                .to_string();
        }
        project.media.insert(mid, media);
    }

    // Home person and project metadata that depends on the maps.
    if let Some(head) = roots.iter().copied().find(|i| arena[*i].tag == "HEAD") {
        if let Some(home) = child(&arena, head, "_KINORA_HOME") {
            if let Some(pid) = reference(&text(&arena, home)).and_then(|r| person_map.get(&r)) {
                project.meta.home_person = Some(pid.clone());
            }
        }
    }

    for person in project.people.values_mut() {
        if person.names.is_empty() {
            person.names.push(Name::default());
        }
        if person.created.is_empty() {
            person.created = kinora_core::now_iso();
        }
        person.modified = kinora_core::now_iso();
    }
    for person in project.people.values() {
        for family in &person.famc {
            if let Some(family) = project.families.get_mut(family) {
                if !family.children.contains(&person.id) {
                    family.children.push(person.id.clone());
                }
            }
        }
        for family in &person.fams {
            if let Some(family) = project.families.get_mut(family) {
                if !family.partners.contains(&person.id) {
                    family.partners.push(person.id.clone());
                }
            }
        }
    }
    for family in project.families.values() {
        for partner in &family.partners {
            if let Some(person) = project.people.get_mut(partner) {
                if !person.fams.contains(&family.id) {
                    person.fams.push(family.id.clone());
                }
            }
        }
        for child_id in &family.children {
            if let Some(person) = project.people.get_mut(child_id) {
                if !person.famc.contains(&family.id) {
                    person.famc.push(family.id.clone());
                }
            }
        }
    }
    project.merge_duplicate_families();
    project.cleanup_families();
    project.meta.imported_from = format!("GEDCOM {}", version.label());
    project.touch();
    Ok((project, version))
}

fn tokenize(input: &str) -> Result<(Vec<Raw>, Vec<usize>), GedcomError> {
    let mut arena: Vec<Raw> = Vec::new();
    let mut roots: Vec<usize> = Vec::new();
    let mut stack: Vec<usize> = Vec::new();
    for (line_number, raw) in input.lines().enumerate() {
        let raw = raw.trim_end_matches('\r');
        let trimmed = raw.trim();
        if trimmed.is_empty() || trimmed.starts_with("//") {
            continue;
        }
        let Some((level_text, rest)) = raw.split_once(' ') else {
            return Err(GedcomError::Parse {
                line: line_number + 1,
                message: "expected `<level> <tag> <value>`".to_string(),
            });
        };
        let level = level_text
            .trim()
            .parse::<usize>()
            .map_err(|_| GedcomError::Parse {
                line: line_number + 1,
                message: format!("invalid level `{}`", level_text.trim()),
            })?;
        let rest = rest.trim_start();
        let (xref, rest) = if rest.starts_with('@') {
            match rest.split_once(' ') {
                Some((xref, tail)) => (
                    Some(xref.trim().trim_matches('@').to_string()),
                    tail.trim_start(),
                ),
                None => (Some(rest.trim().trim_matches('@').to_string()), ""),
            }
        } else {
            (None, rest)
        };
        let (tag, value) = match rest.split_once(' ') {
            Some((tag, value)) => (tag.trim().to_ascii_uppercase(), value.trim().to_string()),
            None => (rest.trim().to_ascii_uppercase(), String::new()),
        };
        if tag.is_empty() {
            continue;
        }
        let index = arena.len();
        arena.push(Raw {
            level,
            xref,
            tag,
            value,
            children: Vec::new(),
        });
        while let Some(&top) = stack.last() {
            if arena[top].level >= level {
                stack.pop();
            } else {
                break;
            }
        }
        if let Some(&parent) = stack.last() {
            arena[parent].children.push(index);
        } else {
            roots.push(index);
        }
        stack.push(index);
        let _ = raw;
    }
    if arena.is_empty() {
        return Err(GedcomError::NotGedcom);
    }
    Ok((arena, roots))
}

fn child(arena: &[Raw], node: usize, tag: &str) -> Option<usize> {
    arena[node]
        .children
        .iter()
        .copied()
        .find(|child| arena[*child].tag == tag)
}

fn children(arena: &[Raw], node: usize, tag: &str) -> Vec<usize> {
    arena[node]
        .children
        .iter()
        .copied()
        .filter(|child| arena[*child].tag == tag)
        .collect()
}

fn text(arena: &[Raw], node: usize) -> String {
    let mut out = arena[node].value.clone();
    for &child in &arena[node].children {
        match arena[child].tag.as_str() {
            "CONT" => {
                out.push('\n');
                out.push_str(&arena[child].value);
            }
            "CONC" => out.push_str(&arena[child].value),
            _ => {}
        }
    }
    out.trim().to_string()
}

fn note_text(arena: &[Raw], node: usize, notes: &HashMap<String, String>) -> String {
    let raw = text(arena, node);
    if let Some(reference) = reference(&raw) {
        notes.get(&reference).cloned().unwrap_or(raw)
    } else {
        raw
    }
}

fn reference(value: &str) -> Option<String> {
    let value = value.trim();
    if value.starts_with('@') && value.ends_with('@') && value.len() > 2 {
        Some(value.trim_matches('@').to_string())
    } else {
        None
    }
}

fn apply_header(project: &mut Project, arena: &[Raw], node: usize) {
    if let Some(title) = child(arena, node, "_KINORA_TITLE") {
        project.meta.title = text(arena, title);
    } else if let Some(title) = child(arena, node, "TITL") {
        project.meta.title = text(arena, title);
    }
    if let Some(value) = child(arena, node, "_KINORA_SUBTITLE") {
        project.meta.subtitle = text(arena, value);
    }
    if let Some(value) = child(arena, node, "_KINORA_AUTHOR") {
        project.meta.author = text(arena, value);
    }
    if let Some(value) = child(arena, node, "_KINORA_DESCRIPTION") {
        project.meta.description = text(arena, value);
    }
    if project.meta.title.trim().is_empty() {
        project.meta.title = "Imported tree".to_string();
    }
}

fn seed_places(project: &mut Project, map: &mut HashMap<String, PlaceId>) {
    for place in project.places.values() {
        map.insert(place.display().to_lowercase(), place.id.clone());
    }
}

fn place_id(
    project: &mut Project,
    map: &mut HashMap<String, PlaceId>,
    text: &str,
) -> Option<PlaceId> {
    let text = text.trim();
    if text.is_empty() {
        return None;
    }
    let key = text.to_lowercase();
    if let Some(id) = map.get(&key) {
        return Some(id.clone());
    }
    let id = project.next_place_id();
    project
        .places
        .insert(id.clone(), Place::parse(id.clone(), text));
    map.insert(key, id.clone());
    Some(id)
}

#[allow(clippy::too_many_arguments)]
fn read_person(
    project: &mut Project,
    arena: &[Raw],
    node: usize,
    pid: PersonId,
    family_map: &HashMap<String, FamilyId>,
    source_map: &HashMap<String, SourceId>,
    media_map: &HashMap<String, MediaId>,
    places: &mut HashMap<String, PlaceId>,
    notes: &HashMap<String, String>,
) -> Person {
    let mut person = Person {
        id: pid.clone(),
        ..Person::default()
    };
    person.names.clear();

    for name_node in children(arena, node, "NAME") {
        let mut name = Name::parse(&arena[name_node].value);
        if let Some(v) = child(arena, name_node, "GIVN") {
            name.given = text(arena, v);
        }
        if let Some(v) = child(arena, name_node, "SURN") {
            name.surname = text(arena, v);
        }
        if let Some(v) = child(arena, name_node, "_MIDN") {
            name.middle = text(arena, v);
        }
        if let Some(v) = child(arena, name_node, "NPFX") {
            name.prefix = text(arena, v);
        }
        if let Some(v) = child(arena, name_node, "NSFX") {
            name.suffix = text(arena, v);
        }
        if let Some(v) = child(arena, name_node, "SPFX") {
            name.prefix = text(arena, v);
        }
        if let Some(v) = child(arena, name_node, "NICK") {
            name.nickname = text(arena, v);
        }
        if let Some(v) = child(arena, name_node, "NOTE") {
            name.note = note_text(arena, v, notes);
        }
        person.names.push(name);
    }
    // A married name is kept as an alternate name when present.
    for name_node in children(arena, node, "NAME") {
        for married in children(arena, name_node, "_MARNM") {
            let mut name = person.names.first().cloned().unwrap_or_default();
            name.surname = text(arena, married);
            person.names.push(name);
        }
    }

    if let Some(sex) = child(arena, node, "SEX") {
        person.sex = match text(arena, sex).trim().to_ascii_uppercase().as_str() {
            "M" => Sex::Male,
            "F" => Sex::Female,
            "O" | "X" => Sex::Other,
            _ => Sex::Unknown,
        };
    }

    for &event_node in &arena[node].children {
        if let Some(kind) = event_kind(&arena[event_node].tag) {
            if let Some(event) = read_event(
                project, arena, event_node, kind, source_map, media_map, places, notes,
            ) {
                person.events.push(event);
            }
        }
    }

    for fam in children(arena, node, "FAMC") {
        if let Some(id) = reference(&text(arena, fam)).and_then(|r| family_map.get(&r)) {
            if !person.famc.contains(id) {
                person.famc.push(id.clone());
            }
        }
    }
    for fam in children(arena, node, "FAMS") {
        if let Some(id) = reference(&text(arena, fam)).and_then(|r| family_map.get(&r)) {
            if !person.fams.contains(id) {
                person.fams.push(id.clone());
            }
        }
    }

    for tag in children(arena, node, "_KINORA_TAG") {
        person.tags.push(text(arena, tag));
    }
    if let Some(v) = child(arena, node, "_KINORA_PRIVATE") {
        person.private = is_yes(&text(arena, v));
    }
    if let Some(v) = child(arena, node, "_KINORA_LIVING") {
        let value = text(arena, v);
        if !value.trim().is_empty() {
            person.living = Some(is_yes(&value));
        }
    }

    for &citation_node in &children(arena, node, "SOUR") {
        if let Some(citation) = read_citation(arena, citation_node, source_map, notes) {
            person.citations.push(citation);
        }
    }

    for note in children(arena, node, "NOTE")
        .into_iter()
        .chain(children(arena, node, "SNOTE"))
    {
        let value = note_text(arena, note, notes);
        if !value.trim().is_empty() {
            if !person.notes.trim().is_empty() {
                person.notes.push_str("\n\n");
            }
            person.notes.push_str(value.trim());
        }
    }

    for &obj in &children(arena, node, "OBJE") {
        attach_media(project, arena, obj, media_map, &mut person.media);
    }

    if person.names.is_empty() {
        person.names.push(Name::default());
    }
    person
}

#[allow(clippy::too_many_arguments)]
fn read_family(
    project: &mut Project,
    arena: &[Raw],
    node: usize,
    fid: FamilyId,
    person_map: &HashMap<String, PersonId>,
    source_map: &HashMap<String, SourceId>,
    media_map: &HashMap<String, MediaId>,
    places: &mut HashMap<String, PlaceId>,
    notes: &HashMap<String, String>,
) -> Family {
    let mut family = Family::new(fid.clone());
    for tag in ["HUSB", "WIFE"] {
        for partner in children(arena, node, tag) {
            if let Some(reference) = reference(&text(arena, partner)) {
                if let Some(pid) = person_map.get(&reference) {
                    if !family.partners.contains(pid) {
                        family.partners.push(pid.clone());
                    }
                }
            }
        }
    }
    for child_node in children(arena, node, "CHIL") {
        if let Some(reference) = reference(&text(arena, child_node)) {
            if let Some(pid) = person_map.get(&reference) {
                if !family.children.contains(pid) {
                    family.children.push(pid.clone());
                }
            }
        }
    }
    for &event_node in &arena[node].children {
        if let Some(kind) = event_kind(&arena[event_node].tag) {
            if let Some(event) = read_event(
                project, arena, event_node, kind, source_map, media_map, places, notes,
            ) {
                family.events.push(event);
            }
        }
    }
    for note in children(arena, node, "NOTE")
        .into_iter()
        .chain(children(arena, node, "SNOTE"))
    {
        let value = note_text(arena, note, notes);
        if !value.trim().is_empty() {
            if !family.notes.trim().is_empty() {
                family.notes.push_str("\n\n");
            }
            family.notes.push_str(value.trim());
        }
    }
    for &citation_node in &children(arena, node, "SOUR") {
        if let Some(citation) = read_citation(arena, citation_node, source_map, notes) {
            family.citations.push(citation);
        }
    }
    if let Some(v) = child(arena, node, "_KINORA_PRIVATE") {
        family.private = is_yes(&text(arena, v));
    }
    family
}

#[allow(clippy::too_many_arguments)]
fn read_event(
    project: &mut Project,
    arena: &[Raw],
    node: usize,
    mut kind: EventKind,
    source_map: &HashMap<String, SourceId>,
    media_map: &HashMap<String, MediaId>,
    places: &mut HashMap<String, PlaceId>,
    notes: &HashMap<String, String>,
) -> Option<Event> {
    let mut event = Event {
        id: String::new(),
        kind,
        ..Event::default()
    };
    let tag = arena[node].tag.as_str();

    if let Some(type_node) = child(arena, node, "TYPE") {
        let type_label = text(arena, type_node);
        if matches!(kind, EventKind::Other) {
            if let Some(mapped) = event_kind_from_label(&type_label) {
                kind = mapped;
                event.kind = mapped;
            } else {
                event.other_label = type_label;
            }
        }
    }

    if matches!(
        kind,
        EventKind::Occupation | EventKind::Education | EventKind::Religion | EventKind::Nationality
    ) && !arena[node].value.trim().is_empty()
    {
        event.description = arena[node].value.trim().to_string();
    }

    if let Some(date) = child(arena, node, "DATE") {
        let mut parsed = KinDate::parse(&text(arena, date));
        if let Some(phrase) = child(arena, date, "PHRASE") {
            let phrase = text(arena, phrase);
            if parsed.year.is_none() {
                parsed = KinDate::parse(&phrase);
            }
            if parsed.text.trim().is_empty() {
                parsed.text = phrase;
            }
        }
        event.date = parsed;
    }
    if let Some(place) = child(arena, node, "PLAC") {
        let value = text(arena, place);
        event.place = place_id(project, places, &value);
    }
    if let Some(place) = child(arena, node, "_KINORA_PLAC") {
        let value = text(arena, place);
        if event.place.is_none() {
            event.place = place_id(project, places, &value);
        }
    }
    for note in children(arena, node, "NOTE")
        .into_iter()
        .chain(children(arena, node, "SNOTE"))
    {
        let value = note_text(arena, note, notes);
        if !value.trim().is_empty() {
            if !event.description.trim().is_empty() {
                event.description.push('\n');
            }
            event.description.push_str(value.trim());
        }
    }
    for &citation_node in &children(arena, node, "SOUR") {
        if let Some(citation) = read_citation(arena, citation_node, source_map, notes) {
            event.citations.push(citation);
        }
    }
    for &obj in &children(arena, node, "OBJE") {
        attach_media(project, arena, obj, media_map, &mut event.media);
    }
    if let Some(v) = child(arena, node, "_KINORA_PRIVATE") {
        event.private = is_yes(&text(arena, v));
    }

    // Skip completely empty unknown events created by stray tags.
    if event.date.is_empty()
        && event.place.is_none()
        && event.description.trim().is_empty()
        && event.citations.is_empty()
        && event.media.is_empty()
        && tag == "EVEN"
        && event.other_label.trim().is_empty()
    {
        return None;
    }
    Some(event)
}

fn read_citation(
    arena: &[Raw],
    node: usize,
    source_map: &HashMap<String, SourceId>,
    notes: &HashMap<String, String>,
) -> Option<Citation> {
    let value = text(arena, node);
    let source_ref = reference(&value)?;
    let source = source_map.get(&source_ref)?.clone();
    let mut citation = Citation {
        source,
        ..Citation::default()
    };
    if let Some(page) = child(arena, node, "PAGE") {
        citation.page = text(arena, page);
    }
    if let Some(quality) = child(arena, node, "QUAY") {
        citation.quality = match text(arena, quality).trim() {
            "3" => Confidence::High,
            "2" => Confidence::Normal,
            "1" => Confidence::Low,
            _ => Confidence::Disputed,
        };
    }
    if let Some(note) = child(arena, node, "NOTE") {
        citation.note = note_text(arena, note, notes);
    }
    Some(citation)
}

fn attach_media(
    project: &mut Project,
    arena: &[Raw],
    node: usize,
    media_map: &HashMap<String, MediaId>,
    target: &mut Vec<MediaId>,
) {
    let value = text(arena, node);
    if let Some(reference) = reference(&value) {
        if let Some(id) = media_map.get(&reference) {
            if !target.contains(id) {
                target.push(id.clone());
            }
        }
        return;
    }
    // Inline OBJE with a FILE child.
    let Some(file) = child(arena, node, "FILE") else {
        return;
    };
    let path = text(arena, file);
    if path.trim().is_empty() {
        return;
    }
    let id = project.next_media_id();
    let mut media = Media::new(id.clone(), "", MediaKind::Other);
    media.path = path;
    if let Some(title) = child(arena, node, "TITL") {
        media.title = text(arena, title);
    }
    if let Some(form) = child(arena, node, "FORM") {
        media.mime = text(arena, form);
    }
    if media.title.trim().is_empty() {
        media.title = media.path.clone();
    }
    project.media.insert(id.clone(), media);
    if !target.contains(&id) {
        target.push(id);
    }
}

fn media_kind(label: &str) -> MediaKind {
    match label.trim().to_ascii_lowercase().as_str() {
        "photo" => MediaKind::Photo,
        "document" => MediaKind::Document,
        "audio" => MediaKind::Audio,
        "video" => MediaKind::Video,
        _ => MediaKind::Other,
    }
}

fn is_yes(value: &str) -> bool {
    matches!(
        value.trim().to_ascii_uppercase().as_str(),
        "Y" | "YES" | "TRUE" | "1"
    )
}

fn event_kind_from_label(label: &str) -> Option<EventKind> {
    let label = label.trim().to_ascii_lowercase();
    EventKind::ALL.into_iter().find(|kind| {
        kind.label().to_ascii_lowercase() == label
            || format!("{kind:?}").to_ascii_lowercase() == label
    })
}

/// GEDCOM tag to event kind, for both person and family events.
fn event_kind(tag: &str) -> Option<EventKind> {
    Some(match tag {
        "BIRT" => EventKind::Birth,
        "DEAT" => EventKind::Death,
        "BURI" => EventKind::Burial,
        "CREM" => EventKind::Cremation,
        "BAPM" => EventKind::Baptism,
        "CHR" | "CHRA" => EventKind::Christening,
        "MARR" => EventKind::Marriage,
        "DIV" | "DIVF" => EventKind::Divorce,
        "ENGA" => EventKind::Engagement,
        "RESI" => EventKind::Residence,
        "OCCU" => EventKind::Occupation,
        "EDUC" => EventKind::Education,
        "MILI" => EventKind::Military,
        "IMMI" => EventKind::Immigration,
        "EMIG" => EventKind::Emigration,
        "CENS" => EventKind::Census,
        "CONF" => EventKind::Confirmation,
        "GRAD" => EventKind::Graduation,
        "RETI" => EventKind::Retirement,
        "WILL" => EventKind::Will,
        "PROB" => EventKind::Probate,
        "AWAR" => EventKind::Award,
        "RELI" => EventKind::Religion,
        "NATI" => EventKind::Nationality,
        "EVEN" | "FACT" => EventKind::Other,
        _ => return None,
    })
}
