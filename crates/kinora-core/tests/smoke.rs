use kinora_core::charts::{ChartLayout, ChartOptions};
use kinora_core::demo::demo_project;
use kinora_core::{ChartKind, Project};

#[test]
fn demo_project_is_consistent() {
    let project = demo_project();
    assert!(project.people.len() >= 25);
    assert!(project.families.len() >= 10);
    assert!(project.places.len() >= 5);
    assert!(project.sources.len() >= 4);
    assert!(project.home_person().is_some());
    let issues = project.validate();
    let errors: Vec<_> = issues
        .iter()
        .filter(|i| i.severity == kinora_core::Severity::Error)
        .collect();
    assert!(errors.is_empty(), "demo has errors: {errors:?}");
}

#[test]
fn json_round_trip_preserves_everything() {
    let project = demo_project();
    let json = project.to_json().unwrap();
    let restored = Project::from_json(&json).unwrap();
    assert_eq!(project, restored);
}

#[test]
fn relationship_to_home_works() {
    let project = demo_project();
    let home = project.home_person().unwrap();
    let child = project.children(&home.id);
    assert!(!child.is_empty());
    let rel = kinora_core::relation::relation(&project, &child[0], &home.id);
    assert_eq!(rel.label, "father");
}

#[test]
fn every_chart_builds() {
    let project = demo_project();
    for kind in ChartKind::ALL {
        let layout = ChartLayout::build(&project, kind, &ChartOptions::default());
        assert!(layout.width > 0.0, "{kind:?}");
        assert!(layout.height > 0.0, "{kind:?}");
        assert!(layout.nodes.iter().any(|n| n.is_root), "{kind:?}");
    }
}

#[test]
fn merge_repairs_families() {
    let mut project = Project::new("Merge");
    let a = project.create_person(
        kinora_core::Name::new("Ann", "Lee"),
        kinora_core::Sex::Female,
    );
    let b = project.create_person(
        kinora_core::Name::new("Ann", "Lee"),
        kinora_core::Sex::Female,
    );
    let c = project.create_person(kinora_core::Name::new("Cal", "Lee"), kinora_core::Sex::Male);
    project.ensure_union(&a, &c);
    project.ensure_union(&b, &c);
    assert!(project.merge_people(&a, &b));
    assert_eq!(project.people.len(), 2);
    assert_eq!(project.families.len(), 1);
    assert_eq!(project.families.values().next().unwrap().partners.len(), 2);
}

#[test]
fn search_finds_people_and_places() {
    let project = demo_project();
    let hits = project.search("Chicago", 20);
    assert!(hits
        .iter()
        .any(|h| h.kind == kinora_core::SearchKind::Person));
    assert!(hits
        .iter()
        .any(|h| h.kind == kinora_core::SearchKind::Place));
}
