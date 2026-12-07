//! A complete, fictional demo project so every view has something real to show.
//!
//! The Lindqvist family: four generations from Gothenburg to Chicago, with
//! sources, places, media, research notes and enough gaps to look like actual
//! genealogy.

use crate::date::KinDate;
use crate::event::{Confidence, Event, EventKind};
use crate::media::{Media, MediaKind};
use crate::person::{Name, Person, Sex};
use crate::project::Project;
use crate::research::ResearchTask;
use crate::source::{Citation, Source};

pub fn demo_project() -> Project {
    let mut p = Project::new("The Lindqvist Family");
    p.meta.subtitle = "Gothenburg → Chicago, 1851–present".to_string();
    p.meta.description =
        "A sample tree shipped with Kinora. Replace it with your own at any time.".to_string();
    p.meta.author = "Kinora".to_string();

    let gothenburg = p.ensure_place("Gothenburg, Västra Götaland, Sweden");
    let stockholm = p.ensure_place("Stockholm, Sweden");
    let chicago = p.ensure_place("Chicago, Cook County, Illinois, USA");
    let new_york = p.ensure_place("New York, New York, USA");
    let rockford = p.ensure_place("Rockford, Winnebago County, Illinois, USA");
    let minneapolis = p.ensure_place("Minneapolis, Hennepin County, Minnesota, USA");
    let lindsborg = p.ensure_place("Lindsborg, McPherson County, Kansas, USA");

    // Places with coordinates make the geography view useful immediately.
    if let Some(id) = &gothenburg {
        if let Some(place) = p.places.get_mut(id) {
            place.latitude = Some(57.7089);
            place.longitude = Some(11.9746);
        }
    }
    if let Some(id) = &chicago {
        if let Some(place) = p.places.get_mut(id) {
            place.latitude = Some(41.8781);
            place.longitude = Some(-87.6298);
        }
    }
    if let Some(id) = &new_york {
        if let Some(place) = p.places.get_mut(id) {
            place.latitude = Some(40.7128);
            place.longitude = Some(-74.0060);
        }
    }
    if let Some(id) = &stockholm {
        if let Some(place) = p.places.get_mut(id) {
            place.latitude = Some(59.3293);
            place.longitude = Some(18.0686);
        }
    }
    if let Some(id) = &rockford {
        if let Some(place) = p.places.get_mut(id) {
            place.latitude = Some(42.2711);
            place.longitude = Some(-89.0940);
        }
    }
    if let Some(id) = &minneapolis {
        if let Some(place) = p.places.get_mut(id) {
            place.latitude = Some(44.9778);
            place.longitude = Some(-93.2650);
        }
    }
    if let Some(id) = &lindsborg {
        if let Some(place) = p.places.get_mut(id) {
            place.latitude = Some(38.5733);
            place.longitude = Some(-97.6745);
        }
    }

    // ---- sources ---------------------------------------------------------

    let mut church = Source::new("", "Gothenburg parish registers");
    church.author = "Landsarkivet i Göteborg".into();
    church.repository = "Regional State Archives of Gothenburg".into();
    church.notes = "Household examination rolls and birth books.".into();
    let church = p.add_source(church);

    let mut census = Source::new("", "1910 United States Federal Census");
    census.author = "United States Census Bureau".into();
    census.repository = "National Archives and Records Administration".into();
    census.url = "https://www.archives.gov/research/census".into();
    let census = p.add_source(census);

    let mut ellis = Source::new("", "Ellis Island passenger manifest");
    ellis.repository = "Statue of Liberty–Ellis Island Foundation".into();
    ellis.notes = "Arrival 12 April 1893, New York.".into();
    let ellis = p.add_source(ellis);

    let mut death_index = Source::new("", "Cook County death index, 1916–1950");
    death_index.repository = "Cook County Clerk".into();
    let death_index = p.add_source(death_index);

    let mut letters = Source::new("", "Lindqvist family letters, 1894–1968");
    letters.author = "Lindqvist family".into();
    letters.notes =
        "Letters between Gothenburg and Chicago, transcribed by Margaret Carter.".into();
    let letters = p.add_source(letters);

    // ---- generation 1 ----------------------------------------------------

    let elias = mk(
        &mut p,
        "Elias",
        "Lindqvist",
        Sex::Male,
        1851,
        3,
        14,
        gothenburg.clone(),
        Some(1899),
        chicago.clone(),
    );
    let marta = mk(
        &mut p,
        "Marta",
        "Lindqvist",
        Sex::Female,
        1855,
        7,
        2,
        gothenburg.clone(),
        Some(1931),
        chicago.clone(),
    );
    if let Some(person) = p.person_mut(&marta) {
        person.names.push(Name {
            given: "Marta".into(),
            surname: "Berg".into(),
            ..Name::default()
        });
    }
    if let Some(person) = p.person_mut(&elias) {
        person.tags.push("Immigrant".into());
        person
            .events
            .push(occupation("Carpenter", Some(1878), gothenburg.clone()));
    }
    if let Some(person) = p.person_mut(&marta) {
        person
            .events
            .push(occupation("Seamstress", Some(1880), gothenburg.clone()));
    }

    let family1 = p.ensure_union(&elias, &marta);
    p.add_event(
        &family1,
        marriage(1877, 6, 21, gothenburg.clone(), Some(church.clone())),
    );

    let anders = mk(
        &mut p,
        "Anders",
        "Lindqvist",
        Sex::Male,
        1878,
        9,
        9,
        gothenburg.clone(),
        Some(1951),
        chicago.clone(),
    );
    let karin = mk(
        &mut p,
        "Karin",
        "Ek",
        Sex::Female,
        1881,
        1,
        25,
        gothenburg.clone(),
        Some(1962),
        chicago.clone(),
    );
    let nils = mk(
        &mut p,
        "Nils",
        "Lindqvist",
        Sex::Male,
        1884,
        4,
        3,
        gothenburg.clone(),
        Some(1918),
        chicago.clone(),
    );
    let sofia = mk(
        &mut p,
        "Sofia",
        "Nyberg",
        Sex::Female,
        1888,
        11,
        17,
        gothenburg.clone(),
        Some(1975),
        minneapolis.clone(),
    );
    for child in [&anders, &karin, &nils, &sofia] {
        p.add_child(&elias, child);
    }
    if let Some(person) = p.person_mut(&nils) {
        person.living = Some(false);
        person.tags.push("Died young".into());
        person
            .events
            .push(occupation("Machinist", Some(1917), chicago.clone()));
    }
    if let Some(person) = p.person_mut(&elias) {
        person.events.push(residence(1893, chicago.clone()));
        person.events.push(immigration(1893, new_york.clone()));
    }
    if let Some(person) = p.person_mut(&marta) {
        person.events.push(residence(1893, chicago.clone()));
        person.events.push(immigration(1893, new_york.clone()));
    }
    if let Some(person) = p.person_mut(&anders) {
        person.events.push(residence(1900, chicago.clone()));
        person
            .events
            .push(occupation("Teamster", Some(1900), chicago.clone()));
        person
            .events
            .push(census_event(1910, chicago.clone(), census.clone()));
    }
    if let Some(person) = p.person_mut(&karin) {
        person.tags.push("Chicago".into());
    }

    // ---- generation 2 ----------------------------------------------------

    let elsa = mk(
        &mut p,
        "elsa",
        "Lindqvist",
        Sex::Female,
        1882,
        2,
        11,
        rockford.clone(),
        Some(1964),
        chicago.clone(),
    );
    if let Some(person) = p.person_mut(&elsa) {
        person.names.push(Name {
            given: "elsa".into(),
            surname: "Holm".into(),
            ..Name::default()
        });
    }
    let a_fam = p.ensure_union(&anders, &elsa);
    p.add_event(
        &a_fam,
        marriage(1903, 10, 7, chicago.clone(), Some(letters.clone())),
    );
    let erik = mk(
        &mut p,
        "Erik",
        "Lindqvist",
        Sex::Male,
        1905,
        5,
        30,
        chicago.clone(),
        Some(1990),
        chicago.clone(),
    );
    let ingrid = mk(
        &mut p,
        "Ingrid",
        "Hall",
        Sex::Female,
        1908,
        8,
        12,
        chicago.clone(),
        Some(1979),
        rockford.clone(),
    );
    let signe = mk(
        &mut p,
        "Signe",
        "Lindqvist",
        Sex::Female,
        1912,
        12,
        1,
        chicago.clone(),
        Some(2001),
        chicago.clone(),
    );
    for child in [&erik, &ingrid, &signe] {
        p.add_child(&anders, child);
    }
    if let Some(person) = p.person_mut(&erik) {
        person
            .events
            .push(occupation("Architect", Some(1930), chicago.clone()));
        person
            .events
            .push(census_event(1930, chicago.clone(), census.clone()));
    }
    if let Some(person) = p.person_mut(&signe) {
        person.tags.push("No children".into());
    }

    let johan = mk(
        &mut p,
        "Johan",
        "Ek",
        Sex::Male,
        1876,
        6,
        19,
        stockholm.clone(),
        Some(1949),
        chicago.clone(),
    );
    let k_fam = p.ensure_union(&karin, &johan);
    p.add_event(
        &k_fam,
        marriage(1905, 4, 22, chicago.clone(), Some(church.clone())),
    );
    let lars = mk(
        &mut p,
        "Lars",
        "Ek",
        Sex::Male,
        1907,
        3,
        8,
        chicago.clone(),
        Some(1985),
        minneapolis.clone(),
    );
    let astrid = mk(
        &mut p,
        "Astrid",
        "Reed",
        Sex::Female,
        1911,
        9,
        14,
        chicago.clone(),
        Some(1999),
        minneapolis.clone(),
    );
    for child in [&lars, &astrid] {
        p.add_child(&karin, child);
    }

    let karl = mk(
        &mut p,
        "Karl",
        "Nyberg",
        Sex::Male,
        1886,
        1,
        5,
        lindsborg.clone(),
        Some(1950),
        minneapolis.clone(),
    );
    let s_fam = p.ensure_union(&sofia, &karl);
    p.add_event(&s_fam, marriage(1913, 5, 30, minneapolis.clone(), None));
    let ruth = mk(
        &mut p,
        "Ruth",
        "Nyberg",
        Sex::Female,
        1915,
        6,
        6,
        minneapolis.clone(),
        Some(2004),
        minneapolis.clone(),
    );
    let david = mk(
        &mut p,
        "David",
        "Nyberg",
        Sex::Male,
        1919,
        2,
        18,
        minneapolis.clone(),
        Some(1944),
        chicago.clone(),
    );
    for child in [&ruth, &david] {
        p.add_child(&sofia, child);
    }
    if let Some(person) = p.person_mut(&david) {
        person.tags.push("World War II".into());
        person.events.push(occupation(
            "Navigator, US Army Air Forces",
            Some(1942),
            None,
        ));
        person.events.push(Event {
            id: String::new(),
            kind: EventKind::Military,
            date: KinDate::from_ymd(1944, 5, 11),
            place: Some(chicago.clone().unwrap_or_default()),
            description: "Killed in a training accident".into(),
            confidence: Confidence::High,
            ..Event::default()
        });
    }

    // ---- generation 3 ----------------------------------------------------

    let alice = mk(
        &mut p,
        "Alice",
        "Lindqvist",
        Sex::Female,
        1909,
        4,
        21,
        chicago.clone(),
        Some(1997),
        chicago.clone(),
    );
    if let Some(person) = p.person_mut(&alice) {
        person.names.push(Name {
            given: "Alice".into(),
            surname: "Moore".into(),
            ..Name::default()
        });
    }
    let e_fam = p.ensure_union(&erik, &alice);
    p.add_event(
        &e_fam,
        marriage(1933, 9, 2, chicago.clone(), Some(letters.clone())),
    );
    let robert = mk(
        &mut p,
        "Robert",
        "Lindqvist",
        Sex::Male,
        1934,
        7,
        17,
        chicago.clone(),
        Some(2015),
        rockford.clone(),
    );
    let margaret = mk(
        &mut p,
        "Margaret",
        "Carter",
        Sex::Female,
        1937,
        2,
        3,
        chicago.clone(),
        Some(2018),
        chicago.clone(),
    );
    let thomas = mk(
        &mut p,
        "Thomas",
        "Lindqvist",
        Sex::Male,
        1942,
        10,
        29,
        chicago.clone(),
        None,
        None,
    );
    if let Some(person) = p.person_mut(&thomas) {
        person.living = Some(true);
        person
            .events
            .push(occupation("Civil engineer", Some(1965), None));
    }
    for child in [&robert, &margaret, &thomas] {
        p.add_child(&erik, child);
    }

    let frank = mk(
        &mut p,
        "Frank",
        "Hall",
        Sex::Male,
        1904,
        3,
        12,
        rockford.clone(),
        Some(1972),
        rockford.clone(),
    );
    let i_fam = p.ensure_union(&ingrid, &frank);
    p.add_event(&i_fam, marriage(1940, 6, 15, rockford.clone(), None));
    let susan = mk(
        &mut p,
        "Susan",
        "Bennett",
        Sex::Female,
        1944,
        1,
        9,
        rockford.clone(),
        None,
        None,
    );
    if let Some(person) = p.person_mut(&susan) {
        person.living = Some(true);
    }
    p.add_child(&ingrid, &susan);

    let hilda = mk(
        &mut p,
        "Hilda",
        "Ek",
        Sex::Female,
        1910,
        8,
        24,
        minneapolis.clone(),
        Some(1998),
        minneapolis.clone(),
    );
    let l_fam = p.ensure_union(&lars, &hilda);
    p.add_event(&l_fam, marriage(1936, 4, 4, minneapolis.clone(), None));
    let peter = mk(
        &mut p,
        "Peter",
        "Ek",
        Sex::Male,
        1938,
        11,
        12,
        minneapolis.clone(),
        Some(2018),
        minneapolis.clone(),
    );
    let anna = mk(
        &mut p,
        "Anna",
        "Ek",
        Sex::Female,
        1941,
        7,
        8,
        minneapolis.clone(),
        None,
        None,
    );
    if let Some(person) = p.person_mut(&anna) {
        person.living = Some(true);
        person
            .events
            .push(occupation("Librarian", Some(1964), None));
    }
    for child in [&peter, &anna] {
        p.add_child(&lars, child);
    }

    let george = mk(
        &mut p,
        "George",
        "Reed",
        Sex::Male,
        1908,
        5,
        1,
        chicago.clone(),
        Some(1980),
        minneapolis.clone(),
    );
    let a_fam2 = p.ensure_union(&astrid, &george);
    p.add_event(&a_fam2, marriage(1943, 12, 18, minneapolis.clone(), None));
    let ellen = mk(
        &mut p,
        "Ellen",
        "Reed",
        Sex::Female,
        1946,
        6,
        30,
        minneapolis.clone(),
        None,
        None,
    );
    if let Some(person) = p.person_mut(&ellen) {
        person.living = Some(true);
    }
    p.add_child(&astrid, &ellen);

    // ---- generation 4 (living) ------------------------------------------

    let carol = mk(
        &mut p,
        "Carol",
        "Lindqvist",
        Sex::Female,
        1938,
        9,
        5,
        rockford.clone(),
        None,
        None,
    );
    if let Some(person) = p.person_mut(&carol) {
        person.living = Some(true);
        person.names.push(Name {
            given: "Carol".into(),
            surname: "Petersen".into(),
            ..Name::default()
        });
    }
    let r_fam = p.ensure_union(&robert, &carol);
    p.add_event(&r_fam, marriage(1960, 8, 20, rockford.clone(), None));
    let michael = mk(
        &mut p,
        "Michael",
        "Lindqvist",
        Sex::Male,
        1962,
        4,
        14,
        rockford.clone(),
        None,
        None,
    );
    let linda = mk(
        &mut p,
        "Linda",
        "Lindqvist",
        Sex::Female,
        1965,
        11,
        2,
        rockford.clone(),
        None,
        None,
    );
    for child in [&michael, &linda] {
        p.add_child(&robert, child);
    }
    if let Some(person) = p.person_mut(&michael) {
        person.living = Some(true);
        person
            .events
            .push(occupation("Software engineer", Some(1988), None));
    }
    if let Some(person) = p.person_mut(&linda) {
        person.living = Some(true);
        person
            .events
            .push(occupation("Museum curator", Some(1990), None));
    }

    let james = mk(
        &mut p,
        "James",
        "Carter",
        Sex::Male,
        1933,
        6,
        22,
        chicago.clone(),
        Some(2010),
        chicago.clone(),
    );
    let m_fam = p.ensure_union(&margaret, &james);
    p.add_event(&m_fam, marriage(1965, 5, 1, chicago.clone(), None));
    let emily = mk(
        &mut p,
        "Emily",
        "Carter",
        Sex::Female,
        1968,
        3,
        19,
        chicago.clone(),
        None,
        None,
    );
    if let Some(person) = p.person_mut(&emily) {
        person.living = Some(true);
        person
            .events
            .push(occupation("Archivist", Some(1994), None));
    }
    p.add_child(&margaret, &emily);

    let patricia = mk(
        &mut p,
        "Patricia",
        "Lindqvist",
        Sex::Female,
        1945,
        2,
        27,
        chicago.clone(),
        None,
        None,
    );
    if let Some(person) = p.person_mut(&patricia) {
        person.living = Some(true);
    }
    let t_fam = p.ensure_union(&thomas, &patricia);
    p.add_event(&t_fam, marriage(1970, 9, 12, chicago.clone(), None));
    let daniel = mk(
        &mut p,
        "Daniel",
        "Lindqvist",
        Sex::Male,
        1972,
        7,
        30,
        chicago.clone(),
        None,
        None,
    );
    let sarah = mk(
        &mut p,
        "Sarah",
        "Lindqvist",
        Sex::Female,
        1977,
        5,
        5,
        chicago.clone(),
        None,
        None,
    );
    for child in [&daniel, &sarah] {
        p.add_child(&thomas, child);
    }
    if let Some(person) = p.person_mut(&daniel) {
        person.living = Some(true);
        person
            .events
            .push(occupation("Urban planner", Some(1998), None));
    }
    if let Some(person) = p.person_mut(&sarah) {
        person.living = Some(true);
        person.events.push(occupation("Teacher", Some(2001), None));
    }

    let paul = mk(
        &mut p,
        "Paul",
        "Bennett",
        Sex::Male,
        1942,
        8,
        3,
        chicago.clone(),
        None,
        None,
    );
    if let Some(person) = p.person_mut(&paul) {
        person.living = Some(true);
    }
    let s_fam2 = p.ensure_union(&susan, &paul);
    p.add_event(&s_fam2, marriage(1968, 10, 5, chicago.clone(), None));
    let mark = mk(
        &mut p,
        "Mark",
        "Bennett",
        Sex::Male,
        1970,
        12,
        11,
        chicago.clone(),
        None,
        None,
    );
    if let Some(person) = p.person_mut(&mark) {
        person.living = Some(true);
    }
    p.add_child(&susan, &mark);

    // A step relationship, so the relationship engine has something to say.
    let second_wife = mk(
        &mut p,
        "Ruth",
        "Lindqvist",
        Sex::Female,
        1910,
        4,
        4,
        stockholm.clone(),
        Some(1988),
        chicago.clone(),
    );
    if let Some(person) = p.person_mut(&second_wife) {
        person.names.push(Name {
            given: "Ruth".into(),
            surname: "Sandell".into(),
            ..Name::default()
        });
    }
    let _ = p.ensure_union(&nils, &second_wife);

    // Notes and sources on the central people.
    if let Some(person) = p.person_mut(&erik) {
        person.notes = "Erik trained as an architect at the Armour Institute and spent most of his career with a small Chicago practice. He kept the family letters and annotated the 1893 manifest in pencil.".into();
        person.tags.push("Architect".into());
        person.citations.push(Citation {
            source: letters.clone(),
            page: "folder 2".into(),
            quality: Confidence::High,
            note: String::new(),
        });
        if let Some(event) = person.birth() {
            let _ = event;
        }
    }
    if let Some(person) = p.person_mut(&elias) {
        person.notes = "Elias left Gothenburg in 1893 and settled on the Near West Side. The parish register records his trade as carpenter; the Chicago city directory lists a workshop on West Taylor Street.".into();
    }
    if let Some(person) = p.person_mut(&marta) {
        person.notes = "Marta's maiden name is recorded as Berg in the household examination roll. Family letters call her 'Mormor Marta'.".into();
    }

    // Attach a citation to the immigration date.
    for id in [&elias, &marta] {
        if let Some(person) = p.person_mut(id) {
            for event in &mut person.events {
                if event.kind == EventKind::Immigration {
                    event.citations.push(Citation {
                        source: ellis.clone(),
                        page: "p. 4".into(),
                        quality: Confidence::High,
                        note: "SS Thingvalla, arrived 12 April 1893".into(),
                    });
                }
                if event.kind == EventKind::Death {
                    event.citations.push(Citation {
                        source: death_index.clone(),
                        page: String::new(),
                        quality: Confidence::Normal,
                        note: String::new(),
                    });
                }
            }
        }
    }

    // ---- media -----------------------------------------------------------

    let mut photo = Media::new("", "Photo: Elias and Marta, 1890", MediaKind::Photo);
    photo.caption = "Studio portrait taken in Gothenburg before the family emigrated.".into();
    photo.people = vec![elias.clone(), marta.clone()];
    photo.tags = vec!["portrait".into(), "Gothenburg".into()];
    let photo_id = p.add_media(photo);

    let mut manifest = Media::new("", "Document: SS Thingvalla manifest", MediaKind::Document);
    manifest.caption = "Passenger list, New York, 12 April 1893.".into();
    manifest.people = vec![elias.clone(), marta.clone()];
    manifest.tags = vec!["immigration".into(), "New York".into()];
    let manifest_id = p.add_media(manifest);

    let mut letter = Media::new("", "Letter: Marta to Anders, 1918", MediaKind::Document);
    letter.caption = "Marta writes to Anders about Nils's death.".into();
    letter.people = vec![marta.clone(), anders.clone(), nils.clone()];
    letter.tags = vec!["letter".into()];
    let letter_id = p.add_media(letter);

    let mut house = Media::new("", "Photo: 1247 West Taylor Street", MediaKind::Photo);
    house.caption = "The Lindqvist family home in Chicago, photographed in 1952.".into();
    house.people = vec![anders.clone(), elsa.clone()];
    house.tags = vec!["Chicago".into(), "house".into()];
    let house_id = p.add_media(house);

    for (person_id, media_id) in [
        (&elias, &photo_id),
        (&marta, &photo_id),
        (&elias, &manifest_id),
        (&marta, &manifest_id),
        (&marta, &letter_id),
        (&anders, &letter_id),
        (&anders, &house_id),
    ] {
        if let Some(person) = p.person_mut(person_id) {
            if !person.media.contains(media_id) {
                person.media.push(media_id.clone());
            }
        }
    }

    // ---- research --------------------------------------------------------

    let mut task = ResearchTask::new("Locate Elias's 1893 departure record", "The Ellis Island manifest gives an arrival date; find the Gothenburg emigration book for the departure date and ship.");
    task.person = Some(elias.clone());
    task.priority = 1;
    task.due = "2027-Q1".into();
    p.add_task(task);

    let mut task = ResearchTask::new("Prove Marta's parents", "The household examination roll should name her parents. Request a scan of the 1861–1870 volume.");
    task.person = Some(marta.clone());
    task.priority = 1;
    task.status = crate::research::TaskStatus::InProgress;
    p.add_task(task);

    let mut task = ResearchTask::new(
        "Order Nils's death certificate",
        "Cook County index gives a certificate number; order a certified copy to confirm parents.",
    );
    task.person = Some(nils.clone());
    task.priority = 2;
    task.due = "2026-12".into();
    p.add_task(task);

    let mut task = ResearchTask::new(
        "Transcribe the 1918 letter",
        "Three pages, pencil, water damage on the second page.",
    );
    task.person = Some(marta.clone());
    task.priority = 3;
    task.status = crate::research::TaskStatus::Done;
    p.add_task(task);

    let mut task = ResearchTask::new("Find David Nyberg's service record", "He served with a US Army Air Forces navigation unit. Request the Individual Deceased Personnel File.");
    task.person = Some(david.clone());
    task.priority = 2;
    task.status = crate::research::TaskStatus::Blocked;
    p.add_task(task);

    p.set_home(Some(&erik));
    p.settings.chart_depth = 4;
    p.settings.show_birth_years = true;
    p.touch();
    p
}

