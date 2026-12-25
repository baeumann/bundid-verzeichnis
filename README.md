# BundID directory / BundID-Verzeichnis

An **unofficial**, bilingual (German / English) web app that helps people use German government services online. It lists
online services and portals where you can log in with **BundID**, grouped by what a citizen wants to get done: family,
work, studying, housing, cars, documents, business, and "my city / my state".

It is a single [nyx](https://github.com/baeumann/nyx) app: one file (`bundid.nyx`), Python standard library only, no
JavaScript, no tracker. The framework itself is not copied into this repository: `get_nyx.py` downloads `nyx.py`
and `build.py` from the nyx repository (see "Run it"). The app can run with `python nyx.py` or be built into one
native program.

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

Python 3.9 or newer, nothing to install:

    python get_nyx.py                                 # fetches nyx.py and build.py from the nyx repository
    python nyx.py --no-tls                            # http://127.0.0.1:8000 (the only .nyx file here is the app)

Change the port with `--port 8080`. Behind a reverse proxy that does TLS, use `--no-tls`. All options of nyx work
(`--host`, `--workers`, `--log`, ...), see the nyx README.

### Where nyx comes from

`nyx.lock` names the nyx repository and the version this app runs on (`repo`, `ref`, `min_version`). `nyx.py` and
`build.py` are downloaded next to `bundid.nyx` and are ignored by git. `get_nyx.py` is a copy of the script that lives in
the nyx repository; it is committed here and updates itself, so a fix in nyx reaches this app by running it, not by
copying files.

    python get_nyx.py                                 # forced download: nyx.py, build.py and get_nyx.py itself
    python get_nyx.py --pin                           # pin ref to its commit and write a hash per file into nyx.lock
    python get_nyx.py --ref v3.2.0                    # follow another branch, tag or commit
    python get_nyx.py --check                         # are the files there, and do they match the pins? (no network)

Every run downloads everything again and replaces the files, and prints what changed (`downloaded again, unchanged`, or
`nyx.py: updated 3.2.0 -> 3.3.0`). Nothing is replaced unless all downloads and checks succeeded; with no connection it
fails and leaves the project as it was. After `--pin` the lock names one commit and a download that does not match the
hashes is refused. Only the standard library is used. If the nyx repository is private, set `NYX_TOKEN` to a token that
can read it (in GitHub Actions, as a repository secret of the same name). The app needs nyx 3.3.0 or newer, so publish
nyx 3.3.0 before the first download. To start without the script: download `get_nyx.py` from the nyx repository once
(the command is in its docstring and in the nyx README).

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
| `/health`, `/metrics` | Health and runtime metrics from nyx |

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
  To add or change a check, edit that cell (status `verified`, `online`, `notfound`, `unchecked`, plus `url`), then run
  the data check, `tools/embed_data.py` and the tests.

## Performance and privacy

- Every page is server-rendered HTML with **zero JavaScript**. The only request after the page is one stylesheet, which
  is cached for a year (its address carries a version: `/assets/app.css?v=...`).
- The database is not used for pages at all: the data is in memory, prepared at start. nyx's own metrics
  (`/metrics`, `latency_ms`) show about 1 ms per page on the development machine; a full page load in Chrome takes
  about 40 to 50 ms there. If a page feels slower on your machine, compare `latency_ms` with the "Waiting for server
  response" time in the browser's network tab: the difference is the browser, not the server.
- Chrome and Edge prefetch a page when you hover a link (a rule file sent in the `Speculation-Rules` header, no
  JavaScript), and page changes fade smoothly (CSS view transitions). Links that carry a query (language switch, state
  picker) are never prefetched because they set a cookie. Long lists skip drawing cards that are off screen.
- The texts of all entries are prepared once when the program starts, so a page is a few template lookups:
  roughly 2 to 4 ms per page on the development machine (`tests` check that a search page takes under 250 ms).
- Light and dark mode follow the system setting; the layout works from phones to wide screens; keyboard navigation and
  a skip link are built in.
- A strict Content-Security-Policy (`default-src 'none'`, own stylesheet only), `Referrer-Policy: no-referrer`, and
  `rel="noopener noreferrer"` on every external link. Nothing is loaded from another host.
- No analytics and no third-party requests. Cookies: `language` and `land`, only when you choose.
- The native program is **not** faster than `python nyx.py` (see the nyx README, "One native program"). You build it
  to ship one file, not for speed.

## Build one native program

    python get_nyx.py                                 # if not done yet
    pip install -r requirements-build.txt             # nuitka, zstandard (and a C compiler)
    python build.py --self-signed localhost --name bundid-verzeichnis
    ./dist/bundid-verzeichnis --port 8443

There is no file name to give: the folder has one app, and `build.py` builds the only `.nyx` file in it.

`build.py` checks the app, compiles every page ahead of time, embeds app and certificate, starts the result once and
tests it. For your own certificate use `--certificate server.pem --private-key server.key`. The GitHub workflow
`.github/workflows/build.yml` builds for Linux, macOS and Windows (run it from the Actions tab or push a tag `v*`).
The data is inside `bundid.nyx`, so the program needs no data folder.

## The data

`data/services.json` is the source of truth. `bundid.nyx` contains a generated copy between the lines
`# --- DATA BEGIN` and `# --- DATA END`; never edit that block by hand.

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
3. Run:

        python tools/data_check.py        # validates every field; prints "ok" or the problems
        python tools/embed_data.py        # copies the data into bundid.nyx
        python tests/test_bundid.py       # all tests

   Texts must not contain `<`, `>` or three single quotes in a row (the data lives inside the `.nyx` file).

## Tests

    python tests/test_bundid.py                       # starts the real server on a free port
    NYX_AOT_SELFTEST=1 python tests/test_bundid.py    # same, with pages compiled ahead of time
    NYX_RUN="./dist/bundid-verzeichnis" python tests/test_bundid.py    # test a built program

They cover the data (schema, sources, embedded copy up to date, texts complete in both languages), every page in both
languages, search and filters, the JSON API, 404s, the cookies, security headers, escaping of user input, "no inline
script or style", "every external link is safe", and the honesty statements.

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

Starten: `python get_nyx.py` (lädt nyx aus dem nyx-Repository herunter, siehe `nyx.lock`), dann `python nyx.py --no-tls`. Daten ergänzen: Eintrag in `data/services.json` hinzufügen, dann
`python tools/data_check.py`, `python tools/embed_data.py` und `python tests/test_bundid.py` ausführen (siehe oben).
Native Programmdatei: `python build.py --self-signed localhost` (ohne Dateinamen, der Ordner hat genau eine App).

**Städte-Wertung:** `/staedte` zählt bei zehn Alltagsleistungen, wie viele wir als „online mit BundID-Anmeldung“ belegen konnten (bestätigt geteilt durch die abgeschlossenen Prüfungen). Das ist kein amtliches Urteil und keine Schufa-Note; „nicht gefunden“ heißt nicht „gibt es nicht“. Städte mit weniger als 6 abgeschlossenen Prüfungen werden nicht bewertet.
