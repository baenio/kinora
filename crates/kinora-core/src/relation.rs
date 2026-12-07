use std::collections::{HashMap, HashSet};

use crate::person::Sex;
use crate::project::Project;

/// A computed kinship label from one person to another.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Relation {
    pub label: String,
    /// Generations removed from the direct line, when applicable.
    pub common_ancestor: Option<String>,
    pub related: bool,
}

impl Relation {
    pub fn unrelated() -> Self {
        Self {
            label: "not related".to_string(),
            common_ancestor: None,
            related: false,
        }
    }
}

fn gendered(sex: Sex, male: &'static str, female: &'static str, neutral: &'static str) -> String {
    match sex {
        Sex::Male => male.to_string(),
        Sex::Female => female.to_string(),
        _ => neutral.to_string(),
    }
}

fn greats(n: usize) -> String {
    if n == 0 {
        String::new()
    } else if n == 1 {
        "great-".to_string()
    } else {
        format!("{}-great-", n)
    }
}

/// Ancestors reachable from `root` with their generation distance.
pub fn ancestor_depths(project: &Project, root: &str) -> HashMap<String, usize> {
    let mut depths = HashMap::new();
    let mut queue = vec![(root.to_string(), 0usize)];
    while let Some((person, depth)) = queue.pop() {
        for parent in project.parents(&person) {
            let next = depth + 1;
            if depths.get(&parent).map(|d| *d <= next).unwrap_or(false) {
                continue;
            }
            depths.insert(parent.clone(), next);
            if next < 32 {
                queue.push((parent, next));
            }
        }
    }
    depths
}

/// Descendants reachable from `root` with their generation distance.
pub fn descendant_depths(project: &Project, root: &str) -> HashMap<String, usize> {
    let mut depths = HashMap::new();
    let mut queue = vec![(root.to_string(), 0usize)];
    while let Some((person, depth)) = queue.pop() {
        for child in project.children(&person) {
            let next = depth + 1;
            if depths.get(&child).map(|d| *d <= next).unwrap_or(false) {
                continue;
            }
            depths.insert(child.clone(), next);
            if next < 32 {
                queue.push((child, next));
            }
        }
    }
    depths
}

