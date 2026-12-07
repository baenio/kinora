//! Model Context Protocol server over stdio.
//!
//! Kinora exposes its whole tree as a small set of tools so an agent can read,
//! edit, validate and export a family project without screen automation.

use std::io::{self, BufRead, Write};

use anyhow::Result;
use serde_json::{json, Value};

use crate::rpc;
use crate::session::Session;

pub fn serve(mut session: Session) -> Result<()> {
    let stdin = io::stdin();
    let mut stdout = io::stdout();
    for line in stdin.lock().lines() {
        let line = line?;
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let Ok(request) = serde_json::from_str::<Value>(line) else {
            continue;
        };
        let id = request.get("id").cloned();
        let method = request
            .get("method")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_string();
        let params = request.get("params").cloned().unwrap_or_else(|| json!({}));
        if id.is_none() {
            // Notification, including notifications/initialized.
            continue;
        }
        let response = match method.as_str() {
            "initialize" => {
                let version = params
                    .get("protocolVersion")
                    .and_then(Value::as_str)
                    .unwrap_or("2025-06-18");
                json!({
                    "jsonrpc": "2.0",
                    "id": id,
                    "result": {
                        "protocolVersion": version,
                        "capabilities": {
                            "tools": {"listChanged": false},
                            "resources": {"subscribe": false, "listChanged": false},
                        },
                        "serverInfo": {
                            "name": "kinora",
                            "title": "Kinora",
                            "version": kinora_core::VERSION,
                        },
                        "instructions": "Kinora is a local-first genealogy workbench. Open a .kin project (or create one), then read and edit people, relationships, events, places, sources and research tasks. Mutations autosave to the open project path."
                    }
                })
            }
            "ping" => json!({"jsonrpc":"2.0","id":id,"result":{}}),
            "tools/list" => json!({"jsonrpc":"2.0","id":id,"result":{"tools":tools()}}),
            "tools/call" => {
                let name = params
                    .get("name")
                    .and_then(Value::as_str)
                    .unwrap_or_default();
                let args = params
                    .get("arguments")
                    .cloned()
                    .unwrap_or_else(|| json!({}));
                match call_tool(&mut session, name, &args) {
                    Ok(value) => json!({
                        "jsonrpc":"2.0",
                        "id":id,
                        "result": {
                            "content": [{"type":"text","text": serde_json::to_string_pretty(&value)?}],
                            "isError": false
                        }
                    }),
                    Err(error) => json!({
                        "jsonrpc":"2.0",
                        "id":id,
                        "result": {
                            "content": [{"type":"text","text": error.to_string()}],
                            "isError": true
                        }
                    }),
                }
            }
            "resources/list" => json!({
                "jsonrpc":"2.0",
                "id":id,
                "result":{"resources":[
                    {"uri":"kinora://project","name":"Open Kinora project","mimeType":"application/json","description":"The complete open project document as JSON."},
                    {"uri":"kinora://summary","name":"Project summary","mimeType":"application/json","description":"Counts, generations and completeness."}
                ]}
            }),
            "resources/read" => {
                let uri = params.get("uri").and_then(Value::as_str).unwrap_or("");
                let value = match uri {
                    "kinora://summary" => session.info(),
                    "kinora://project" => session
                        .project()
                        .and_then(|project| Ok(serde_json::to_value(project)?)),
                    other => Err(anyhow::anyhow!("unknown resource `{other}`")),
                };
                match value {
                    Ok(value) => json!({
                        "jsonrpc":"2.0",
                        "id":id,
                        "result":{"contents":[{"uri":uri,"mimeType":"application/json","text":serde_json::to_string_pretty(&value)?}]}
                    }),
                    Err(error) => {
                        json!({"jsonrpc":"2.0","id":id,"error":{"code":-32000,"message":error.to_string()}})
                    }
                }
            }
            "prompts/list" => json!({"jsonrpc":"2.0","id":id,"result":{"prompts":[]}}),
            "shutdown" => json!({"jsonrpc":"2.0","id":id,"result":null}),
            other => json!({
                "jsonrpc":"2.0",
                "id":id,
                "error":{"code":-32601,"message":format!("method `{other}` not found")}
            }),
        };
        writeln!(stdout, "{}", serde_json::to_string(&response)?)?;
        stdout.flush()?;
        if method == "shutdown" {
            break;
        }
    }
    Ok(())
}

