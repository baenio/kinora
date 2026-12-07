# Agent interfaces

Kinora has three ways to drive a project without the GUI. All of them operate on the
same `Session` and the same `.kin` document.

- **CLI** — human-friendly commands with `--json` output where useful.
- **JSON-RPC** — one JSON object per stdin line, one response per stdout line.
- **MCP** — Model Context Protocol over stdio, for AI agents.

A project is opened once per process. Mutations autosave to the open path when one is
known. Set `--project` on `rpc`/`mcp`, or call `project.open`/`kinora_open_project`.

## CLI

```
kinora new <path> [--title T] [--sample] [--force]
kinora info <path> [--json]
kinora list <path> [--query Q] [--limit N] [--json]
kinora show <path> <person-id-or-name> [--json]
kinora add-person <path> [--given G] [--middle M] [--surname S]
                    [--sex male|female|other|unknown]
                    [--birth DATE] [--death DATE] [--place PLACE]
                    [--parent ID]... [--partner ID]... [--notes TEXT] [--json]
kinora add-child <path> --parent ID [--given G] [--surname S] [--sex S] [--birth DATE]
kinora add-partner <path> --person ID [--given G] [--surname S] [--sex S]
kinora add-parent <path> --child ID --parent ID
kinora search <path> <query> [--limit N] [--json]
kinora stats <path> [--json]
kinora validate <path> [--json]
kinora import <gedcom> <output.kin> [--force]
kinora export <path> <output> [--format auto|gedcom|json]
                     [--gedcom-version 7.0.18|5.5.1] [--force]
kinora report <path> [--kind family|pedigree|descendants|ahnentafel|statistics]
                     [--person ID] [--format markdown|html] [--output FILE]
kinora rpc [--project PATH]
kinora mcp [--project PATH] [--list-tools]
```

People can be referenced by id (`P12`) or by name. Ambiguous names are rejected with
the list of matching IDs.

## JSON-RPC

Transport: newline-delimited JSON-RPC 2.0 on stdin/stdout. Requests may have any `id`.
Notifications (no `id`) are executed without a response. Errors use standard JSON-RPC
error objects with code `-32000` for application errors.

Example:

```json
{"jsonrpc":"2.0","id":1,"method":"project.open","params":{"path":"/tmp/tree.kin"}}
{"jsonrpc":"2.0","id":2,"method":"person.add","params":{"given":"Grace","surname":"Hopper","sex":"female","parents":["P39"]}}
{"jsonrpc":"2.0","id":3,"method":"person.get","params":{"id":"P40"}}
```

### Methods

| Method | Params | Result |
|---|---|---|
| `ping` | — | `{pong, time}` |
| `shutdown` / `exit` | — | `{bye}` (then the process exits) |
| `project.open` | `path` | project info |
| `project.new` | `path`, `title?`, `sample?` | project info |
| `project.save` | `path?` | `{saved, people}` |
| `project.info` | — | metadata, counts, generations, completeness |
| `project.stats` | — | full statistics object |
| `project.validate` | — | `{issues:[{severity,subject,type,message}]}` |
| `project.import_gedcom` | `path` or `text`, `output?` | project info |
| `project.export_gedcom` | `path`, `version?` (`7.0.18` default or `5.5.1`) | `{exported, bytes, version}` |
| `person.list` | `query?`, `limit?` | `{count, people}` |
| `person.get` | `id` | person, parents, partners, children, siblings, tasks |
| `person.add` | see below | `{id, person}` |
| `person.update` | `id`, `name?`, `sex?`, `notes?`, `tags?`, `private?`, `living?` | `{updated, person}` |
| `person.delete` | `id` | `{deleted, found}` |
| `relationship.add` | `kind`, `parent`+`child`, or `a`+`b` | `{family, …}` |
| `event.add` | `owner`, `kind`, `date?`, `place?`, `description?`, `label?`, `source?`, `page?` | `{id, owner}` |
| `place.add` | `name`, `region?`, `country?`, `latitude?`, `longitude?`, `notes?` | `{id}` |
| `source.add` | `title`, `author?`, `publication?`, `repository?`, `url?`, `notes?`, `person?` | `{id}` |
| `media.add` | `title`, `path?`, `kind?`, `caption?`, `tags?`, `people?` | `{id}` |
| `task.add` | `title`, `detail?`, `person?`, `status?`, `priority?`, `due?` | `{id}` |
| `search` | `query`, `limit?` | `{query, results}` |
| `report.get` | `kind?`, `person?`, `format?` | `{format, content}` |

`person.add` accepts:

```json
{
  "given": "Grace", "middle": "", "surname": "Hopper",
  "sex": "female",
  "birth": "9 Dec 1906", "birth_place": "New York, New York, USA",
  "death": "1 Jan 1992", "death_place": "Arlington, Virginia, USA",
  "notes": "…", "tags": ["Navy"], "private": false, "living": false,
  "parents": ["P39"], "partners": ["P41"], "children": ["P42"]
}
```

Dates are free-form and are parsed into structured parts: `12 Jan 1900`,
`about 1880`, `before 1920`, `between 1900 and 1910`, `1900-01-12`, `12.01.1900`.

Relationship kinds: `parent_child` (or `parent`), `partner` (or `spouse`), `child`.
For partners use `{"kind":"partner","a":"P1","b":"P2"}`. For parent/child use
`{"kind":"parent_child","parent":"P1","child":"P2"}`.

## MCP

Start the server with `kinora mcp --project path.kin`. The server implements the
standard lifecycle (`initialize`, `notifications/initialized`, `ping`), `tools/list`,
`tools/call`, `resources/list`, `resources/read` and `prompts/list`.

`kinora mcp --list-tools` prints the names and descriptions without starting stdio.

### Tools

| Tool | Purpose |
|---|---|
| `kinora_open_project` | Open a `.kin`, `.json`, `.ged` or `.gedcom` file |
| `kinora_create_project` | Create a new project, optionally with the sample tree |
| `kinora_save_project` | Save, optionally to a new path |
| `kinora_project_info` | Metadata, counts and completeness |
| `kinora_list_people` | List people with ids and relationship counts |
| `kinora_get_person` | Full person with parents, partners, children, siblings, tasks |
| `kinora_add_person` | Create a person with dates, places and relationships |
| `kinora_update_person` | Update name, sex, notes, tags, privacy, living |
| `kinora_delete_person` | Delete and repair family links |
| `kinora_add_relationship` | Parent/child, partner or child links |
| `kinora_add_event` | Add an event/fact to a person or family |
| `kinora_add_place` | Gazetteer entry with coordinates |
| `kinora_add_source` | Source record |
| `kinora_add_media` | Local media reference |
| `kinora_add_task` | Research task |
| `kinora_search` | Full-text search |
| `kinora_stats` | Statistics |
| `kinora_validate` | Data-quality findings |
| `kinora_export_gedcom` | GEDCOM 5.5.1 or 7.0.18 export |
| `kinora_report` | Markdown or HTML report |

Every tool takes a single object argument matching its JSON schema (returned by
`tools/list`). Errors are returned as MCP tool results with `isError: true` and a
readable text message, not as transport errors.

### Resources

- `kinora://project` — the complete open project document.
- `kinora://summary` — counts, generations and completeness.

## Errors and safety

- File writes are explicit or autosave-driven; the MCP/CLI never silently overwrite a
  different project.
- `new` and `export` refuse to overwrite an existing file unless `--force` is given.
- Person resolution rejects ambiguous names instead of guessing.
- `project.validate` reports missing people, self-ancestry, impossible dates, duplicate
  partners and likely duplicates.
