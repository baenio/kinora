use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::event::EventKind;
use crate::project::Project;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Count {
    pub key: String,
    pub count: usize,
}

impl Count {
    pub fn new(key: impl Into<String>, count: usize) -> Self {
        Self {
            key: key.into(),
            count,
        }
    }
}

/// Everything the statistics view and the CLI `stats` command report.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ProjectStats {
    pub people: usize,
    pub families: usize,
    pub places: usize,
    pub sources: usize,
    pub media: usize,
    pub tasks: usize,
    pub open_tasks: usize,
    pub males: usize,
    pub females: usize,
    pub unknown_sex: usize,
    pub living: usize,
    pub deceased: usize,
    pub private: usize,
    pub earliest_birth: Option<i32>,
    pub latest_birth: Option<i32>,
    pub average_lifespan: Option<f64>,
    pub oldest_age: Option<(String, i32)>,
    pub birth_records: usize,
    pub death_records: usize,
    pub place_records: usize,
    pub sourced_people: usize,
    pub completeness: u8,
    pub surnames: Vec<Count>,
    pub countries: Vec<Count>,
    pub decades: Vec<Count>,
    pub event_kinds: Vec<Count>,
    pub generations: usize,
}

pub fn compute_stats(project: &Project) -> ProjectStats {
    let mut stats = ProjectStats {
        people: project.people.len(),
        families: project.families.len(),
        places: project.places.len(),
        sources: project.sources.len(),
        media: project.media.len(),
        tasks: project.research.len(),
        open_tasks: project.open_tasks(),
        ..ProjectStats::default()
    };

    let mut surnames: BTreeMap<String, usize> = BTreeMap::new();
    let mut countries: BTreeMap<String, usize> = BTreeMap::new();
    let mut decades: BTreeMap<String, usize> = BTreeMap::new();
    let mut events: BTreeMap<String, usize> = BTreeMap::new();
    let mut lifespan_sum = 0i64;
    let mut lifespan_count = 0i64;
    let mut oldest: Option<(String, i32)> = None;

    for person in project.people.values() {
        match person.sex {
            crate::person::Sex::Male => stats.males += 1,
            crate::person::Sex::Female => stats.females += 1,
            _ => stats.unknown_sex += 1,
        }
        if person.is_living() {
            stats.living += 1;
        } else {
            stats.deceased += 1;
        }
        if person.private {
            stats.private += 1;
        }
        if person.birth().is_some() {
            stats.birth_records += 1;
        }
        if person.death().is_some() {
            stats.death_records += 1;
        }
        if person.events.iter().any(|e| e.place.is_some()) {
            stats.place_records += 1;
        }
        if !person.citations.is_empty() || person.events.iter().any(|e| !e.citations.is_empty()) {
            stats.sourced_people += 1;
        }

        if let Some(name) = person.name() {
            let surname = name.surname.trim();
            if !surname.is_empty() {
                *surnames.entry(surname.to_string()).or_insert(0) += 1;
            }
        }

        if let Some(birth) = person.birth() {
            if let Some(year) = birth.date.year {
                stats.earliest_birth = Some(stats.earliest_birth.map_or(year, |y| y.min(year)));
                stats.latest_birth = Some(stats.latest_birth.map_or(year, |y| y.max(year)));
                let decade = year.div_euclid(10) * 10;
                *decades.entry(decade.to_string()).or_insert(0) += 1;
            }
            if let Some(place_id) = &birth.place {
                if let Some(place) = project.places.get(place_id) {
                    let key = if place.country.trim().is_empty() {
                        "Unknown".to_string()
                    } else {
                        place.country.clone()
                    };
                    *countries.entry(key).or_insert(0) += 1;
                }
            }
        }

        if let (Some(birth), Some(death)) = (person.birth_year(), person.death_year()) {
            if death >= birth {
                lifespan_sum += (death - birth) as i64;
                lifespan_count += 1;
            }
        }
        if let Some(age) = person.age() {
            if oldest.as_ref().map(|(_, a)| age > *a).unwrap_or(true) {
                oldest = Some((person.display_name(), age));
            }
        }

        for event in &person.events {
            *events.entry(event.kind.label().to_string()).or_insert(0) += 1;
        }
        for event in person.events.iter().filter(|e| e.kind == EventKind::Birth) {
            let _ = event;
        }
    }

    for family in project.families.values() {
        for event in &family.events {
            *events.entry(event.kind.label().to_string()).or_insert(0) += 1;
        }
    }

    if lifespan_count > 0 {
        stats.average_lifespan = Some(lifespan_sum as f64 / lifespan_count as f64);
    }
    stats.oldest_age = oldest;

    stats.surnames = sorted_counts(surnames, 40);
    stats.countries = sorted_counts(countries, 20);
    stats.decades = decades
        .into_iter()
        .map(|(key, count)| Count::new(key, count))
        .collect();
    stats.event_kinds = sorted_counts(events, 40);

    let checks = [
        stats.birth_records,
        stats.death_records,
        stats.place_records,
        stats.sourced_people,
    ];
    let possible = stats.people.max(1) * checks.len();
    stats.completeness = ((checks.iter().sum::<usize>() as f32 / possible as f32) * 100.0)
        .round()
        .min(100.0) as u8;

    stats.generations = max_generations(project);
    stats
}

fn sorted_counts(map: BTreeMap<String, usize>, limit: usize) -> Vec<Count> {
    let mut values: Vec<Count> = map
        .into_iter()
        .map(|(key, count)| Count::new(key, count))
        .collect();
    values.sort_by(|a, b| b.count.cmp(&a.count).then_with(|| a.key.cmp(&b.key)));
    values.truncate(limit);
    values
}

/// Longest recorded parent chain, used for the generation badge.
pub fn max_generations(project: &Project) -> usize {
    let mut best = 0;
    for id in project.people.keys() {
        let mut depth = 0;
        let mut stack: Vec<(String, usize)> = vec![(id.clone(), 0)];
        let mut seen = std::collections::HashSet::new();
        while let Some((person, d)) = stack.pop() {
            if !seen.insert(person.clone()) {
                continue;
            }
            depth = depth.max(d);
            if d > 200 {
                break;
            }
            for parent in project.parents(&person) {
                stack.push((parent, d + 1));
            }
        }
        best = best.max(depth);
    }
    best + 1
}

/// A human-friendly list of the most common surnames.
pub fn top_surnames(stats: &ProjectStats, limit: usize) -> Vec<Count> {
    stats.surnames.iter().take(limit).cloned().collect()
}

/// Given a person, estimate their generation within the project.
pub fn generation_of(project: &Project, id: &str) -> usize {
    let mut generation = 1;
    let mut current = id.to_string();
    let mut guard = 0;
    while let Some(parent) = project.parents(&current).into_iter().next() {
        generation += 1;
        current = parent;
        guard += 1;
        if guard > 100 {
            break;
        }
    }
    generation
}
