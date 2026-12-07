//! Kinora command line: project operations, GEDCOM, JSON-RPC and MCP.

mod mcp;
mod rpc;
mod session;

use std::path::{Path, PathBuf};

use anyhow::Result;
use clap::{CommandFactory, Parser, Subcommand};
use serde_json::{json, Value};

use crate::session::{load_project, save_project, Session};

#[derive(Parser)]
#[command(
    name = "kinora",
    version,
    about = "A local-first family tree workbench: CLI, JSON-RPC and MCP",
    long_about = "Kinora reads and writes portable .kin project files. Point it at a file with every command, or open one with `kinora rpc` / `kinora mcp` for an agent session."
)]
struct Cli {
    #[command(subcommand)]
    command: Option<Command>,
}

#[derive(Subcommand)]
enum Command {
    /// Create a new project
    New {
        path: PathBuf,
        #[arg(long)]
        title: Option<String>,
        /// Start with the Lindqvist sample tree
        #[arg(long)]
        sample: bool,
        #[arg(long)]
        force: bool,
    },
    /// Show project metadata and counts
    Info {
        path: PathBuf,
        #[arg(long)]
        json: bool,
    },
    /// List people
    List {
        path: PathBuf,
        #[arg(long)]
        query: Option<String>,
        #[arg(long, default_value_t = 50)]
        limit: usize,
        #[arg(long)]
        json: bool,
    },
    /// Show one person, their relationships and events
    Show {
        path: PathBuf,
        /// Person id (P12) or name
        person: String,
        #[arg(long)]
        json: bool,
    },
    /// Add a person
    AddPerson {
        path: PathBuf,
        #[arg(long)]
        given: Option<String>,
        #[arg(long)]
        middle: Option<String>,
        #[arg(long)]
        surname: Option<String>,
        #[arg(long, default_value = "unknown")]
        sex: String,
        #[arg(long)]
        birth: Option<String>,
        #[arg(long)]
        death: Option<String>,
        #[arg(long)]
        place: Option<String>,
        /// Parent id or name (repeatable)
        #[arg(long = "parent")]
        parents: Vec<String>,
        /// Partner id or name (repeatable)
        #[arg(long = "partner")]
        partners: Vec<String>,
        #[arg(long)]
        notes: Option<String>,
        #[arg(long)]
        json: bool,
    },
    /// Add a child to a person
    AddChild {
        path: PathBuf,
        #[arg(long)]
        parent: String,
        #[arg(long)]
        given: Option<String>,
        #[arg(long)]
        surname: Option<String>,
        #[arg(long, default_value = "unknown")]
        sex: String,
        #[arg(long)]
        birth: Option<String>,
        #[arg(long)]
        json: bool,
    },
    /// Add a partner to a person
    AddPartner {
        path: PathBuf,
        #[arg(long)]
        person: String,
        #[arg(long)]
        given: Option<String>,
        #[arg(long)]
        surname: Option<String>,
        #[arg(long, default_value = "unknown")]
        sex: String,
        #[arg(long)]
        json: bool,
    },
    /// Link an existing person as a parent of another
    AddParent {
        path: PathBuf,
        #[arg(long)]
        child: String,
        #[arg(long)]
        parent: String,
    },
    /// Search people, places, sources, media and tasks
    Search {
        path: PathBuf,
        query: String,
        #[arg(long, default_value_t = 25)]
        limit: usize,
        #[arg(long)]
        json: bool,
    },
    /// Tree statistics
    Stats {
        path: PathBuf,
        #[arg(long)]
        json: bool,
    },
    /// Data quality findings
    Validate {
        path: PathBuf,
        #[arg(long)]
        json: bool,
    },
    /// Import a GEDCOM file into a .kin project
    Import {
        input: PathBuf,
        output: PathBuf,
        #[arg(long)]
        force: bool,
    },
    /// Export a project as GEDCOM or JSON
    Export {
        path: PathBuf,
        output: PathBuf,
        #[arg(long, default_value = "auto")]
        format: String,
        #[arg(long, default_value = "7.0.18")]
        gedcom_version: String,
        #[arg(long)]
        force: bool,
    },
    /// Render a report
    Report {
        path: PathBuf,
        #[arg(long, default_value = "family")]
        kind: String,
        #[arg(long)]
        person: Option<String>,
        #[arg(long, default_value = "markdown")]
        format: String,
        #[arg(long)]
        output: Option<PathBuf>,
    },
    /// Newline-delimited JSON-RPC 2.0 over stdin/stdout
    Rpc {
        #[arg(long)]
        project: Option<PathBuf>,
    },
    /// Model Context Protocol server over stdin/stdout
    Mcp {
        #[arg(long)]
        project: Option<PathBuf>,
        /// Print the tool list and exit
        #[arg(long)]
        list_tools: bool,
    },
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    let Some(command) = cli.command else {
        Cli::command().print_help()?;
        println!();
        return Ok(());
    };
    match command {
        Command::New {
            path,
            title,
            sample,
            force,
        } => {
            guard_exists(&path, force)?;
            let project = if sample {
                kinora_core::demo::demo_project()
            } else {
                kinora_core::demo::starter_project(title.as_deref().unwrap_or("Untitled tree"))
            };
            save_project(&path, &project)?;
            println!(
                "Created {} · {} people · {} families",
                path.display(),
                project.people.len(),
                project.families.len()
            );
        }
        Command::Info { path, json } => {
            let project = load_project(&path)?;
            if json {
                print_json(&session::project_info(&project, Some(&path)))?;
            } else {
                print_info(&project, &path);
            }
        }
        Command::List {
            path,
            query,
            limit,
            json,
        } => {
            let session = Session::new(Some(path))?;
            let value = session.list_people(query.as_deref(), Some(limit))?;
            if json {
                print_json(&value)?;
            } else {
                print_people(&session, &value);
            }
        }
        Command::Show { path, person, json } => {
            let session = Session::new(Some(path))?;
            let value = session.get_person(&person)?;
            if json {
                print_json(&value)?;
            } else {
                print_person(&session, &value);
            }
        }
        Command::AddPerson {
            path,
            given,
            middle,
            surname,
            sex,
            birth,
            death,
            place,
            parents,
            partners,
            notes,
            json,
        } => {
            let mut session = Session::new(Some(path))?;
            let args = json!({
                "given": given, "middle": middle, "surname": surname, "sex": sex,
                "birth": birth, "death": death, "birth_place": place,
                "parents": parents, "partners": partners, "notes": notes,
            });
            let value = session.add_person(&args)?;
            print_added(&session, &value, json)?;
        }
        Command::AddChild {
            path,
            parent,
            given,
            surname,
            sex,
            birth,
            json,
        } => {
            let mut session = Session::new(Some(path.clone()))?;
            let args = json!({
                "given": given, "surname": surname, "sex": sex, "birth": birth,
                "parents": [parent],
            });
            let value = session.add_person(&args)?;
            print_added(&session, &value, json)?;
        }
        Command::AddPartner {
            path,
            person,
            given,
            surname,
            sex,
            json,
        } => {
            let mut session = Session::new(Some(path))?;
            let args = json!({
                "given": given, "surname": surname, "sex": sex,
                "partners": [person],
            });
            let value = session.add_person(&args)?;
            print_added(&session, &value, json)?;
        }
        Command::AddParent {
            path,
            child,
            parent,
        } => {
            let mut session = Session::new(Some(path))?;
            let args = json!({"kind":"parent_child","parent":parent,"child":child});
            let value = session.add_relationship(&args)?;
            print_json(&value)?;
        }
        Command::Search {
            path,
            query,
            limit,
            json,
        } => {
            let session = Session::new(Some(path))?;
            let value = session.search(&query, limit)?;
            if json {
                print_json(&value)?;
            } else if let Some(results) = value.get("results").and_then(Value::as_array) {
                if results.is_empty() {
                    println!("No matches for `{query}`.");
                }
                for hit in results {
                    println!(
                        "{:<8} {:<30} {}",
                        hit.get("kind").and_then(Value::as_str).unwrap_or(""),
                        hit.get("title").and_then(Value::as_str).unwrap_or(""),
                        hit.get("context").and_then(Value::as_str).unwrap_or(""),
                    );
                }
            }
        }
        Command::Stats { path, json } => {
            let project = load_project(&path)?;
            let stats = project.stats();
            if json {
                print_json(&serde_json::to_value(&stats)?)?;
            } else {
                print_stats(&project, &stats, &path);
            }
        }
        Command::Validate { path, json } => {
            let session = Session::new(Some(path))?;
            let value = session.validate()?;
            if json {
                print_json(&value)?;
            } else if let Some(issues) = value.get("issues").and_then(Value::as_array) {
                if issues.is_empty() {
                    println!("No issues found.");
                }
                for issue in issues {
                    println!(
                        "{:<8} {:<8} {}",
                        issue.get("severity").and_then(Value::as_str).unwrap_or(""),
                        issue.get("subject").and_then(Value::as_str).unwrap_or(""),
                        issue.get("message").and_then(Value::as_str).unwrap_or(""),
                    );
                }
            }
        }
        Command::Import {
            input,
            output,
            force,
        } => {
            guard_exists(&output, force)?;
            let project = load_project(&input)?;
            save_project(&output, &project)?;
            println!(
                "Imported {} people into {}",
                project.people.len(),
                output.display()
            );
        }
        Command::Export {
            path,
            output,
            format,
            gedcom_version,
            force,
        } => {
            guard_exists(&output, force)?;
            let project = load_project(&path)?;
            let format = if format == "auto" {
                if output
                    .extension()
                    .map(|e| e.eq_ignore_ascii_case("ged") || e.eq_ignore_ascii_case("gedcom"))
                    .unwrap_or(false)
                {
                    "gedcom"
                } else {
                    "json"
                }
            } else {
                format.as_str()
            };
            if let Some(parent) = output.parent() {
                if !parent.as_os_str().is_empty() {
                    std::fs::create_dir_all(parent)?;
                }
            }
            match format {
                "gedcom" | "ged" => {
                    let version = kinora_gedcom::GedcomVersion::parse(&gedcom_version);
                    std::fs::write(&output, kinora_gedcom::to_gedcom(&project, version))?;
                }
                "json" | "kin" => save_project(&output, &project)?,
                other => anyhow::bail!("unknown export format `{other}`"),
            }
            println!("Exported to {}", output.display());
        }
        Command::Report {
            path,
            kind,
            person,
            format,
            output,
        } => {
            let session = Session::new(Some(path))?;
            let value = session.report(&kind, person.as_deref(), &format)?;
            let content = value
                .get("content")
                .and_then(Value::as_str)
                .unwrap_or_default();
            if let Some(output) = output {
                if let Some(parent) = output.parent() {
                    if !parent.as_os_str().is_empty() {
                        std::fs::create_dir_all(parent)?;
                    }
                }
                std::fs::write(&output, content)?;
                println!("Wrote {}", output.display());
            } else {
                print!("{content}");
            }
        }
        Command::Rpc { project } => {
            let session = Session::new(project)?;
            rpc::serve(session)?;
        }
        Command::Mcp {
            project,
            list_tools,
        } => {
            if list_tools {
                for tool in mcp_tools_json() {
                    println!(
                        "{} — {}",
                        tool.get("name").and_then(Value::as_str).unwrap_or(""),
                        tool.get("description")
                            .and_then(Value::as_str)
                            .unwrap_or("")
                    );
                }
                return Ok(());
            }
            let session = Session::new(project)?;
            mcp::serve(session)?;
        }
    }
    Ok(())
}

