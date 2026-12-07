# The `.kin` project format

A Kinora project is one UTF-8 JSON document. The format identifier is `kinora/1`.
The extension `.kin` is conventional; `.json` is also accepted.

The format is designed to be:

- **portable** — one file, no external database;
- **readable** — pretty-printed JSON with stable, short IDs;
- **forgiving** — unknown fields are ignored, missing optional fields have defaults;
- **agent-friendly** — plain objects and arrays, no binary blobs.

## Top level

```json
{
  "format": "kinora/1",
  "app": "0.1.1",
  "meta": {},
  "people": {},
  "families": {},
  "places": {},
  "sources": {},
  "media": {},
  "research": [],
  "settings": {}
}
```

| Field | Type | Notes |
|---|---|---|
| `format` | string | Always `kinora/1` |
| `app` | string | Version that last wrote the file |
| `meta` | object | Project metadata |
| `people` | object | Map of person id → person |
| `families` | object | Map of family id → family |
| `places` | object | Map of place id → place |
| `sources` | object | Map of source id → source |
| `media` | object | Map of media id → media |
| `research` | array | Research tasks |
| `settings` | object | View and privacy preferences |

Maps are keyed by the record's id, and the id is also stored inside the record.

## Identifiers

IDs are sequential strings with a type prefix:

| Prefix | Entity | Example |
|---|---|---|
| `P` | person | `P12` |
| `F` | family/union | `F3` |
| `E` | event | `E7` |
| `L` | place | `L2` |
| `S` | source | `S4` |
| `M` | media | `M9` |
| `T` | research task | `T1` |

IDs are stable once assigned. They are valid GEDCOM cross-reference identifiers:
ASCII letters and digits only. The editor and CLI never renumber records.

## Person

```json
{
  "id": "P8",
  "names": [
    {
      "prefix": "",
      "given": "Erik",
      "middle": "",
      "surname": "Lindqvist",
      "suffix": "",
      "nickname": "",
      "note": ""
    }
  ],
  "sex": "male",
  "events": [],
  "notes": "",
  "media": ["M1"],
  "tags": ["Architect"],
  "living": false,
  "private": false,
  "famc": ["F2"],
  "fams": ["F4"],
  "citations": [],
  "created": "2026-12-07T14:03:11",
  "modified": "2026-12-07T14:03:11"
}
```

- `names` — the first name is primary; additional names are alternate/married names.
- `sex` — `male`, `female`, `other`, `unknown`.
- `living` — `null` means “infer from dates”; `true`/`false` overrides.
- `famc` — families in which this person is a child (allows adoptive and step parents).
- `fams` — families in which this person is a partner.

## Family

```json
{
  "id": "F4",
  "partners": ["P8", "P9"],
  "children": ["P12", "P13"],
  "events": [],
  "notes": "",
  "private": false,
  "citations": []
}
```

A family can have one partner (single parent), two partners, or only children.
Partners are not limited to two in the data model, but the UI creates unions with up
to two people.

## Event

```json
{
  "id": "E12",
  "kind": "birth",
  "other_label": "",
  "date": {
    "qualifier": "exact",
    "year": 1905,
    "month": 5,
    "day": 30,
    "end_year": null,
    "end_month": null,
    "end_day": null,
    "text": "30 May 1905"
  },
  "place": "L1",
  "description": "",
  "citations": [],
  "media": [],
  "confidence": "normal",
  "private": false
}
```

Event kinds: `birth`, `death`, `burial`, `cremation`, `baptism`, `christening`,
`marriage`, `divorce`, `engagement`, `residence`, `occupation`, `education`,
`military`, `immigration`, `emigration`, `census`, `confirmation`, `graduation`,
`retirement`, `will`, `probate`, `award`, `religion`, `nationality`, `other`.

Custom facts use `kind: "other"` and a human label in `other_label`.

Confidence: `normal`, `high`, `low`, `disputed`.

## Dates

Dates keep the original text and the parsed parts:

- `qualifier`: `exact`, `about`, `before`, `after`, `between`, `estimated`,
  `calculated`, `unknown`.
- `year`/`month`/`day` are optional; a date may be year-only.
- `end_*` is used for `between`.
- `text` is preserved verbatim, even when parsing fails.