#[allow(clippy::too_many_arguments)]
fn mk(
    p: &mut Project,
    given: &str,
    surname: &str,
    sex: Sex,
    birth_year: i32,
    birth_month: u8,
    birth_day: u8,
    birth_place: Option<String>,
    death_year: Option<i32>,
    death_place: Option<String>,
) -> String {
    let id = p.create_person(Name::new(given, surname), sex);
    let mut birth = Event::new(
        "",
        EventKind::Birth,
        KinDate::from_ymd(birth_year, birth_month, birth_day),
    );
    birth.place = birth_place;
    birth.confidence = Confidence::High;
    p.add_event(&id, birth);

    if let Some(year) = death_year {
        let mut death = Event::new("", EventKind::Death, KinDate::from_year(year));
        death.place = death_place;
        death.confidence = Confidence::Normal;
        p.add_event(&id, death);
        if let Some(person) = p.person_mut(&id) {
            person.living = Some(false);
        }
    } else if let Some(person) = p.person_mut(&id) {
        person.living = Some(true);
    }

    id
}

fn occupation(title: &str, year: Option<i32>, place: Option<String>) -> Event {
    let mut event = Event::new(
        "",
        EventKind::Occupation,
        year.map(KinDate::from_year).unwrap_or_default(),
    );
    event.description = title.to_string();
    event.place = place;
    event
}

