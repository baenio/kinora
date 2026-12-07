//! A stateful Kinora session shared by the CLI, the JSON-RPC channel and MCP.

use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{anyhow, bail, Context, Result};
use kinora_core::{
    Citation, Event, EventKind, KinDate, Media, MediaKind, Name, Person, Place, Project,
    ResearchTask, Sex, Source, TaskStatus,
};
use serde_json::{json, Value};

pub fn load_project(path: &Path) -> Result<Project> {
    let text =
        fs::read_to_string(path).with_context(|| format!("cannot read {}", path.display()))?;
    let lower = path.to_string_lossy().to_lowercase();
    let trimmed = text.trim_start();
    if lower.ends_with(".ged")
        || lower.ends_with(".gedcom")
        || trimmed.starts_with("0 HEAD")
        || trimmed.starts_with("0 head")
    {
        kinora_gedcom::from_gedcom(&text).map_err(|e| anyhow!(e))
    } else {
        Project::from_json(&text).map_err(|e| anyhow!(e))
    }
}

pub fn save_project(path: &Path, project: &Project) -> Result<()> {
    if let Some(parent) = path.parent() {
        if !parent.as_os_str().is_empty() {
            fs::create_dir_all(parent)?;
        }
    }
    fs::write(path, project.to_json()?).with_context(|| format!("cannot write {}", path.display()))
}

pub struct Session {
    pub project: Option<Project>,
    pub path: Option<PathBuf>,
    pub autosave: bool,
}

impl Session {
    pub fn new(path: Option<PathBuf>) -> Result<Self> {
        let mut session = Self {
            project: None,
            path: None,
            autosave: true,
        };
        if let Some(path) = path {
            session.open(&path)?;
        }
        Ok(session)
    }

    pub fn open(&mut self, path: &Path) -> Result<Value> {
        let project = load_project(path)?;
        self.path = Some(path.to_path_buf());
        let info = project_info(&project, Some(path));
        self.project = Some(project);
        Ok(info)
    }

    pub fn require(&mut self) -> Result<&mut Project> {
        self.project
            .as_mut()
            .ok_or_else(|| anyhow!("no project is open; call project.open or pass --project"))
    }

    pub fn project(&self) -> Result<&Project> {
        self.project
            .as_ref()
            .ok_or_else(|| anyhow!("no project is open; call project.open or pass --project"))
    }

    pub fn save(&mut self, path: Option<&Path>) -> Result<Value> {
        let target = path
            .map(Path::to_path_buf)
            .or_else(|| self.path.clone())
            .ok_or_else(|| anyhow!("no path: pass a path or open a project"))?;
        let project = self
            .project
            .as_ref()
            .ok_or_else(|| anyhow!("no project is open"))?;
        save_project(&target, project)?;
        self.path = Some(target.clone());
        Ok(json!({"saved": target, "people": project.people.len()}))
    }

    pub fn open_gedcom_text(&mut self, text: &str, path: Option<&Path>) -> Result<Value> {
        let project = kinora_gedcom::from_gedcom(text).map_err(|e| anyhow!(e))?;
        let info = project_info(&project, path);
        self.project = Some(project);
        self.path = path.map(Path::to_path_buf);
        Ok(info)
    }

    pub fn info(&self) -> Result<Value> {
        let project = self.project()?;
        Ok(project_info(project, self.path.as_deref()))
    }

    pub fn stats(&self) -> Result<Value> {
        let project = self.project()?;
        Ok(serde_json::to_value(project.stats())?)
    }

    pub fn validate(&self) -> Result<Value> {
        let project = self.project()?;
        let issues: Vec<Value> = project
            .validate()
            .into_iter()
            .map(|issue| {
                json!({
                    "severity": issue.severity.label(),
                    "subject": issue.subject,
                    "type": if project.people.contains_key(&issue.subject) { "person" } else { "family" },
                    "message": issue.message,
                })
            })
            .collect();
        Ok(json!({"issues": issues}))
    }