Example: `"text": "abt. 1880"` → `qualifier: "about", year: 1880`.
Example: `"text": "sometime after the war"` → `qualifier: "unknown", year: null`.

## Place

```json
{
  "id": "L1",
  "name": "Chicago",
  "region": "Illinois",
  "country": "USA",
  "latitude": 41.8781,
  "longitude": -87.6298,
  "notes": ""
}
```

`display()` joins name, region and country. Places are created automatically from
`PLAC` values and event editors, and can be edited in the Places view.

## Source and citation

```json
{
  "id": "S3",
  "title": "1910 United States Federal Census",
  "author": "United States Census Bureau",
  "publication": "",
  "repository": "National Archives",
  "url": "https://www.archives.gov/research/census",
  "notes": "",
  "person": null
}
```

Citation:

```json
{
  "source": "S3",
  "page": "sheet 4B",
  "quality": "high",
  "note": ""
}
```

Citations can live on a person (person-level evidence) or on an event.

## Media

```json
{
  "id": "M2",
  "title": "SS Thingvalla manifest",
  "path": "media/1893-manifest.jpg",
  "mime": "image/jpeg",
  "kind": "document",
  "caption": "Arrival 12 April 1893.",
  "date": {},
  "people": ["P1", "P2"],
  "tags": ["immigration"]
}
```

Paths can be absolute, relative to the project, or URLs. Kinora does not upload or copy
the file; it stores the reference. `kind`: `photo`, `document`, `audio`, `video`,
`other`.

## Research task

```json
{
  "id": "T1",
  "title": "Locate Elias's departure record",
  "detail": "Find the Gothenburg emigration book.",
  "person": "P1",
  "status": "in_progress",
  "priority": 1,
  "due": "2027-Q1",
  "created": "2026-12-07T14:03:11"
}
```

Status: `open`, `in_progress`, `done`, `blocked`. Priority: 1 (high) to 3 (low).

## Settings

```json
{
  "theme": "system",
  "palette": "forest",
  "density": "comfortable",
  "chart_depth": 4,
  "show_birth_years": true,
  "privacy_mode": false,
  "default_view": "home",
  "font_scale": 1.0
}
```

`theme`: `system`, `light`, `dark`. `palette`: `forest`, `parchment`, `slate`,
`ocean`, `plum`. `density`: `compact`, `comfortable`, `spacious`.

## Meta

```json
{
  "title": "The Lindqvist Family",
  "subtitle": "Gothenburg → Chicago, 1851–present",
  "description": "",
  "author": "",
  "created": "2026-12-07T14:03:11",
  "modified": "2026-12-07T14:03:11",
  "home_person": "P8",
  "imported_from": "GEDCOM 5.5.1"
}
```

## Compatibility

- Unknown fields are ignored by serde, so files written by newer minor versions remain
  readable.
- The `format` marker is written on every save. A future incompatible format will use
  a new marker and a migration entry point.
- Existing `.json` documents without a marker are accepted and normalised on save.
- The browser build stores the same document in local storage under `kinora.autosave`.

## GEDCOM mapping

Kinora reads GEDCOM 5.5.1 and 7.0.18 and picks the version from `HEAD.GEDC.VERS`.
Export defaults to 7.0.18; the 5.5.1 writer is selected explicitly. Notes are
written inline in 5.5.1 and as shared `SNOTE` records in 7.0.18.

| Kinora | GEDCOM |
|---|---|
| Person | `INDI` |
| Family | `FAM` |
| Event | `BIRT`, `DEAT`, `MARR`, … |
| Place | `PLAC` (inline; imported into the gazetteer) |
| Source | `SOUR` record |
| Citation | `SOUR` + `PAGE` + `QUAY` |
| Media | `OBJE` record |
| Note | `NOTE` with `CONT`/`CONC` |
| Tags | `_KINORA_TAG` |
| Privacy | `_KINORA_PRIVATE` |
| Living | `_KINORA_LIVING` |
| Home person | `_KINORA_HOME` in `HEAD` |
| Media kind | `_KINORA_KIND` |

The exporter is deterministic: people, families, sources and media are sorted by
numeric id, and line wrapping uses `CONT`/`CONC`.