fn residence(year: i32, place: Option<String>) -> Event {
    let mut event = Event::new("", EventKind::Residence, KinDate::from_year(year));
    event.place = place;
    event
}

fn immigration(year: i32, place: Option<String>) -> Event {
    let mut event = Event::new("", EventKind::Immigration, KinDate::from_year(year));
    event.place = place;
    event
}

fn census_event(year: i32, place: Option<String>, source: String) -> Event {
    let mut event = Event::new("", EventKind::Census, KinDate::from_year(year));
    event.place = place;
    event.citations.push(Citation {
        source,
        page: String::new(),
        quality: Confidence::Normal,
        note: String::new(),
    });
    event
}

fn marriage(year: i32, month: u8, day: u8, place: Option<String>, source: Option<String>) -> Event {
    let mut event = Event::new("", EventKind::Marriage, KinDate::from_ymd(year, month, day));
    event.place = place;
    if let Some(source) = source {
        event.citations.push(Citation {
            source,
            page: String::new(),
            quality: Confidence::High,
            note: String::new(),
        });
    }
    event
}

/// A tiny empty tree with one person, used for "New project".
pub fn starter_project(title: &str) -> Project {
    let mut project = Project::new(title);
    let id = project.create_person(Name::default(), Sex::Unknown);
    project.set_home(Some(&id));
    project
}

/// A person record for tests and CLI fixtures.
pub fn blank_person(given: &str, surname: &str, sex: Sex) -> Person {
    Person::new("", Name::new(given, surname), sex)
}

/// Add a parent pair to an existing person, creating a family.
pub fn attach_parents(project: &mut Project, child: &str, father: &str, mother: &str) {
    let family = project.ensure_union(father, mother);
    project.attach_child(&family, child);
}
