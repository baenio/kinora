//! Newline-delimited JSON-RPC 2.0 control channel on stdio.

use std::io::{self, BufRead, Write};
use std::path::Path;

use anyhow::Result;
use serde_json::{json, Value};

use crate::session::{self, Session};

pub fn serve(mut session: Session) -> Result<()> {
    let stdin = io::stdin();
    let mut stdout = io::stdout();
    for line in stdin.lock().lines() {
        let line = line?;
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let request: Value = match serde_json::from_str(line) {
            Ok(value) => value,
            Err(error) => {
                let response = json!({
                    "jsonrpc": "2.0",
                    "id": null,
                    "error": {"code": -32700, "message": format!("parse error: {error}")}
                });
                writeln!(stdout, "{}", serde_json::to_string(&response)?)?;
                stdout.flush()?;
                continue;
            }
        };
        let id = request.get("id").cloned();
        let method = request
            .get("method")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_string();
        let params = request.get("params").cloned().unwrap_or_else(|| json!({}));
        let response = match dispatch(&mut session, &method, &params) {
            Ok(result) => json!({"jsonrpc": "2.0", "id": id, "result": result}),
            Err(error) => json!({
                "jsonrpc": "2.0",
                "id": id,
                "error": {"code": -32000, "message": error.to_string()}
            }),
        };
        if id.is_some() {
            writeln!(stdout, "{}", serde_json::to_string(&response)?)?;
            stdout.flush()?;
        }
        if method == "shutdown" || method == "exit" {
            break;
        }
    }
    Ok(())
}

pub fn dispatch(session: &mut Session, method: &str, params: &Value) -> Result<Value> {
    match method {
        "ping" => Ok(json!({"pong": true, "time": kinora_core::now_iso()})),
        "shutdown" | "exit" => Ok(json!({"bye": true})),
        "project.open" => {
            let path = required(params, "path")?;
            session.open(Path::new(&path))
        }
        "project.new" => {
            let path = required(params, "path")?;
            let title = params
                .get("title")
                .and_then(Value::as_str)
                .unwrap_or("Untitled tree");
            let sample = params
                .get("sample")
                .and_then(Value::as_bool)
                .unwrap_or(false);
            let project = if sample {
                kinora_core::demo::demo_project()
            } else {
                kinora_core::demo::starter_project(title)
            };
            session::save_project(Path::new(&path), &project)?;
            session.open(Path::new(&path))
        }
        "project.save" => {
            let path = params.get("path").and_then(Value::as_str);
            session.save(path.map(Path::new))
        }
        "project.info" => session.info(),
        "project.stats" => session.stats(),
        "project.validate" => session.validate(),
        "project.import_gedcom" => {
            let (text, path) = if let Some(text) = params.get("text").and_then(Value::as_str) {
                (text.to_string(), None)
            } else {
                let path = required(params, "path")?;
                (std::fs::read_to_string(&path)?, Some(path))
            };
            let output = params.get("output").and_then(Value::as_str);
            let result = session.open_gedcom_text(&text, path.as_deref().map(Path::new))?;
            if let Some(output) = output {
                session.save(Some(Path::new(output)))?;
            }
            Ok(result)
        }
        "project.export_gedcom" => {
            let path = required(params, "path")?;
            let project = session.project()?;
            let version = params
                .get("version")
                .and_then(Value::as_str)
                .map(kinora_gedcom::GedcomVersion::parse)
                .unwrap_or_default();
            let gedcom = kinora_gedcom::to_gedcom(project, version);
            if let Some(parent) = Path::new(&path).parent() {
                std::fs::create_dir_all(parent)?;
            }
            std::fs::write(&path, &gedcom)?;
            Ok(json!({"exported": path, "bytes": gedcom.len()}))
        }
        "person.list" => {
            let query = params.get("query").and_then(Value::as_str);
            let limit = params
                .get("limit")
                .and_then(Value::as_u64)
                .map(|v| v as usize);
            session.list_people(query, limit)
        }
        "person.get" => {
            let key = required(params, "id")?;
            session.get_person(&key)
        }
        "person.add" => session.add_person(params),
        "person.update" => session.update_person(params),
        "person.delete" => {
            let id = required(params, "id")?;
            session.delete_person(&id)
        }
        "relationship.add" => session.add_relationship(params),
        "event.add" => session.add_event(params),
        "place.add" => session.add_place(params),
        "source.add" => session.add_source(params),
        "media.add" => session.add_media(params),
        "task.add" => session.add_task(params),
        "search" => {
            let query = required(params, "query")?;
            let limit = params.get("limit").and_then(Value::as_u64).unwrap_or(25) as usize;
            session.search(&query, limit)
        }
        "report.get" => {
            let kind = params
                .get("kind")
                .and_then(Value::as_str)
                .unwrap_or("family");
            let person = params.get("person").and_then(Value::as_str);
            let format = params
                .get("format")
                .and_then(Value::as_str)
                .unwrap_or("markdown");
            session.report(kind, person, format)
        }
        other => anyhow::bail!("unknown method `{other}`"),
    }
}

fn required(params: &Value, key: &str) -> Result<String> {
    params
        .get(key)
        .and_then(Value::as_str)
        .map(str::to_string)
        .ok_or_else(|| anyhow::anyhow!("missing required parameter `{key}`"))
}