    pub fn list_people(&self, query: Option<&str>, limit: Option<usize>) -> Result<Value> {
        let project = self.project()?;
        let query = query.map(|q| q.to_lowercase());
        let mut people: Vec<Value> = project
            .people_sorted()
            .into_iter()
            .filter(|person| {
                let Some(query) = &query else {
                    return true;
                };
                if query.is_empty() {
                    return true;
                }
                person.display_name().to_lowercase().contains(query)
                    || person.notes.to_lowercase().contains(query)
                    || person.tags.join(" ").to_lowercase().contains(query)
            })
            .map(|person| {
                json!({
                    "id": person.id,
                    "name": person.display_name(),
                    "sex": person.sex.label(),
                    "birth": person.birth().map(|e| json!({
                        "date": e.date.display(),
                        "year": e.date.year,
                        "place": e.place.as_deref().and_then(|id| project.places.get(id)).map(|p| p.display()),
                    })),
                    "death": person.death().map(|e| json!({
                        "date": e.date.display(),
                        "year": e.date.year,
                        "place": e.place.as_deref().and_then(|id| project.places.get(id)).map(|p| p.display()),
                    })),
                    "lifespan": person.lifespan(),
                    "living": person.is_living(),
                    "tags": person.tags,
                    "parents": project.parents(&person.id).len(),
                    "partners": project.partners(&person.id).len(),
                    "children": project.children(&person.id).len(),
                })
            })
            .collect();
        if let Some(limit) = limit {
            people.truncate(limit);
        }
        Ok(json!({"count": people.len(), "people": people}))
    }

    pub fn get_person(&self, key: &str) -> Result<Value> {
        let project = self.project()?;
        let id = resolve_person(project, key)?;
        let person = project
            .person(&id)
            .ok_or_else(|| anyhow!("person {id} not found"))?;
        Ok(json!({
            "person": person,
            "parents": project.parents(&id),
            "partners": project.partners(&id),
            "children": project.children(&id),
            "siblings": project.siblings(&id),
            "families_as_child": person.famc,
            "families_as_spouse": person.fams,
            "tasks": project.tasks_for(&id),
        }))
    }

    // ---- mutations -------------------------------------------------------

    pub fn add_person(&mut self, args: &Value) -> Result<Value> {
        let project = self.require()?;
        let given = str_arg(args, "given").unwrap_or_default();
        let surname = str_arg(args, "surname").unwrap_or_default();
        let middle = str_arg(args, "middle").unwrap_or_default();
        let sex = sex_arg(args.get("sex").and_then(Value::as_str).unwrap_or("unknown"));
        let mut person = Person::new(
            "",
            Name {
                given,
                middle,
                surname,
                ..Name::default()
            },
            sex,
        );
        person.notes = str_arg(args, "notes").unwrap_or_default();
        person.private = args
            .get("private")
            .and_then(Value::as_bool)
            .unwrap_or(false);
        if let Some(living) = args.get("living").and_then(Value::as_bool) {
            person.living = Some(living);
        }
        if let Some(tags) = args.get("tags").and_then(Value::as_array) {
            person.tags = tags
                .iter()
                .filter_map(|v| v.as_str().map(str::to_string))
                .collect();
        }
        let id = project.insert_person(person);

        if let Some(date) = str_arg(args, "birth") {
            let mut event = Event::new("", EventKind::Birth, KinDate::parse(&date));
            event.place = str_arg(args, "birth_place").and_then(|p| project.ensure_place(&p));
            if let Some(source) = args.get("sources").and_then(Value::as_array) {
                for source in source {
                    if let Some(source_id) = source.get("source").and_then(Value::as_str) {
                        event.citations.push(Citation {
                            source: source_id.to_string(),
                            page: source
                                .get("page")
                                .and_then(Value::as_str)
                                .unwrap_or("")
                                .to_string(),
                            ..Citation::default()
                        });
                    }
                }
            }
            project.add_event(&id, event);
        }
        if let Some(date) = str_arg(args, "death") {
            let mut event = Event::new("", EventKind::Death, KinDate::parse(&date));
            event.place = str_arg(args, "death_place").and_then(|p| project.ensure_place(&p));
            project.add_event(&id, event);
            if let Some(person) = project.people.get_mut(&id) {
                person.living = Some(false);
            }
        } else if project
            .people
            .get(&id)
            .map(|p| p.living.is_none())
            .unwrap_or(false)
        {
            if let Some(person) = project.people.get_mut(&id) {
                person.living = Some(true);
            }
        }

        for parent in string_array(args, "parents") {
            let parent_id = resolve_person(project, &parent)?;
            project.add_parent(&id, &parent_id, kinora_core::ParentKind::Biological);
        }
        for partner in string_array(args, "partners") {
            let partner_id = resolve_person(project, &partner)?;
            project.ensure_union(&id, &partner_id);
        }
        for child in string_array(args, "children") {
            let child_id = resolve_person(project, &child)?;
            project.add_child(&id, &child_id);
        }
        if project.meta.home_person.is_none() {
            project.meta.home_person = Some(id.clone());
        }
        let summary = person_summary(project, &id);
        if self.autosave {
            let _ = self.save(None);
        }
        Ok(json!({"id": id, "person": summary}))
    }