fn guard_exists(path: &Path, force: bool) -> Result<()> {
    if path.exists() && !force {
        anyhow::bail!(
            "{} already exists; pass --force to overwrite",
            path.display()
        );
    }
    Ok(())
}

fn print_json(value: &Value) -> Result<()> {
    println!("{}", serde_json::to_string_pretty(value)?);
    Ok(())
}

fn print_info(project: &kinora_core::Project, path: &Path) {
    println!("{}", project.meta.title);
    if !project.meta.subtitle.is_empty() {
        println!("{}", project.meta.subtitle);
    }
    println!("{}", path.display());
    println!(
        "{} people · {} families · {} places · {} sources · {} media",
        project.people.len(),
        project.families.len(),
        project.places.len(),
        project.sources.len(),
        project.media.len()
    );
    let stats = project.stats();
    println!(
        "{} generations · {}% complete · {} open research tasks",
        stats.generations,
        stats.completeness,
        project.open_tasks()
    );
    if let Some(home) = project.home_person() {
        println!("Home person: {} ({})", home.display_name(), home.id);
    }
    let (min, max) = project.date_range();
    if let (Some(min), Some(max)) = (min, max) {
        println!("Recorded dates: {min}–{max}");
    }
}

fn print_people(session: &Session, value: &Value) {
    let Some(people) = value.get("people").and_then(Value::as_array) else {
        return;
    };
    println!("{:<6} {:<32} {:<12} {:<4}", "ID", "NAME", "LIFESPAN", "SEX");
    for person in people {
        let id = person.get("id").and_then(Value::as_str).unwrap_or("");
        let name = person.get("name").and_then(Value::as_str).unwrap_or("");
        let life = person.get("lifespan").and_then(Value::as_str).unwrap_or("");
        let sex = person.get("sex").and_then(Value::as_str).unwrap_or("");
        let tags = person
            .get("tags")
            .and_then(Value::as_array)
            .map(|t| {
                t.iter()
                    .filter_map(Value::as_str)
                    .collect::<Vec<_>>()
                    .join(", ")
            })
            .unwrap_or_default();
        let suffix = if tags.is_empty() {
            String::new()
        } else {
            format!("  [{tags}]")
        };
        println!("{id:<6} {name:<32} {life:<12} {sex:<4}{suffix}");
    }
    let _ = session;
    println!("{} people", people.len());
}