fn call_tool(session: &mut Session, name: &str, args: &Value) -> Result<Value> {
    let (method, params) = match name {
        "kinora_open_project" => ("project.open", args.clone()),
        "kinora_create_project" => ("project.new", args.clone()),
        "kinora_save_project" => ("project.save", args.clone()),
        "kinora_project_info" => ("project.info", json!({})),
        "kinora_list_people" => ("person.list", args.clone()),
        "kinora_get_person" => ("person.get", args.clone()),
        "kinora_add_person" => ("person.add", args.clone()),
        "kinora_update_person" => ("person.update", args.clone()),
        "kinora_delete_person" => ("person.delete", args.clone()),
        "kinora_add_relationship" => ("relationship.add", args.clone()),
        "kinora_add_event" => ("event.add", args.clone()),
        "kinora_add_place" => ("place.add", args.clone()),
        "kinora_add_source" => ("source.add", args.clone()),
        "kinora_add_media" => ("media.add", args.clone()),
        "kinora_add_task" => ("task.add", args.clone()),
        "kinora_search" => ("search", args.clone()),
        "kinora_stats" => ("project.stats", json!({})),
        "kinora_validate" => ("project.validate", json!({})),
        "kinora_export_gedcom" => ("project.export_gedcom", args.clone()),
        "kinora_report" => ("report.get", args.clone()),
        other => anyhow::bail!("unknown Kinora tool `{other}`"),
    };
    rpc::dispatch(session, method, &params)
}

/// Tool descriptors for `kinora mcp --list-tools` and documentation.
pub fn tool_list() -> Vec<Value> {
    tools()
}