    pub fn update_person(&mut self, args: &Value) -> Result<Value> {
        let key = str_arg(args, "id").ok_or_else(|| anyhow!("id is required"))?;
        let project = self.require()?;
        let id = resolve_person(project, &key)?;
        let person = project
            .people
            .get_mut(&id)
            .ok_or_else(|| anyhow!("person {id} not found"))?;
        if let Some(name) = args.get("name").and_then(Value::as_object) {
            if person.names.is_empty() {
                person.names.push(Name::default());
            }
            let primary = &mut person.names[0];
            if let Some(v) = name.get("given").and_then(Value::as_str) {
                primary.given = v.to_string();
            }
            if let Some(v) = name.get("surname").and_then(Value::as_str) {
                primary.surname = v.to_string();
            }
            if let Some(v) = name.get("middle").and_then(Value::as_str) {
                primary.middle = v.to_string();
            }
            if let Some(v) = name.get("prefix").and_then(Value::as_str) {
                primary.prefix = v.to_string();
            }
            if let Some(v) = name.get("suffix").and_then(Value::as_str) {
                primary.suffix = v.to_string();
            }
            if let Some(v) = name.get("nickname").and_then(Value::as_str) {
                primary.nickname = v.to_string();
            }
        }
        if let Some(v) = args.get("sex").and_then(Value::as_str) {
            person.sex = sex_arg(v);
        }
        if let Some(v) = args.get("notes").and_then(Value::as_str) {
            person.notes = v.to_string();
        }
        if let Some(v) = args.get("private").and_then(Value::as_bool) {
            person.private = v;
        }
        if let Some(v) = args.get("living").and_then(Value::as_bool) {
            person.living = Some(v);
        }
        if let Some(tags) = args.get("tags").and_then(Value::as_array) {
            person.tags = tags
                .iter()
                .filter_map(|v| v.as_str().map(str::to_string))
                .collect();
        }
        let updated = person_summary(project, &id);
        if self.autosave {
            let _ = self.save(None);
        }
        Ok(json!({"updated": id, "person": updated}))
    }

    pub fn delete_person(&mut self, key: &str) -> Result<Value> {
        let project = self.require()?;
        let id = resolve_person(project, key)?;
        let removed = project.remove_person(&id);
        if self.autosave {
            let _ = self.save(None);
        }
        Ok(json!({"deleted": id, "found": removed.is_some()}))
    }