fn print_person(session: &Session, value: &Value) {
    let Some(person) = value.get("person") else {
        return;
    };
    let name = person.get("name").and_then(Value::as_str).unwrap_or("");
    let _ = name;
    let display = person
        .get("names")
        .and_then(Value::as_array)
        .and_then(|n| n.first())
        .map(|n| {
            [
                n.get("given").and_then(Value::as_str).unwrap_or(""),
                n.get("surname").and_then(Value::as_str).unwrap_or(""),
            ]
            .into_iter()
            .filter(|s| !s.is_empty())
            .collect::<Vec<_>>()
            .join(" ")
        })
        .unwrap_or_default();
    let id = person.get("id").and_then(Value::as_str).unwrap_or("");
    println!("{display} ({id})");
    println!(
        "Sex: {}   Living: {}",
        person.get("sex").and_then(Value::as_str).unwrap_or(""),
        person
            .get("living")
            .and_then(Value::as_bool)
            .unwrap_or(false)
    );
    for event in person
        .get("events")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
    {
        let kind = event.get("kind").and_then(Value::as_str).unwrap_or("");
        let date = event
            .get("date")
            .and_then(|d| d.get("text"))
            .and_then(Value::as_str)
            .unwrap_or("");
        let place = event.get("place").and_then(Value::as_str).unwrap_or("");
        println!("  {kind:<16} {date:<20} {place}");
    }
    let project = session.project().ok();
    if let Some(project) = project {
        for (label, key) in [
            ("Parents", "parents"),
            ("Partners", "partners"),
            ("Children", "children"),
            ("Siblings", "siblings"),
        ] {
            if let Some(ids) = value.get(key).and_then(Value::as_array) {
                if !ids.is_empty() {
                    let names = ids
                        .iter()
                        .filter_map(Value::as_str)
                        .filter_map(|id| {
                            project
                                .person(id)
                                .map(|p| format!("{} ({})", p.display_name(), p.id))
                        })
                        .collect::<Vec<_>>()
                        .join(", ");
                    println!("{label}: {names}");
                }
            }
        }
    }
    if let Some(notes) = person.get("notes").and_then(Value::as_str) {
        if !notes.trim().is_empty() {
            println!("\n{}", notes.trim());
        }
    }
}

