use kinora_core::demo::demo_project;
use kinora_core::relation::relation;
use kinora_gedcom::{detect_version, from_gedcom, to_gedcom, GedcomVersion};

#[test]
fn parses_a_small_family() {
    let gedcom = r#"0 HEAD
1 SOUR TEST
1 GEDC
2 VERS 5.5.1
2 FORM LINEAGE-LINKED
1 CHAR UTF-8
0 @P1@ INDI
1 NAME John /Smith/
1 SEX M
1 BIRT
2 DATE 1 JAN 1900
2 PLAC Chicago, Illinois, USA
1 FAMS @F1@
0 @P2@ INDI
1 NAME Jane /Doe/
1 SEX F
1 FAMS @F1@
0 @P3@ INDI
1 NAME Sam /Smith/
1 SEX M
1 FAMC @F1@
0 @F1@ FAM
1 HUSB @P1@
1 WIFE @P2@
1 CHIL @P3@
1 MARR
2 DATE 12 JUN 1920
0 @S1@ SOUR
1 TITL 1920 census
0 TRLR
"#;
    let project = from_gedcom(gedcom).unwrap();
    assert_eq!(project.people.len(), 3);
    assert_eq!(project.families.len(), 1);
    let john = project
        .people
        .values()
        .find(|p| p.display_name() == "John Smith")
        .unwrap();
    assert_eq!(john.birth_year(), Some(1900));
    let sam = project
        .people
        .values()
        .find(|p| p.display_name() == "Sam Smith")
        .unwrap();
    let parents = project.parents(&sam.id);
    assert_eq!(parents.len(), 2);
    assert_eq!(relation(&project, &sam.id, &john.id).label, "father");
    assert_eq!(project.families.values().next().unwrap().events.len(), 1);
}

#[test]
fn demo_round_trips_through_gedcom() {
    let project = demo_project();
    let gedcom = to_gedcom(&project, GedcomVersion::V7018);
    assert!(gedcom.starts_with("0 HEAD"));
    assert!(gedcom.contains("0 TRLR"));
    let imported = from_gedcom(&gedcom).unwrap();
    assert_eq!(imported.people.len(), project.people.len());
    assert_eq!(imported.families.len(), project.families.len());
    assert_eq!(imported.sources.len(), project.sources.len());
    assert!(imported.events_count() >= project.people.len());

    let home_name = project.home_person().unwrap().display_name();
    let imported_home = imported.home_person().unwrap().display_name();
    assert_eq!(home_name, imported_home);

    let erik = imported
        .people
        .values()
        .find(|p| p.display_name() == "Erik Lindqvist")
        .unwrap();
    let children = imported.children(&erik.id);
    assert_eq!(children.len(), 3);
    let relation = relation(&imported, &children[0], &erik.id);
    assert_eq!(relation.label, "father");

    let second = to_gedcom(&imported, GedcomVersion::V7018);
    assert!(second.contains("Erik /Lindqvist/"));
    assert!(second.contains("Gothenburg"));
}

trait EventCount {
    fn events_count(&self) -> usize;
}

impl EventCount for kinora_core::Project {
    fn events_count(&self) -> usize {
        self.people.values().map(|p| p.events.len()).sum()
    }
}

#[test]
fn writes_both_gedcom_generations() {
    let project = demo_project();
    let seven = to_gedcom(&project, GedcomVersion::V7018);
    assert!(seven.contains("2 VERS 7.0.18"));
    assert!(!seven.contains("FORM LINEAGE-LINKED"));
    assert!(seven.contains("@N1@ SNOTE"));
    assert_eq!(detect_version(&seven), GedcomVersion::V7018);
    assert_eq!(
        from_gedcom(&seven).unwrap().people.len(),
        project.people.len()
    );

    let five = to_gedcom(&project, GedcomVersion::V551);
    assert!(five.contains("2 VERS 5.5.1"));
    assert!(five.contains("FORM LINEAGE-LINKED"));
    assert_eq!(detect_version(&five), GedcomVersion::V551);
    let imported = from_gedcom(&five).unwrap();
    assert_eq!(imported.people.len(), project.people.len());
    assert!(imported
        .people
        .values()
        .any(|p| p.notes.contains("Armour Institute")));
}

#[test]
fn imports_gedcom_7_shared_notes_and_nested_media_form() {
    let gedcom = r#"0 HEAD
1 GEDC
2 VERS 7.0.18
1 CHAR UTF-8
1 LANG en
1 SUBM @U1@
0 @U1@ SUBM
1 NAME Tester
0 @N1@ SNOTE A shared note
1 CONT with two lines.
0 @P1@ INDI
1 NAME Ada /Lovelace/
1 SEX F
1 BIRT
2 DATE 10 DEC 1815
2 PLAC London, England
3 FORM London
1 SNOTE @N1@
1 OBJE @M1@
0 @M1@ OBJE
1 FILE photos/ada.png
2 FORM image/png
1 TITL Ada
0 TRLR
"#;
    assert_eq!(detect_version(gedcom), GedcomVersion::V7018);
    let project = from_gedcom(gedcom).unwrap();
    let person = project.people.values().next().unwrap();
    assert_eq!(person.birth_year(), Some(1815));
    assert!(person.notes.contains("A shared note"));
    assert!(person.notes.contains("with two lines."));
    assert_eq!(project.media.values().next().unwrap().mime, "image/png");
}