    pub fn add_relationship(&mut self, args: &Value) -> Result<Value> {
        let kind = str_arg(args, "kind").unwrap_or_else(|| "parent_child".to_string());
        let project = self.require()?;
        match kind.as_str() {
            "parent_child" | "parent" => {
                let parent = resolve_person(
                    project,
                    &str_arg(args, "parent").ok_or_else(|| anyhow!("parent is required"))?,
                )?;
                let child = resolve_person(
                    project,
                    &str_arg(args, "child").ok_or_else(|| anyhow!("child is required"))?,
                )?;
                let family =
                    project.add_parent(&child, &parent, kinora_core::ParentKind::Biological);
                if self.autosave {
                    let _ = self.save(None);
                }
                Ok(json!({"family": family, "parent": parent, "child": child}))
            }
            "partner" | "spouse" => {
                let a = resolve_person(
                    project,
                    &str_arg(args, "a")
                        .or_else(|| str_arg(args, "person"))
                        .ok_or_else(|| anyhow!("a is required"))?,
                )?;
                let b = resolve_person(
                    project,
                    &str_arg(args, "b")
                        .or_else(|| str_arg(args, "partner"))
                        .ok_or_else(|| anyhow!("b is required"))?,
                )?;
                let family = project.ensure_union(&a, &b);
                if self.autosave {
                    let _ = self.save(None);
                }
                Ok(json!({"family": family, "a": a, "b": b}))
            }
            "child" => {
                let parent = resolve_person(
                    project,
                    &str_arg(args, "parent").ok_or_else(|| anyhow!("parent is required"))?,
                )?;
                let child = resolve_person(
                    project,
                    &str_arg(args, "child").ok_or_else(|| anyhow!("child is required"))?,
                )?;
                let family = project.add_child(&parent, &child);
                if self.autosave {
                    let _ = self.save(None);
                }
                Ok(json!({"family": family, "parent": parent, "child": child}))
            }
            other => {
                bail!("unknown relationship kind `{other}`; use parent_child, partner or child")
            }
        }
    }

    pub fn add_event(&mut self, args: &Value) -> Result<Value> {
        let owner = str_arg(args, "owner").ok_or_else(|| anyhow!("owner is required"))?;
        let kind = event_kind(args.get("kind").and_then(Value::as_str).unwrap_or("other"));
        let date = KinDate::parse(&str_arg(args, "date").unwrap_or_default());
        let project = self.require()?;
        let owner_id =
            if project.people.contains_key(&owner) || project.families.contains_key(&owner) {
                owner.clone()
            } else {
                resolve_person(project, &owner)?
            };
        let mut event = Event::new("", kind, date);
        event.description = str_arg(args, "description").unwrap_or_default();
        event.other_label = str_arg(args, "label").unwrap_or_default();
        event.place = str_arg(args, "place").and_then(|p| project.ensure_place(&p));
        if let Some(source) = str_arg(args, "source") {
            event.citations.push(Citation {
                source,
                page: str_arg(args, "page").unwrap_or_default(),
                ..Citation::default()
            });
        }
        let id = project.add_event(&owner_id, event);
        if self.autosave {
            let _ = self.save(None);
        }
        Ok(json!({"id": id, "owner": owner_id}))
    }

    pub fn add_place(&mut self, args: &Value) -> Result<Value> {
        let name = str_arg(args, "name").ok_or_else(|| anyhow!("name is required"))?;
        let project = self.require()?;
        let mut place = Place::new("", &name);
        place.region = str_arg(args, "region").unwrap_or_default();
        place.country = str_arg(args, "country").unwrap_or_default();
        place.latitude = args.get("latitude").and_then(Value::as_f64);
        place.longitude = args.get("longitude").and_then(Value::as_f64);
        place.notes = str_arg(args, "notes").unwrap_or_default();
        let id = project.add_place(place);
        if self.autosave {
            let _ = self.save(None);
        }
        Ok(json!({"id": id}))
    }