fn print_added(session: &Session, value: &Value, json: bool) -> Result<()> {
    if json {
        return print_json(value);
    }
    let id = value.get("id").and_then(Value::as_str).unwrap_or("");
    let name = session
        .project()
        .ok()
        .and_then(|p| p.person(id).map(|p| p.display_name()))
        .unwrap_or_default();
    println!("Added {name} ({id})");
    Ok(())
}

fn print_stats(project: &kinora_core::Project, stats: &kinora_core::ProjectStats, path: &Path) {
    println!("{}", project.meta.title);
    println!("{}", path.display());
    println!();
    println!("People          {}", stats.people);
    println!("Families        {}", stats.families);
    println!("Generations     {}", stats.generations);
    println!("Living          {}", stats.living);
    println!("Deceased        {}", stats.deceased);
    println!("Private         {}", stats.private);
    println!("Places          {}", stats.places);
    println!("Sources         {}", stats.sources);
    println!("Media           {}", stats.media);
    println!("Open tasks      {}", stats.open_tasks);
    println!("Completeness    {}%", stats.completeness);
    if let Some(avg) = stats.average_lifespan {
        println!("Avg. lifespan   {avg:.1} years");
    }
    if let (Some(a), Some(b)) = (stats.earliest_birth, stats.latest_birth) {
        println!("Birth span      {a}–{b}");
    }
    if !stats.surnames.is_empty() {
        println!("\nSurnames:");
        for surname in stats.surnames.iter().take(10) {
            println!("  {:<24} {}", surname.key, surname.count);
        }
    }
    if !stats.countries.is_empty() {
        println!("\nCountries:");
        for country in stats.countries.iter().take(10) {
            println!("  {:<24} {}", country.key, country.count);
        }
    }
}

fn mcp_tools_json() -> Vec<Value> {
    mcp::tool_list()
}