fn tools() -> Vec<Value> {
    vec![
        tool(
            "kinora_open_project",
            "Open a Kinora .kin or JSON project, or a GEDCOM file. Subsequent tools operate on it.",
            json!({"type":"object","properties":{"path":{"type":"string","description":"Absolute path to a .kin, .json, .ged or .gedcom file."}},"required":["path"]}),
        ),
        tool(
            "kinora_create_project",
            "Create a new project file. Optionally seed it with a sample tree.",
            json!({"type":"object","properties":{"path":{"type":"string"},"title":{"type":"string"},"sample":{"type":"boolean","default":false}},"required":["path"]}),
        ),
        tool(
            "kinora_save_project",
            "Save the open project, optionally to a new path.",
            json!({"type":"object","properties":{"path":{"type":"string"}}}),
        ),
        tool(
            "kinora_project_info",
            "Project metadata, counts, generations, completeness and home person.",
            json!({"type":"object","properties":{}}),
        ),
        tool(
            "kinora_list_people",
            "List people with ids, lifespans, places and relationship counts.",
            json!({"type":"object","properties":{"query":{"type":"string"},"limit":{"type":"integer","minimum":1,"maximum":500}}}),
        ),
        tool(
            "kinora_get_person",
            "Get a person by id or name, with parents, partners, children, siblings and tasks.",
            json!({"type":"object","properties":{"id":{"type":"string","description":"Person id (P12) or a name."}},"required":["id"]}),
        ),
        tool(
            "kinora_add_person",
            "Create a person, optionally with birth/death events, places, parents, partners and children.",
            json!({"type":"object","properties":{
                "given":{"type":"string"},"middle":{"type":"string"},"surname":{"type":"string"},
                "sex":{"type":"string","enum":["male","female","other","unknown"]},
                "birth":{"type":"string","description":"Free-form date, e.g. 12 Jan 1900 or about 1880."},
                "birth_place":{"type":"string"},"death":{"type":"string"},"death_place":{"type":"string"},
                "notes":{"type":"string"},"tags":{"type":"array","items":{"type":"string"}},
                "parents":{"type":"array","items":{"type":"string"}},
                "partners":{"type":"array","items":{"type":"string"}},
                "children":{"type":"array","items":{"type":"string"}}
            }}),
        ),
        tool(
            "kinora_update_person",
            "Update a person's primary name, sex, notes, tags, privacy or living status.",
            json!({"type":"object","properties":{
                "id":{"type":"string"},
                "name":{"type":"object","properties":{"given":{"type":"string"},"middle":{"type":"string"},"surname":{"type":"string"},"prefix":{"type":"string"},"suffix":{"type":"string"},"nickname":{"type":"string"}}},
                "sex":{"type":"string"},"notes":{"type":"string"},"private":{"type":"boolean"},"living":{"type":"boolean"},
                "tags":{"type":"array","items":{"type":"string"}}
            },"required":["id"]}),
        ),
        tool(
            "kinora_delete_person",
            "Delete a person and repair every family link.",
            json!({"type":"object","properties":{"id":{"type":"string"}},"required":["id"]}),
        ),
        tool(
            "kinora_add_relationship",
            "Add a parent-child, partner or child relationship. People can be ids or names.",
            json!({"type":"object","properties":{
                "kind":{"type":"string","enum":["parent_child","partner","child"]},
                "parent":{"type":"string"},"child":{"type":"string"},"a":{"type":"string"},"b":{"type":"string"},"person":{"type":"string"},"partner":{"type":"string"}
            },"required":["kind"]}),
        ),
        tool(
            "kinora_add_event",
            "Add an event or fact to a person or family.",
            json!({"type":"object","properties":{
                "owner":{"type":"string","description":"Person or family id/name."},
                "kind":{"type":"string","description":"birth, death, marriage, residence, occupation, census, …"},
                "date":{"type":"string"},"place":{"type":"string"},"description":{"type":"string"},
                "label":{"type":"string"},"source":{"type":"string"},"page":{"type":"string"}
            },"required":["owner","kind"]}),
        ),
        tool(
            "kinora_add_place",
            "Add a place to the gazetteer with optional coordinates.",
            json!({"type":"object","properties":{"name":{"type":"string"},"region":{"type":"string"},"country":{"type":"string"},"latitude":{"type":"number"},"longitude":{"type":"number"},"notes":{"type":"string"}},"required":["name"]}),
        ),
        tool(
            "kinora_add_source",
            "Add a source record (archive, book, census, website).",
            json!({"type":"object","properties":{"title":{"type":"string"},"author":{"type":"string"},"publication":{"type":"string"},"repository":{"type":"string"},"url":{"type":"string"},"notes":{"type":"string"},"person":{"type":"string"}},"required":["title"]}),
        ),
        tool(
            "kinora_add_media",
            "Link a local photo, document, audio or video file.",
            json!({"type":"object","properties":{"title":{"type":"string"},"path":{"type":"string"},"kind":{"type":"string","enum":["photo","document","audio","video","other"]},"caption":{"type":"string"},"tags":{"type":"array","items":{"type":"string"}},"people":{"type":"array","items":{"type":"string"}}},"required":["title"]}),
        ),
        tool(
            "kinora_add_task",
            "Add a research task or question.",
            json!({"type":"object","properties":{"title":{"type":"string"},"detail":{"type":"string"},"person":{"type":"string"},"status":{"type":"string","enum":["open","in_progress","blocked","done"]},"priority":{"type":"integer","minimum":1,"maximum":3},"due":{"type":"string"}},"required":["title"]}),
        ),
        tool(
            "kinora_search",
            "Search people, places, sources, media and research tasks.",
            json!({"type":"object","properties":{"query":{"type":"string"},"limit":{"type":"integer","minimum":1,"maximum":100}},"required":["query"]}),
        ),
        tool(
            "kinora_stats",
            "Tree statistics: counts, surnames, decades, places, completeness.",
            json!({"type":"object","properties":{}}),
        ),
        tool(
            "kinora_validate",
            "List data-quality findings, errors first.",
            json!({"type":"object","properties":{}}),
        ),
        tool(
            "kinora_export_gedcom",
            "Export the open project as GEDCOM 5.5.1 or 7.0.18 (default 7.0.18).",
            json!({"type":"object","properties":{"path":{"type":"string"},"version":{"type":"string","enum":["7.0.18","5.5.1"],"default":"7.0.18"}},"required":["path"]}),
        ),
        tool(
            "kinora_report",
            "Render a family group sheet, pedigree, descendant list, ahnentafel or statistics report.",
            json!({"type":"object","properties":{"kind":{"type":"string","enum":["family","pedigree","descendants","ahnentafel","statistics"]},"person":{"type":"string"},"format":{"type":"string","enum":["markdown","html"]}}}),
        ),
    ]
}

fn tool(name: &str, description: &str, input_schema: Value) -> Value {
    json!({
        "name": name,
        "description": description,
        "inputSchema": input_schema,
    })
}
