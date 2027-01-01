# BundID directory / BundID-Verzeichnis

An **unofficial**, bilingual (German / English) web app that helps people use German government services online. It lists
online services and portals where you can log in with **BundID**, grouped by what a citizen wants to get done: family,
work, studying, housing, cars, documents, business, and "my city / my state".

It is a [Nyx](https://github.com/baeumann/nyx) app written in Rust: one small crate, server-rendered HTML, no
JavaScript, no tracker, and the data compiled into the program, so the result is **one file** that needs no data folder.

> Deutsche Fassung: [weiter unten](#deutsch).

## What it is, and what it is not

- **It is not complete, and cannot be.** The Federal Ministry of the Interior named more than 1,600 connected services
  and portals in 2024 and does not publish a full list. This directory has **34 entries (26 from official sources, 8 from
  secondary sources)**, each with a link to its source and the date it was checked (2026-12-23).
  The official place to search is [verwaltung.bund.de](https://verwaltung.bund.de).
- **It is not official.** It is not run by the federal government, a state or any authority. The page says so on every
  screen ("Unofficial"), uses its own colours, and never uses government logos.
- **Not included** because the BundID connection could not be verified: DRV customer portal, digital pension overview,
  the Bremen portal (connection "postponed"), the Schleswig-Holstein portal, hochschulstart.de.
- **Not researched:** BAMF, Federal Foreign Office, customs, Federal Central Tax Office, military service, immigration
  offices, and all cities and districts except the seven listed (Köln, Bonn, Essen, Neuss, München, Landkreis München,
  Nürnberg) plus Schwerin.
- Entries marked *secondary* come from a source that is not the operator's own page (for example a news report or a
  third-party page). Check them on the operator's site before relying on them.
- The home page URL of one portal (`https://www.service-bw.de/`) was added from general knowledge and not from a page
  that was fetched during research. Its source link is the state ministry's press release about the BundID login, which is a fetched page.

Contributions that add verified entries are the best way to improve this. See "Add an entry".

## Run it

You need a current stable Rust toolchain (`rustup`). Nothing else.

    cargo run --release                               # http://127.0.0.1:8000

Settings are environment variables (the ones every Nyx app understands):

| Variable | Meaning | Default |
|---|---|---|
| `NYX_HOST` | Address to listen on (`0.0.0.0` only if clients connect to the program directly) | `127.0.0.1` |
| `NYX_PORT` | Port | `8000` |
| `NYX_TLS_CERT`, `NYX_TLS_KEY` | Certificate and private key (set both) to serve https directly | unset |
| `NYX_COOKIE_SECURE` | `true` marks the two cookies `Secure` when a proxy does the TLS | `false` |

Behind a reverse proxy that does TLS, leave the TLS variables unset and set `NYX_COOKIE_SECURE=true`.

    NYX_PORT=8080 cargo run --release
    cargo build --release                             # target/release/bundid-verzeichnis is the finished program

### Where Nyx comes from

Nyx is a Rust framework and is **not on crates.io**: `Cargo.toml` takes it from its Git repository at a release tag
(`nyx = { package = "nyx-rust", git = "https://github.com/baeumann/nyx", tag = "v3.3.1" }`), and `Cargo.lock` pins
the exact commit. To move to a newer Nyx, change the tag and run `cargo update -p nyx-rust`, then `cargo test`.
While the Nyx repository is private, Cargo needs a login, for example a Git credential helper with a token, or
`CARGO_NET_GIT_FETCH_WITH_CLI=true` with a configured Git credential; in GitHub Actions add the repository secret
`NYX_TOKEN` (a token that can read the Nyx repository), the workflows use it when it exists.

## What is in the app

| Address | What |
|---|---|
| `/` | Search, 7 life situations, "my city, my state", the BundID call to action, popular services |
| `/thema/<topic>` | One life situation: three generic steps, the services, local portals (pick your state), tips with source |
| `/land`, `/land/<code>` | All 16 states, and what exists in one state |
| `/start` | How to get a BundID in five steps, trust levels, safety note |
| `/verzeichnis` | Search and filters (area, level, state, usage), paging |
| `/staedte`, `/staedte/<id>` | City ranking by confirmed BundID coverage, and the ten checks of one city with the evidence |
| `/entry/<id>` | One entry with source and check date |
| `/about` | Method, limits, privacy |
| `/api/services`, `/api/services/<id>`, `/api/lifeevents`, `/api/cities`, `/api/meta` | JSON, open CORS |
| `/health`, `/metrics` | Health and runtime metrics from Nyx |

Language: `?language=de` or `?language=en` (kept in a cookie), otherwise the browser's `Accept-Language`, otherwise German.
State: `?land=HH` (kept in a cookie), `?land=-` clears it. These are the only two cookies.

JSON API example:

    curl 'http://127.0.0.1:8000/api/services?region=HH&level=state'
    curl 'http://127.0.0.1:8000/api/services?search=wohngeld'

Filters: `search` (all words must match, German or English), `category`, `level` (`federal`, `state`, `municipal`),
`region` (`DE` or a state code), `usage` (`login`, `mailbox`).

## City ratings

`/staedte` ranks cities by how many of **ten everyday services** we could confirm as "online, and the login accepts
BundID": register or change residence, residence certificate, housing benefit, vehicle registration, day-care place,
civil-status certificates, trade registration, resident parking permit, dog tax, notice of marriage.

- Each check has one of four results: *confirmed* (a page of the city shows the online application and names BundID, or
  the city's portal states that it uses BundID only), *online, BundID not shown*, *not found*, or *could not be
  checked* (the page was not reachable for us).
- **Score = confirmed / checks that could be completed**, in percent. Checks we could not make count neither for nor
  against a city. A city needs at least 6 completed checks to be rated; the others are listed as "not rated yet",
  because a number for them would mostly show which web pages were reachable.
- It is not an official verdict, not a credit score, and says nothing about the quality or speed of an administration.
  "Not found" means no evidence in our check, not that the service does not exist.
- Current state (2026-12-24): 9 cities researched (Berlin, Hamburg, Köln, Bonn, Essen, Neuss, München, Nürnberg,
  Schwerin), **5 rated** and 4 not rated yet (Bonn, Hamburg, Neuss, Schwerin). Several city portals could not be read
  by the research tool, so the ranking is indicative. Adding evidence for the unchecked cells is the best way to improve it.
- The data is in `data/services.json` under `city_ratings`; every confirmed or online cell carries the URL it rests on.
  To add or change a check, edit that cell (status `verified`, `online`, `notfound`, `unchecked`, plus `url`) and run
  `cargo test`.

## Performance and privacy

- Every page is server-rendered HTML with **zero JavaScript**. The only request after the page is one stylesheet, which
  is cached for a year (its address carries a version: `/assets/app.css?v=...`).
- Nothing is read from disk or a database while serving: the data is in memory, prepared at start.
- Chrome and Edge prefetch a page when you hover a link (a rule file sent in the `Speculation-Rules` header, no
  JavaScript), and page changes fade smoothly (CSS view transitions). Links that carry a query (language switch, state
  picker) are never prefetched because they set a cookie. Long lists skip drawing cards that are off screen.
- Light and dark mode follow the system setting; the layout works from phones to wide screens; keyboard navigation and
  a skip link are built in.
- A strict Content-Security-Policy (`default-src 'none'`, own stylesheet only), `Referrer-Policy: no-referrer`,
  `X-Content-Type-Options: nosniff`, and `rel="noopener noreferrer"` on every external link. Nothing is loaded from
  another host.
- No analytics and no third-party requests. Cookies: `language` and `land`, only when you choose.

## The data

`data/services.json` is the source of truth and is compiled into the program (`include_str!`), so **after every change
rebuild**. There is no second copy to keep in sync.

### Add an entry

1. Add an object to `services` in `data/services.json`:

        {
         "id": "my-portal",
         "name": {"de": "Mein Portal", "en": "My portal"},
         "operator": "Operator name",
         "description": {"de": "Eine Zeile.", "en": "One line."},
         "category": "family",          // portal, work, family, education, mobility, housing, justice, business, other
         "level": "state",              // federal, state, municipal
         "region": "HH",                // DE for federal, otherwise a state code
         "url": "https://example.org/",
         "usage": "login",              // login, or mailbox when only the BundID mailbox is used
         "confidence": "official",      // official, or secondary when the source is not the operator
         "source": {"url": "https://example.org/page-that-says-BundID", "label": "Where it says so"},
         "checked": "2026-12-24"
        }

   (JSON has no comments; leave them out.) Use only the page that states the BundID connection as `source`.
2. To show it on a life-situation page, add its id to `services` of that item in `lifeevents`. To make it a popular
   service on the home page, add it to `featured`.
3. Run `cargo test`. The data test checks every field (both languages, ids, https addresses, dates, state codes, that
   every referenced id exists, the city checklist) and prints what is wrong.

## Tests

    cargo test

The tests call the real router in-process, so no port is needed. They cover the data (schema, sources, texts complete in
both languages, every text key used by a page exists), every page in both languages, search and filters, the JSON API,
404s, the cookies, security headers, escaping of user input, "no inline script or style", "every external link is
safe", the city ranking against the written rules, and the honesty statements. GitHub Actions runs formatting
(`cargo fmt`), lints (`cargo clippy -D warnings`) and the tests on Linux and Windows (`test.yml`).

## Release

`release.yml` builds, tests and starts the program on Linux and Windows and publishes the archives with a
`SHA256SUMS` file. The macOS (Intel) program is added to the release afterwards, if GitHub has a runner for it.
The tag must be `v` (or `v.`) + the version in `Cargo.toml`:

    grep -m1 '^version' Cargo.toml     # version = "3.0.0"  ->  tag v3.0.0
    git tag v3.0.0 && git push origin v3.0.0

A tag that does not match is rejected with a message naming the tag it expected.

## Licence

MIT, see `LICENSE`. The directory data are facts with links to their sources; the linked services belong to their
operators.

---

## Deutsch

Ein **inoffizielles**, zweisprachiges (Deutsch / Englisch) Web-Verzeichnis, das hilft, Behördengänge digital zu
erledigen. Es zeigt Online-Dienste und Portale, bei denen die Anmeldung mit der **BundID** möglich ist, sortiert nach
dem, was man erledigen möchte: Familie, Arbeit, Studium, Wohnen, Auto, Dokumente, Selbstständigkeit und „Meine Stadt,
mein Land“.

**Ehrlich zum Umfang:** Das Verzeichnis ist **nicht vollständig** und kann es nicht sein. Das Bundesinnenministerium
nannte 2024 über 1.600 angebundene Dienste und führt keine vollständige Liste. Hier stehen **34 Einträge** (26 aus
amtlichen Quellen, 8 aus Sekundärquellen), jeder mit Quellenlink und Prüfdatum (23.12.2026). Die amtliche Suche ist
[verwaltung.bund.de](https://verwaltung.bund.de). Das Verzeichnis ist **nicht amtlich** und wird von keiner Behörde
betrieben. Nicht aufgenommen wurden Angebote, deren BundID-Anbindung nicht belegt werden konnte (zum Beispiel
DRV-Kundenportal, Digitale Rentenübersicht, Bremen, Schleswig-Holstein, hochschulstart.de). Nicht untersucht wurden
BAMF, Auswärtiges Amt, Zoll, BZSt, Wehrdienst, Ausländerbehörden und alle Städte und Kreise außer den aufgeführten.

Starten: `cargo run --release` (Rust-Toolchain nötig; Nyx wird beim ersten Build aus seinem Git-Repository geholt, Version
v3.3.1 laut `Cargo.toml` und `Cargo.lock`). Einstellungen über `NYX_HOST`, `NYX_PORT`, `NYX_TLS_CERT`, `NYX_TLS_KEY`. Daten ergänzen:
Eintrag in `data/services.json` hinzufügen, neu bauen und `cargo test` ausführen (siehe oben). Die fertige Programmdatei
liegt nach `cargo build --release` unter `target/release/`.

**Städte-Wertung:** `/staedte` zählt bei zehn Alltagsleistungen, wie viele wir als „online mit BundID-Anmeldung“ belegen konnten (bestätigt geteilt durch die abgeschlossenen Prüfungen). Das ist kein amtliches Urteil und keine Schufa-Note; „nicht gefunden“ heißt nicht „gibt es nicht“. Städte mit weniger als 6 abgeschlossenen Prüfungen werden nicht bewertet.