    pub fn add_source(&mut self, args: &Value) -> Result<Value> {
        let title = str_arg(args, "title").ok_or_else(|| anyhow!("title is required"))?;
        let project = self.require()?;
        let mut source = Source::new("", &title);
        source.author = str_arg(args, "author").unwrap_or_default();
        source.publication = str_arg(args, "publication").unwrap_or_default();
        source.repository = str_arg(args, "repository").unwrap_or_default();
        source.url = str_arg(args, "url").unwrap_or_default();
        source.notes = str_arg(args, "notes").unwrap_or_default();
        source.person = str_arg(args, "person").and_then(|p| resolve_person(project, &p).ok());
        let id = project.add_source(source);
        if self.autosave {
            let _ = self.save(None);
        }
        Ok(json!({"id": id}))
    }

    pub fn add_media(&mut self, args: &Value) -> Result<Value> {
        let title = str_arg(args, "title").unwrap_or_default();
        let project = self.require()?;
        let mut media = Media::new(
            "",
            &title,
            media_kind(args.get("kind").and_then(Value::as_str).unwrap_or("photo")),
        );
        media.path = str_arg(args, "path").unwrap_or_default();
        media.caption = str_arg(args, "caption").unwrap_or_default();
        media.people = string_array(args, "people")
            .iter()
            .filter_map(|p| resolve_person(project, p).ok())
            .collect();
        if let Some(tags) = args.get("tags").and_then(Value::as_array) {
            media.tags = tags
                .iter()
                .filter_map(|v| v.as_str().map(str::to_string))
                .collect();
        }
        let id = project.add_media(media);
        if self.autosave {
            let _ = self.save(None);
        }
        Ok(json!({"id": id}))
    }

    pub fn add_task(&mut self, args: &Value) -> Result<Value> {
        let title = str_arg(args, "title").ok_or_else(|| anyhow!("title is required"))?;
        let project = self.require()?;
        let mut task = ResearchTask::new("", &title);
        task.detail = str_arg(args, "detail").unwrap_or_default();
        task.person = str_arg(args, "person").and_then(|p| resolve_person(project, &p).ok());
        task.due = str_arg(args, "due").unwrap_or_default();
        task.priority = args
            .get("priority")
            .and_then(Value::as_u64)
            .unwrap_or(2)
            .clamp(1, 3) as u8;
        task.status = task_status(args.get("status").and_then(Value::as_str).unwrap_or("open"));
        let id = project.add_task(task);
        if self.autosave {
            let _ = self.save(None);
        }
        Ok(json!({"id": id}))
    }

    pub fn search(&self, query: &str, limit: usize) -> Result<Value> {
        let project = self.project()?;
        let hits: Vec<Value> = project
            .search(query, limit)
            .into_iter()
            .map(|hit| {
                json!({
                    "kind": hit.kind.label().to_lowercase(),
                    "id": hit.id,
                    "title": hit.title,
                    "context": hit.context,
                })
            })
            .collect();
        Ok(json!({"query": query, "results": hits}))
    }

    pub fn report(&self, kind: &str, person: Option<&str>, format: &str) -> Result<Value> {
        let project = self.project()?;
        let kind = match kind.to_lowercase().as_str() {
            "family" | "family_group" | "family-group" => kinora_core::ReportKind::FamilyGroup,
            "pedigree" => kinora_core::ReportKind::Pedigree,
            "descendants" => kinora_core::ReportKind::Descendants,
            "ahnentafel" => kinora_core::ReportKind::Ahnentafel,
            "statistics" | "stats" => kinora_core::ReportKind::Statistics,
            other => bail!("unknown report kind `{other}`"),
        };
        let focus = match person {
            Some(person) => Some(resolve_person(project, person)?),
            None => None,
        };
        let markdown = kinora_core::reports::render_markdown(project, kind, focus.as_deref());
        if format == "html" {
            Ok(
                json!({"format": "html", "content": kinora_core::reports::render_html(&markdown, &project.meta.title)}),
            )
        } else {
            Ok(json!({"format": "markdown", "content": markdown}))
        }
    }
}