/// Describe how `other` is related to `person`.
pub fn relation(project: &Project, person: &str, other: &str) -> Relation {
    if person == other {
        return Relation {
            label: "self".to_string(),
            common_ancestor: None,
            related: true,
        };
    }
    let Some(a) = project.person(person) else {
        return Relation::unrelated();
    };
    let Some(b) = project.person(other) else {
        return Relation::unrelated();
    };

    let b_sex = b.sex;

    // Direct ancestors and descendants.
    let a_ancestors = ancestor_depths(project, person);
    if let Some(depth) = a_ancestors.get(other) {
        let label = match *depth {
            1 => gendered(b_sex, "father", "mother", "parent"),
            2 => gendered(b_sex, "grandfather", "grandmother", "grandparent"),
            d => format!(
                "{}grand{}",
                greats(d - 2),
                match b_sex {
                    Sex::Male => "father",
                    Sex::Female => "mother",
                    _ => "parent",
                }
            ),
        };
        return Relation {
            label,
            common_ancestor: Some(other.to_string()),
            related: true,
        };
    }

    let a_descendants = descendant_depths(project, person);
    if let Some(depth) = a_descendants.get(other) {
        let label = match *depth {
            1 => gendered(b_sex, "son", "daughter", "child"),
            2 => gendered(b_sex, "grandson", "granddaughter", "grandchild"),
            d => format!(
                "{}grand{}",
                greats(d - 2),
                match b_sex {
                    Sex::Male => "son",
                    Sex::Female => "daughter",
                    _ => "child",
                }
            ),
        };
        return Relation {
            label,
            common_ancestor: Some(other.to_string()),
            related: true,
        };
    }

    // Siblings (full or half).
    let shared_parents: Vec<String> = project
        .parents(person)
        .into_iter()
        .filter(|p| project.parents(other).contains(p))
        .collect();
    if !shared_parents.is_empty() {
        let own_parents = project.parents(person).len().max(1);
        let half = shared_parents.len() < own_parents || shared_parents.len() == 1;
        let base = gendered(b_sex, "brother", "sister", "sibling");
        let label = if half && own_parents > 1 {
            format!("half-{base}")
        } else {
            base
        };
        return Relation {
            label,
            common_ancestor: shared_parents.first().cloned(),
            related: true,
        };
    }

    // Aunts/uncles and nieces/nephews.
    let b_ancestors = ancestor_depths(project, other);
    for (ancestor, depth) in &a_ancestors {
        if depth == &1 {
            continue;
        }
        if b_ancestors.get(ancestor) == Some(&1) {
            // `other` is a sibling of an ancestor of `person`.
            let level = depth - 2;
            let label = if level == 0 {
                gendered(b_sex, "uncle", "aunt", "aunt or uncle")
            } else {
                format!(
                    "{}great-{}",
                    if level == 1 {
                        "great-".to_string()
                    } else {
                        format!("{level}×great-")
                    },
                    gendered(b_sex, "uncle", "aunt", "aunt or uncle")
                )
            };
            return Relation {
                label,
                common_ancestor: Some(ancestor.clone()),
                related: true,
            };
        }
    }
    for (ancestor, depth) in &b_ancestors {
        if depth == &1 {
            continue;
        }
        if a_ancestors.get(ancestor) == Some(&1) {
            let level = depth - 2;
            let label = if level == 0 {
                gendered(b_sex, "nephew", "niece", "niece or nephew")
            } else {
                format!(
                    "{}great-{}",
                    if level == 1 {
                        "great-".to_string()
                    } else {
                        format!("{level}×great-")
                    },
                    gendered(b_sex, "nephew", "niece", "niece or nephew")
                )
            };
            return Relation {
                label,
                common_ancestor: Some(ancestor.clone()),
                related: true,
            };
        }
    }

    // Cousins: closest common ancestor.
    let mut common: Option<(String, usize, usize, usize)> = None;
    for (ancestor, da) in &a_ancestors {
        if let Some(db) = b_ancestors.get(ancestor) {
            let total = da + db;
            if common
                .as_ref()
                .map(|(_, best, _, _)| total < *best)
                .unwrap_or(true)
            {
                common = Some((ancestor.clone(), total, *da, *db));
            }
        }
    }
    if let Some((ancestor, _, da, db)) = common {
        let degree = da.min(db).saturating_sub(1);
        let removal = da.abs_diff(db);
        if degree == 0 {
            return Relation {
                label: "partner of a cousin".to_string(),
                common_ancestor: Some(ancestor),
                related: true,
            };
        }
        let ordinal = ordinal(degree);
        let label = if removal == 0 {
            format!("{ordinal} cousin")
        } else {
            format!("{ordinal} cousin {} removed", once_twice(removal))
        };
        return Relation {
            label,
            common_ancestor: Some(ancestor),
            related: true,
        };
    }

    // In-law relationships through partners.
    for partner in project.partners(person) {
        if partner == other {
            return Relation {
                label: gendered(b_sex, "husband", "wife", "partner").to_string(),
                common_ancestor: None,
                related: true,
            };
        }
        if project.parents(&partner).contains(&other.to_string()) {
            return Relation {
                label: gendered(b_sex, "father-in-law", "mother-in-law", "parent-in-law"),
                common_ancestor: None,
                related: true,
            };
        }
        if project.siblings(&partner).contains(&other.to_string()) {
            return Relation {
                label: gendered(b_sex, "brother-in-law", "sister-in-law", "sibling-in-law"),
                common_ancestor: None,
                related: true,
            };
        }
    }
    for child in project.children(person) {
        if project.partners(&child).contains(&other.to_string()) {
            return Relation {
                label: gendered(b_sex, "son-in-law", "daughter-in-law", "child-in-law"),
                common_ancestor: None,
                related: true,
            };
        }
        if project.parents(other).contains(&person.to_string()) {
            return Relation {
                label: gendered(b_sex, "step-son", "step-daughter", "step-child").to_string(),
                common_ancestor: None,
                related: true,
            };
        }
    }
    for partner in project.partners(person) {
        if project.children(&partner).contains(&other.to_string())
            && !project.children(person).contains(&other.to_string())
        {
            return Relation {
                label: gendered(b_sex, "step-son", "step-daughter", "step-child"),
                common_ancestor: None,
                related: true,
            };
        }
    }
    for parent in project.parents(person) {
        if project.partners(&parent).contains(&other.to_string()) {
            return Relation {
                label: gendered(b_sex, "step-father", "step-mother", "step-parent"),
                common_ancestor: None,
                related: true,
            };
        }
    }
    if let Some(partner) = project.partners(other).into_iter().next() {
        if project.siblings(person).contains(&partner) {
            return Relation {
                label: gendered(b_sex, "brother-in-law", "sister-in-law", "sibling-in-law")
                    .to_string(),
                common_ancestor: None,
                related: true,
            };
        }
    }

    let _ = a;
    Relation::unrelated()
}