pub fn project_info(project: &Project, path: Option<&Path>) -> Value {
    let stats = project.stats();
    json!({
        "title": project.meta.title,
        "subtitle": project.meta.subtitle,
        "author": project.meta.author,
        "format": project.format,
        "version": project.app,
        "path": path.map(|p| p.to_string_lossy().to_string()),
        "home_person": project.meta.home_person,
        "counts": {
            "people": project.people.len(),
            "families": project.families.len(),
            "places": project.places.len(),
            "sources": project.sources.len(),
            "media": project.media.len(),
            "research": project.research.len(),
            "open_tasks": project.open_tasks(),
        },
        "generations": stats.generations,
        "completeness": stats.completeness,
        "date_range": project.date_range(),
    })
}

pub fn person_summary(project: &Project, id: &str) -> Value {
    let Some(person) = project.person(id) else {
        return json!({"id": id, "missing": true});
    };
    json!({
        "id": person.id,
        "name": person.display_name(),
        "sex": person.sex.label(),
        "lifespan": person.lifespan(),
        "living": person.is_living(),
        "tags": person.tags,
        "birth": person.birth().map(|e| e.date.display()),
        "death": person.death().map(|e| e.date.display()),
        "parents": project.parents(id),
        "partners": project.partners(id),
        "children": project.children(id),
    })
}

pub fn resolve_person(project: &Project, key: &str) -> Result<String> {
    let key = key.trim();
    if project.people.contains_key(key) {
        return Ok(key.to_string());
    }
    let lower = key.to_lowercase();
    let mut exact = Vec::new();
    let mut contains = Vec::new();
    for person in project.people.values() {
        let name = person.display_name().to_lowercase();
        if name == lower {
            exact.push(person.id.clone());
        } else if name.contains(&lower) {
            contains.push(person.id.clone());
        }
    }
    if exact.len() == 1 {
        return Ok(exact[0].clone());
    }
    if contains.len() == 1 {
        return Ok(contains[0].clone());
    }
    if exact.len() > 1 || contains.len() > 1 {
        let mut ids = exact;
        ids.extend(contains);
        ids.sort();
        ids.dedup();
        bail!("`{key}` matches several people: {}", ids.join(", "));
    }
    bail!("no person matches `{key}`")
}

fn str_arg(args: &Value, key: &str) -> Option<String> {
    args.get(key)
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
}

fn string_array(args: &Value, key: &str) -> Vec<String> {
    args.get(key)
        .and_then(Value::as_array)
        .map(|a| {
            a.iter()
                .filter_map(|v| v.as_str().map(str::to_string))
                .collect()
        })
        .unwrap_or_default()
}

pub fn sex_arg(value: &str) -> Sex {
    match value.to_lowercase().as_str() {
        "m" | "male" | "man" => Sex::Male,
        "f" | "female" | "woman" => Sex::Female,
        "o" | "other" => Sex::Other,
        _ => Sex::Unknown,
    }
}

pub fn event_kind(value: &str) -> EventKind {
    let value = value.to_lowercase();
    EventKind::ALL
        .into_iter()
        .find(|kind| {
            kind.label().to_lowercase() == value || format!("{kind:?}").to_lowercase() == value
        })
        .unwrap_or(EventKind::Other)
}

pub fn media_kind(value: &str) -> MediaKind {
    match value.to_lowercase().as_str() {
        "photo" | "image" => MediaKind::Photo,
        "document" | "doc" => MediaKind::Document,
        "audio" => MediaKind::Audio,
        "video" => MediaKind::Video,
        _ => MediaKind::Other,
    }
}

pub fn task_status(value: &str) -> TaskStatus {
    match value.to_lowercase().replace(['-', '_'], " ").as_str() {
        "in progress" | "inprogress" => TaskStatus::InProgress,
        "done" | "complete" | "completed" => TaskStatus::Done,
        "blocked" => TaskStatus::Blocked,
        _ => TaskStatus::Open,
    }
}