fn ordinal(n: usize) -> String {
    match n {
        1 => "first".to_string(),
        2 => "second".to_string(),
        3 => "third".to_string(),
        4 => "fourth".to_string(),
        5 => "fifth".to_string(),
        _ => format!("{n}th"),
    }
}

fn once_twice(n: usize) -> String {
    match n {
        1 => "once".to_string(),
        2 => "twice".to_string(),
        _ => format!("{n}×"),
    }
}

/// All shared ancestors between two people, closest first.
pub fn common_ancestors(project: &Project, a: &str, b: &str) -> Vec<(String, usize, usize)> {
    let a_anc = ancestor_depths(project, a);
    let b_anc = ancestor_depths(project, b);
    let mut result: Vec<(String, usize, usize)> = Vec::new();
    for (id, da) in &a_anc {
        if let Some(db) = b_anc.get(id) {
            result.push((id.clone(), *da, *db));
        }
    }
    result.sort_by_key(|(_, da, db)| da + db);
    result
}

/// Detect a cycle in the parent graph starting from `root`.
pub fn has_cycle(project: &Project, root: &str) -> bool {
    fn walk(
        project: &Project,
        current: &str,
        root: &str,
        seen: &mut HashSet<String>,
        stack: &mut HashSet<String>,
    ) -> bool {
        if !stack.insert(current.to_string()) {
            return true;
        }
        if seen.contains(current) {
            stack.remove(current);
            return false;
        }
        seen.insert(current.to_string());
        for parent in project.parents(current) {
            if parent == root || walk(project, &parent, root, seen, stack) {
                stack.remove(current);
                return true;
            }
        }
        stack.remove(current);
        false
    }
    walk(
        project,
        root,
        root,
        &mut HashSet::new(),
        &mut HashSet::new(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::person::{Name, Sex};

    fn sample() -> (Project, Vec<String>) {
        let mut p = Project::new("Test");
        let grandpa = p.create_person(Name::new("Arthur", "Stone"), Sex::Male);
        let grandma = p.create_person(Name::new("Mabel", "Stone"), Sex::Female);
        let father = p.create_person(Name::new("Henry", "Stone"), Sex::Male);
        let mother = p.create_person(Name::new("Iris", "Stone"), Sex::Female);
        let child = p.create_person(Name::new("June", "Stone"), Sex::Female);
        let aunt = p.create_person(Name::new("Vera", "Stone"), Sex::Female);
        p.ensure_union(&grandpa, &grandma);
        p.add_child(&grandpa, &father);
        p.add_child(&grandpa, &aunt);
        p.ensure_union(&father, &mother);
        p.add_child(&father, &child);
        (p, vec![grandpa, grandma, father, mother, child, aunt])
    }

    #[test]
    fn direct_and_cousin_labels() {
        let (p, ids) = sample();
        assert_eq!(relation(&p, &ids[4], &ids[2]).label, "father");
        assert_eq!(relation(&p, &ids[2], &ids[4]).label, "daughter");
        assert_eq!(relation(&p, &ids[4], &ids[5]).label, "aunt");
        assert_eq!(relation(&p, &ids[5], &ids[4]).label, "niece");
        assert!(relation(&p, &ids[4], &ids[0]).related);
    }

    #[test]
    fn unrelated_people_are_reported() {
        let (mut p, _) = sample();
        let stranger = p.create_person(Name::new("Zoe", "Vale"), Sex::Female);
        assert!(!relation(&p, "P1", &stranger).related);
    }
}
