//! Tests for the BundID directory.  They call the real router in-process (no network port needed).
//!
//!     cargo test

use std::collections::{BTreeSet, HashSet};

use bundid_verzeichnis::data::DATA_JSON;
use bundid_verzeichnis::texts::TEXTS;
use nyx::axum::{body::to_bytes, http::Request, Router};
use nyx::Body;
use regex::Regex;
use serde_json::Value;
use tower::ServiceExt;

const PAGES: &[&str] = &[
    "/",
    "/verzeichnis",
    "/start",
    "/land",
    "/land/HH",
    "/thema/family",
    "/thema/work",
    "/thema/education",
    "/thema/housing",
    "/thema/mobility",
    "/thema/documents",
    "/thema/business",
    "/entry/i-kfz",
    "/about",
    "/staedte",
    "/staedte/essen",
    "/staedte/bonn",
];

struct Reply {
    status: u16,
    headers: Vec<(String, String)>,
    body: String,
}

impl Reply {
    fn header(&self, name: &str) -> Vec<&str> {
        self.headers
            .iter()
            .filter(|(k, _)| k.eq_ignore_ascii_case(name))
            .map(|(_, v)| v.as_str())
            .collect()
    }

    fn cookie(&self, name: &str) -> Option<String> {
        self.header("set-cookie").into_iter().find_map(|v| {
            v.strip_prefix(&format!("{name}="))
                .map(|rest| rest.split(';').next().unwrap_or("").to_string())
        })
    }
}

fn router() -> Router {
    bundid_verzeichnis::app().router()
}

async fn get_with(path: &str, extra: &[(&str, &str)]) -> Reply {
    let mut request = Request::builder().uri(path);
    for (name, value) in extra {
        request = request.header(*name, *value);
    }
    let response = router()
        .oneshot(request.body(Body::empty()).unwrap())
        .await
        .unwrap();
    let status = response.status().as_u16();
    let headers = response
        .headers()
        .iter()
        .map(|(k, v)| (k.as_str().to_string(), v.to_str().unwrap_or("").to_string()))
        .collect();
    let bytes = to_bytes(response.into_body(), 16 * 1024 * 1024)
        .await
        .unwrap();
    Reply {
        status,
        headers,
        body: String::from_utf8_lossy(&bytes).into_owned(),
    }
}

async fn get(path: &str) -> Reply {
    get_with(path, &[]).await
}

fn data() -> Value {
    serde_json::from_str(DATA_JSON).unwrap()
}

fn strings<'a>(value: &'a Value, key: &str) -> Vec<&'a str> {
    value[key]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v.as_str().unwrap())
        .collect()
}

fn with_language(path: &str, language: &str) -> String {
    format!(
        "{path}{}language={language}",
        if path.contains('?') { '&' } else { '?' }
    )
}

async fn api_ids(query: &str) -> Vec<String> {
    let reply = get(&format!("/api/services?{query}")).await;
    assert_eq!(reply.status, 200, "{query}");
    let json: Value = serde_json::from_str(&reply.body).unwrap();
    json["services"]
        .as_array()
        .unwrap()
        .iter()
        .map(|s| s["id"].as_str().unwrap().to_string())
        .collect()
}

fn sorted(mut v: Vec<String>) -> Vec<String> {
    v.sort();
    v
}

// --- the data set ----------------------------------------------------------------------------------------------------

fn web_address(value: &str) -> bool {
    value.starts_with("https://") && value.len() > "https://".len() && !value.contains(' ')
}

fn both_languages(problems: &mut Vec<String>, where_: &str, value: &Value) {
    let ok = value.as_object().is_some_and(|o| {
        o.len() == 2
            && ["de", "en"].iter().all(|k| {
                o.get(*k)
                    .and_then(Value::as_str)
                    .is_some_and(|s| !s.trim().is_empty())
            })
    });
    if !ok {
        problems.push(format!("{where_}: needs non-empty de and en text"));
    }
}

fn is_date(value: &str) -> bool {
    Regex::new(r"^\d{4}-\d{2}-\d{2}$").unwrap().is_match(value)
}

fn is_slug(value: &str) -> bool {
    Regex::new(r"^[a-z0-9]+(-[a-z0-9]+)*$")
        .unwrap()
        .is_match(value)
}

fn check_data(data: &Value) -> Vec<String> {
    let mut problems = Vec::new();
    let regions = data["regions"].as_object().unwrap();
    for key in ["categories", "levels", "regions"] {
        for (code, label) in data[key].as_object().unwrap() {
            both_languages(&mut problems, &format!("{key}.{code}"), label);
        }
    }
    let mut ids = HashSet::new();
    for entry in data["services"].as_array().unwrap() {
        let id = entry["id"].as_str().unwrap_or("?");
        for field in [
            "id",
            "name",
            "operator",
            "description",
            "category",
            "level",
            "region",
            "url",
            "usage",
            "confidence",
            "source",
            "checked",
        ] {
            if entry.get(field).is_none() {
                problems.push(format!("{id}: missing {field}"));
            }
        }
        if !is_slug(id) {
            problems.push(format!(
                "{id}: id must be lower case letters, digits and hyphens"
            ));
        }
        if !ids.insert(id.to_string()) {
            problems.push(format!("{id}: id used twice"));
        }
        both_languages(&mut problems, &format!("{id}.name"), &entry["name"]);
        both_languages(
            &mut problems,
            &format!("{id}.description"),
            &entry["description"],
        );
        if entry.get("note").is_some() {
            both_languages(&mut problems, &format!("{id}.note"), &entry["note"]);
        }
        if data["categories"]
            .get(entry["category"].as_str().unwrap_or(""))
            .is_none()
        {
            problems.push(format!("{id}: unknown category"));
        }
        let level = entry["level"].as_str().unwrap_or("");
        if data["levels"].get(level).is_none() {
            problems.push(format!("{id}: unknown level"));
        }
        let region = entry["region"].as_str().unwrap_or("");
        if !regions.contains_key(region) {
            problems.push(format!("{id}: unknown region"));
        }
        if level == "federal" && region != "DE" {
            problems.push(format!("{id}: federal entries use region DE"));
        }
        if level != "federal" && region == "DE" {
            problems.push(format!(
                "{id}: state and municipal entries need a state code"
            ));
        }
        if !["login", "mailbox"].contains(&entry["usage"].as_str().unwrap_or("")) {
            problems.push(format!("{id}: usage must be login or mailbox"));
        }
        if !["official", "secondary"].contains(&entry["confidence"].as_str().unwrap_or("")) {
            problems.push(format!("{id}: confidence must be official or secondary"));
        }
        if !web_address(entry["url"].as_str().unwrap_or("")) {
            problems.push(format!("{id}: url must be a https address"));
        }
        let source = &entry["source"];
        if !web_address(source["url"].as_str().unwrap_or(""))
            || source["label"].as_str().unwrap_or("").is_empty()
        {
            problems.push(format!("{id}: source needs an https url and a label"));
        }
        if !is_date(entry["checked"].as_str().unwrap_or("")) {
            problems.push(format!("{id}: checked must be a date like 2026-12-23"));
        }
    }
    for entry in data["not_included"].as_array().unwrap() {
        let name = entry["name"]["de"].as_str().unwrap_or("?").to_string();
        both_languages(
            &mut problems,
            &format!("not_included {name}.name"),
            &entry["name"],
        );
        both_languages(
            &mut problems,
            &format!("not_included {name}.reason"),
            &entry["reason"],
        );
        if let Some(region) = entry.get("region").and_then(Value::as_str) {
            if !regions.contains_key(region) {
                problems.push(format!("not_included {name}: unknown region"));
            }
        }
        if let Some(url) = entry.get("url").and_then(Value::as_str) {
            if !web_address(url) {
                problems.push(format!("not_included {name}: url must be a https address"));
            }
        }
    }
    for entry in data["not_researched"].as_array().unwrap() {
        both_languages(&mut problems, "not_researched", entry);
    }
    for id in strings(data, "featured") {
        if !ids.contains(id) {
            problems.push(format!("featured: unknown service {id}"));
        }
    }
    let hues = ["orange", "blue", "violet", "green", "red", "teal", "slate"];
    let mut event_ids = HashSet::new();
    for event in data["lifeevents"].as_array().unwrap() {
        let id = event["id"].as_str().unwrap_or("?");
        let name = format!("lifeevent {id}");
        if !event_ids.insert(id.to_string()) {
            problems.push(format!("{name}: id used twice"));
        }
        if !is_slug(id) {
            problems.push(format!(
                "{name}: id must be lower case letters, digits and hyphens"
            ));
        }
        if !hues.contains(&event["hue"].as_str().unwrap_or("")) {
            problems.push(format!("{name}: unknown hue"));
        }
        if event["icon"].as_str().unwrap_or("").is_empty() {
            problems.push(format!("{name}: needs an icon"));
        }
        both_languages(&mut problems, &format!("{name}.title"), &event["title"]);
        both_languages(&mut problems, &format!("{name}.lead"), &event["lead"]);
        let services = event["services"].as_array().unwrap();
        if services.is_empty() {
            problems.push(format!("{name}: needs services"));
        }
        for service in services {
            if !ids.contains(service.as_str().unwrap_or("")) {
                problems.push(format!("{name}: unknown service {service}"));
            }
        }
        for tip in event["tips"].as_array().map(Vec::as_slice).unwrap_or(&[]) {
            both_languages(
                &mut problems,
                &format!("{name}.tip"),
                &serde_json::json!({"de": tip["de"], "en": tip["en"]}),
            );
            if !web_address(tip["source"].as_str().unwrap_or("")) {
                problems.push(format!("{name}: every tip needs an https source"));
            }
        }
    }
    problems.extend(check_city_ratings(data, &ids));
    if ids.is_empty() {
        problems.push("no services".into());
    }
    // the data is put into HTML: the pages escape it, but markup in the data would still be a mistake
    if DATA_JSON.contains("<script") {
        problems.push("the data must not contain markup".into());
    }
    problems
}

fn check_city_ratings(data: &Value, ids: &HashSet<String>) -> Vec<String> {
    let mut problems = Vec::new();
    let block = &data["city_ratings"];
    let checklist = block["checklist"].as_array().unwrap();
    let keys: Vec<&str> = checklist
        .iter()
        .map(|item| item["id"].as_str().unwrap_or(""))
        .collect();
    let min = block["min_checks"].as_u64().unwrap_or(0) as usize;
    if min < 1 || min > checklist.len() {
        problems.push(
            "city_ratings.min_checks must be between 1 and the length of the checklist".into(),
        );
    }
    if keys.is_empty() || keys.iter().collect::<HashSet<_>>().len() != keys.len() {
        problems.push("city_ratings.checklist: ids must be unique".into());
    }
    for item in checklist {
        both_languages(
            &mut problems,
            &format!("checklist.{}", item["id"]),
            &item["name"],
        );
    }
    let slug = Regex::new(r"^[a-z0-9-]+$").unwrap();
    let mut seen = HashSet::new();
    for city in block["cities"].as_array().unwrap() {
        let id = city["id"].as_str().unwrap_or("");
        let name = format!("city_ratings.{id}");
        if !slug.is_match(id) || !seen.insert(id.to_string()) {
            problems.push(format!("{name}: id must be a unique slug"));
        }
        both_languages(&mut problems, &format!("{name}.name"), &city["name"]);
        let region = city["region"].as_str().unwrap_or("");
        if region == "DE" || data["regions"].get(region).is_none() {
            problems.push(format!("{name}: region must be a state code"));
        }
        if !ids.contains(city["portal"].as_str().unwrap_or("")) {
            problems.push(format!("{name}: portal must be the id of a service entry"));
        }
        if !is_date(city["checked"].as_str().unwrap_or("")) {
            problems.push(format!("{name}: checked must be a date"));
        }
        let items = city["items"].as_object().unwrap();
        let item_keys: BTreeSet<&str> = items.keys().map(String::as_str).collect();
        let wanted: BTreeSet<&str> = keys.iter().copied().collect();
        if item_keys != wanted {
            problems.push(format!(
                "{name}: items must have exactly the checklist keys"
            ));
        }
        for (key, item) in items {
            let where_ = format!("{name}.{key}");
            let status = item["status"].as_str().unwrap_or("");
            if !["verified", "online", "notfound", "unchecked"].contains(&status) {
                problems.push(format!("{where_}: unknown status"));
            }
            for field in ["url", "login_url"] {
                if let Some(url) = item.get(field).and_then(Value::as_str) {
                    if !web_address(url) {
                        problems.push(format!("{where_}: {field} must be an https address"));
                    }
                }
            }
            if ["verified", "online"].contains(&status) && item.get("url").is_none() {
                problems.push(format!(
                    "{where_}: a verified or online item needs the url of its evidence"
                ));
            }
            if ["notfound", "unchecked"].contains(&status) && item.get("login_url").is_some() {
                problems.push(format!(
                    "{where_}: login_url only belongs to verified items"
                ));
            }
        }
    }
    problems
}

#[test]
fn dataset_is_valid() {
    assert_eq!(check_data(&data()), Vec::<String>::new());
}

#[test]
fn the_checker_notices_mistakes() {
    let mut broken = data();
    broken["services"][0]["url"] = Value::String("http://example.org".into());
    broken["services"][1]["checked"] = Value::String("yesterday".into());
    broken["featured"] = serde_json::json!(["no-such-entry"]);
    let problems = check_data(&broken);
    assert!(problems.iter().any(|p| p.contains("https")), "{problems:?}");
    assert!(
        problems.iter().any(|p| p.contains("checked")),
        "{problems:?}"
    );
    assert!(
        problems.iter().any(|p| p.contains("featured")),
        "{problems:?}"
    );
}

#[test]
fn text_table_is_complete_in_both_languages() {
    let placeholders = |text: &str| {
        let mut found: Vec<String> = Regex::new(r"\{(\w+)\}")
            .unwrap()
            .captures_iter(text)
            .map(|c| c[1].to_string())
            .collect();
        found.sort();
        found
    };
    let mut keys = HashSet::new();
    for (key, de, en) in TEXTS {
        assert!(keys.insert(*key), "key used twice: {key}");
        assert!(!de.trim().is_empty() && !en.trim().is_empty(), "{key}");
        assert_eq!(
            placeholders(de),
            placeholders(en),
            "placeholders differ: {key}"
        );
    }
}

#[test]
fn every_used_text_key_exists() {
    let source = include_str!("../src/pages.rs");
    let known: HashSet<&str> = TEXTS.iter().map(|(key, _, _)| *key).collect();
    let used: BTreeSet<String> = Regex::new(r#"\b(?:t|tf|tr)\(\s*&?i?,?\s*"([a-z_0-9]+)""#)
        .unwrap()
        .captures_iter(source)
        .map(|c| c[1].to_string())
        .collect();
    assert!(
        used.len() > 30,
        "found only {} keys: the pattern is out of date",
        used.len()
    );
    let missing: Vec<&String> = used
        .iter()
        .filter(|key| !known.contains(key.as_str()))
        .collect();
    assert!(missing.is_empty(), "{missing:?}");
    // keys built at run time
    let data = data();
    let mut dynamic = vec![];
    for usage in ["login", "mailbox"] {
        dynamic.push(format!("usage_{usage}"));
        dynamic.push(format!("usage_{usage}_long"));
    }
    for band in ["none", "little", "partial", "broad"] {
        dynamic.push(format!("band_{band}"));
    }
    for status in ["verified", "online", "notfound", "unchecked"] {
        dynamic.push(format!("city_status_{status}"));
    }
    let _ = data;
    for key in dynamic {
        assert!(known.contains(key.as_str()), "{key}");
    }
}

#[tokio::test]
async fn no_page_shows_a_missing_text_marker() {
    let marker = Regex::new(r"\[[a-z]+(_[a-z0-9]+)+\]").unwrap();
    for path in PAGES {
        for language in ["de", "en"] {
            let reply = get(&with_language(path, language)).await;
            assert!(
                !marker.is_match(&reply.body),
                "{path} {language}: {:?}",
                marker.find(&reply.body).map(|m| m.as_str())
            );
        }
    }
}

// --- pages -------------------------------------------------------------------------------------------------------------

#[tokio::test]
async fn pages_render_in_both_languages() {
    for path in PAGES {
        for language in ["de", "en"] {
            let reply = get(&with_language(path, language)).await;
            assert_eq!(reply.status, 200, "{path}");
            assert!(
                reply.body.contains(&format!("<html lang=\"{language}\"")),
                "{path}"
            );
            assert_eq!(reply.header("content-language"), vec![language], "{path}");
            assert!(!reply.body.contains("panicked"), "{path}");
        }
    }
}

#[tokio::test]
async fn languages_differ() {
    let de = get("/?language=de").await.body;
    let en = get("/?language=en").await.body;
    assert!(de.contains("Behördengänge"));
    assert!(!en.contains("Behördengänge"));
    assert!(de.contains("Inoffiziell"));
    assert!(en.contains("Unofficial"));
}

#[tokio::test]
async fn language_choice_order() {
    // Accept-Language is used when nothing else is set
    assert!(get_with("/", &[("accept-language", "en-GB,en;q=0.9")])
        .await
        .body
        .contains("<html lang=\"en\""));
    assert!(get_with("/", &[("accept-language", "fr")])
        .await
        .body
        .contains("<html lang=\"de\""));
    // a cookie beats the header
    assert!(
        get_with("/", &[("accept-language", "en"), ("cookie", "language=de")])
            .await
            .body
            .contains("<html lang=\"de\"")
    );
    // the query beats the cookie, and sets a cookie
    let reply = get_with("/?language=en", &[("cookie", "language=de")]).await;
    assert!(reply.body.contains("<html lang=\"en\""));
    assert_eq!(reply.cookie("language").as_deref(), Some("en"));
}

#[tokio::test]
async fn unknown_things_are_404() {
    for path in [
        "/nope",
        "/entry/does-not-exist",
        "/thema/nope",
        "/land/XX",
        "/en",
        "/api/services/nope",
    ] {
        assert_eq!(get(path).await.status, 404, "{path}");
    }
    let reply = get("/api/services/nope").await;
    assert!(reply.header("content-type")[0].contains("json"));
    assert!(serde_json::from_str::<Value>(&reply.body)
        .unwrap()
        .get("error")
        .is_some());
}

#[tokio::test]
async fn health_and_robots() {
    assert_eq!(get("/health").await.status, 200);
    let reply = get("/robots.txt").await;
    assert_eq!(reply.status, 200);
    assert!(reply.body.contains("User-agent"));
}

#[tokio::test]
async fn every_entry_has_a_detail_page_with_its_source() {
    for entry in data()["services"].as_array().unwrap() {
        let id = entry["id"].as_str().unwrap();
        let reply = get(&format!("/entry/{id}?language=en")).await;
        assert_eq!(reply.status, 200, "{id}");
        let body = reply.body.replace("&amp;", "&");
        assert!(body.contains(entry["url"].as_str().unwrap()), "{id}");
        assert!(body.contains("2026"), "{id}");
    }
}

#[tokio::test]
async fn every_state_page() {
    for code in data()["regions"].as_object().unwrap().keys() {
        if code != "DE" {
            assert_eq!(get(&format!("/land/{code}")).await.status, 200, "{code}");
        }
    }
}

// --- search and filters ------------------------------------------------------------------------------------------------

#[tokio::test]
async fn api_lists_everything_by_default() {
    let all: Vec<String> = data()["services"]
        .as_array()
        .unwrap()
        .iter()
        .map(|s| s["id"].as_str().unwrap().to_string())
        .collect();
    assert_eq!(sorted(api_ids("").await), sorted(all));
}

#[tokio::test]
async fn api_filters() {
    let data = data();
    let services = data["services"].as_array().unwrap();
    let wanted = |field: &str, value: &str| {
        sorted(
            services
                .iter()
                .filter(|s| s[field] == value)
                .map(|s| s["id"].as_str().unwrap().to_string())
                .collect(),
        )
    };
    assert_eq!(
        sorted(api_ids("level=federal").await),
        wanted("level", "federal")
    );
    assert_eq!(
        sorted(api_ids("category=family").await),
        wanted("category", "family")
    );
    assert_eq!(
        sorted(api_ids("usage=mailbox").await),
        wanted("usage", "mailbox")
    );
    let hamburg = api_ids("region=HH&level=state").await;
    assert!(!hamburg.is_empty());
    for service in services {
        if hamburg.contains(&service["id"].as_str().unwrap().to_string()) {
            assert_eq!(service["region"], "HH");
            assert_eq!(service["level"], "state");
        }
    }
}

#[tokio::test]
async fn search_finds_both_languages() {
    assert!(api_ids("search=elterngeld")
        .await
        .contains(&"elterngeld".to_string()));
    assert!(api_ids("search=parental")
        .await
        .contains(&"elterngeld".to_string()));
    assert!(api_ids("search=baf%C3%B6g")
        .await
        .contains(&"bafoeg-digital".to_string()));
    assert!(api_ids("search=zzzzqqqqxxxx").await.is_empty());
    // several words must all match
    let both = api_ids("search=wohngeld+hamburg").await;
    assert!(!both.is_empty());
    assert!(both.len() <= api_ids("search=wohngeld").await.len());
}

#[tokio::test]
async fn search_page_shows_results_and_empty_state() {
    assert!(get("/verzeichnis?search=wohngeld&language=de")
        .await
        .body
        .contains("Wohngeld"));
    let reply = get("/verzeichnis?search=zzzzqqqqxxxx&language=de").await;
    assert_eq!(reply.status, 200);
    assert!(reply.body.contains("Keine Einträge gefunden"));
    assert!(reply.body.contains("0 von"));
}

#[tokio::test]
async fn paging_is_safe() {
    for page in ["1", "2", "0", "-3", "abc", "99999"] {
        assert_eq!(
            get(&format!("/verzeichnis?page={page}")).await.status,
            200,
            "{page}"
        );
    }
}

#[tokio::test]
async fn api_meta_and_lifeevents() {
    let data = data();
    let meta: Value = serde_json::from_str(&get("/api/meta").await.body).unwrap();
    assert_eq!(meta["version"], data["version"]);
    assert_eq!(
        meta["total"].as_u64().unwrap() as usize,
        data["services"].as_array().unwrap().len()
    );
    let events: Value = serde_json::from_str(&get("/api/lifeevents").await.body).unwrap();
    assert_eq!(
        events["lifeevents"].as_array().unwrap().len(),
        data["lifeevents"].as_array().unwrap().len()
    );
    assert_eq!(
        get("/api/services")
            .await
            .header("access-control-allow-origin"),
        vec!["*"]
    );
}

#[tokio::test]
async fn life_events_have_pages() {
    for event in data()["lifeevents"].as_array().unwrap() {
        assert_eq!(
            get(&format!("/thema/{}", event["id"].as_str().unwrap()))
                .await
                .status,
            200
        );
    }
}

// --- state cookie ---------------------------------------------------------------------------------------------------------

#[tokio::test]
async fn region_picker_and_cookie() {
    let reply = get("/thema/housing?land=HH&language=en").await;
    assert_eq!(reply.status, 200);
    assert_eq!(reply.cookie("land").as_deref(), Some("HH"));
    assert!(reply.body.contains("Hamburg"));
    // the cookie keeps the choice on another page
    assert!(
        get_with("/thema/housing?language=en", &[("cookie", "land=HH")])
            .await
            .body
            .contains("Hamburg")
    );
    // '-' clears it
    let cleared = get_with("/thema/housing?land=-", &[("cookie", "land=HH")]).await;
    assert!(matches!(cleared.cookie("land").as_deref(), Some("") | None));
    // garbage is ignored
    let garbage = get("/thema/housing?land=%3Cscript%3E").await;
    assert_eq!(garbage.status, 200);
    assert!(!garbage
        .cookie("land")
        .unwrap_or_default()
        .contains("script"));
}

// --- security -----------------------------------------------------------------------------------------------------------------

#[tokio::test]
async fn user_input_is_escaped() {
    let evil = "%22%3E%3Cscript%3Ealert(1)%3C/script%3E";
    for path in [
        "/verzeichnis?search=",
        "/verzeichnis?category=",
        "/verzeichnis?region=",
        "/thema/family?land=",
    ] {
        let reply = get(&format!("{path}{evil}")).await;
        assert!([200, 404].contains(&reply.status), "{path}");
        assert!(!reply.body.contains("<script>alert(1)"), "{path}");
    }
}

#[tokio::test]
async fn security_headers() {
    for path in ["/", "/entry/i-kfz", "/start", "/nope"] {
        let reply = get(path).await;
        let csp = reply.header("content-security-policy");
        assert!(!csp.is_empty(), "{path}");
        assert!(csp[0].contains("default-src 'none'"), "{path}");
        assert!(csp[0].contains("frame-ancestors 'none'"), "{path}");
        assert_eq!(
            reply.header("referrer-policy"),
            vec!["no-referrer"],
            "{path}"
        );
        assert_eq!(
            reply.header("x-content-type-options"),
            vec!["nosniff"],
            "{path}"
        );
    }
}

#[tokio::test]
async fn no_inline_script_or_style() {
    let script = Regex::new(r"<script\b[^>]*>").unwrap();
    let style_attribute = Regex::new(r"\sstyle=").unwrap();
    let handler = Regex::new(r"\son(click|load|error)=").unwrap();
    for path in PAGES {
        let body = get(path).await.body;
        for tag in script.find_iter(&body) {
            assert!(tag.as_str().contains("src="), "{path}: {}", tag.as_str());
        }
        assert!(!style_attribute.is_match(&body), "{path}");
        assert!(!handler.is_match(&body), "{path}");
    }
}

#[tokio::test]
async fn external_links_are_safe() {
    let link = Regex::new(r"(?i)<a\b[^>]*>").unwrap();
    let address = Regex::new(r#"href="(https?://[^"]+)""#).unwrap();
    let mut paths: Vec<&str> = PAGES.to_vec();
    paths.push("/thema/housing?land=HH");
    for path in paths {
        let body = get(path).await.body;
        for tag in link.find_iter(&body) {
            if let Some(found) = address.captures(tag.as_str()) {
                assert!(
                    tag.as_str().contains("noopener"),
                    "{path}: {}",
                    tag.as_str()
                );
                assert!(
                    tag.as_str().contains("noreferrer"),
                    "{path}: {}",
                    tag.as_str()
                );
                assert!(found[1].starts_with("https://"), "{path}: {}", tag.as_str());
            }
        }
    }
}

#[tokio::test]
async fn pages_make_no_third_party_requests() {
    let loaded =
        Regex::new(r#"<(img|script|iframe|link|source|video|audio)\b[^>]*(src|href)="https?://"#)
            .unwrap();
    for path in PAGES {
        assert!(!loaded.is_match(&get(path).await.body), "{path}");
    }
}

// --- honesty --------------------------------------------------------------------------------------------------------------------

#[tokio::test]
async fn pages_stay_honest_about_scope() {
    let about = get("/about?language=en").await.body;
    assert!(about
        .replace('\u{202f}', ",")
        .replace("1.600", "1,600")
        .contains("1,600"));
    assert!(about.contains("verwaltung.bund.de"));
    assert!(get("/?language=en").await.body.contains("Unofficial"));
}

#[tokio::test]
async fn secondary_entries_are_marked() {
    let data = data();
    let secondary = data["services"]
        .as_array()
        .unwrap()
        .iter()
        .find(|s| s["confidence"] == "secondary")
        .expect("a secondary entry");
    let body = get(&format!(
        "/entry/{}?language=en",
        secondary["id"].as_str().unwrap()
    ))
    .await
    .body
    .to_lowercase();
    assert!(
        Regex::new(r"secondary|not (yet )?confirmed|unconfirmed|not directly")
            .unwrap()
            .is_match(&body)
    );
}

// --- city ratings ---------------------------------------------------------------------------------------------------------------

/// (id, confirmed, checks done, score) worked out from the data by the written rules.
fn expected_ratings() -> Vec<(String, u64, u64, Option<u64>)> {
    let data = data();
    let block = &data["city_ratings"];
    let min = block["min_checks"].as_u64().unwrap();
    block["cities"]
        .as_array()
        .unwrap()
        .iter()
        .map(|city| {
            let states: Vec<&str> = city["items"]
                .as_object()
                .unwrap()
                .values()
                .map(|i| i["status"].as_str().unwrap())
                .collect();
            let done = states.iter().filter(|s| **s != "unchecked").count() as u64;
            let verified = states.iter().filter(|s| **s == "verified").count() as u64;
            // round half to even, like the original implementation
            let exact = 100.0 * verified as f64 / done.max(1) as f64;
            let score = (done >= min).then(|| {
                let floor = exact.floor();
                let tie = (exact - floor - 0.5).abs() < 1e-9;
                let rounded = if tie {
                    if floor % 2.0 == 0.0 {
                        floor
                    } else {
                        floor + 1.0
                    }
                } else {
                    exact.round()
                };
                rounded as u64
            });
            (
                city["id"].as_str().unwrap().to_string(),
                verified,
                done,
                score,
            )
        })
        .collect()
}

#[tokio::test]
async fn city_api_matches_the_rules() {
    let body: Value = serde_json::from_str(&get("/api/cities").await.body).unwrap();
    let cities = body["cities"].as_array().unwrap();
    let expected = expected_ratings();
    assert_eq!(cities.len(), expected.len());
    for (id, verified, done, score) in &expected {
        let city = cities
            .iter()
            .find(|c| c["id"] == id.as_str())
            .unwrap_or_else(|| panic!("{id} missing"));
        assert_eq!(city["confirmed"].as_u64(), Some(*verified), "{id}");
        assert_eq!(city["checks_completed"].as_u64(), Some(*done), "{id}");
        assert_eq!(city["score"].as_u64(), *score, "{id}");
        assert_eq!(city["band"] == "none", score.is_none(), "{id}");
    }
    let ranked: Vec<&Value> = cities.iter().filter(|c| !c["score"].is_null()).collect();
    let ranks: Vec<u64> = ranked.iter().map(|c| c["rank"].as_u64().unwrap()).collect();
    assert_eq!(ranks, (1..=ranked.len() as u64).collect::<Vec<_>>());
    let scores: Vec<u64> = ranked
        .iter()
        .map(|c| c["score"].as_u64().unwrap())
        .collect();
    assert!(scores.windows(2).all(|w| w[0] >= w[1]), "{scores:?}");
    assert!(cities
        .iter()
        .filter(|c| c["score"].is_null())
        .all(|c| c["rank"].is_null()));
}

#[tokio::test]
async fn city_bands_follow_the_score() {
    let body: Value = serde_json::from_str(&get("/api/cities").await.body).unwrap();
    for city in body["cities"].as_array().unwrap() {
        let expected = match city["score"].as_u64() {
            None => "none",
            Some(s) if s >= 60 => "broad",
            Some(s) if s >= 30 => "partial",
            Some(_) => "little",
        };
        assert_eq!(city["band"], expected, "{}", city["id"]);
    }
}

#[tokio::test]
async fn unrated_cities_get_no_number() {
    let unrated: Vec<_> = expected_ratings()
        .into_iter()
        .filter(|row| row.3.is_none())
        .collect();
    assert!(!unrated.is_empty());
    let detail = get(&format!("/staedte/{}?language=en", unrated[0].0))
        .await
        .body;
    assert!(detail.contains("Too few checks"));
    assert!(!detail.contains("<meter"));
}

#[tokio::test]
async fn every_confirmed_item_links_its_evidence() {
    for city in data()["city_ratings"]["cities"].as_array().unwrap() {
        let id = city["id"].as_str().unwrap();
        let body = get(&format!("/staedte/{id}?language=en"))
            .await
            .body
            .replace("&amp;", "&");
        for (key, item) in city["items"].as_object().unwrap() {
            if ["verified", "online"].contains(&item["status"].as_str().unwrap()) {
                assert!(
                    body.contains(&format!("href=\"{}\"", item["url"].as_str().unwrap())),
                    "{id} {key}"
                );
            }
        }
        assert!(body.contains("not a credit score"), "{id}");
    }
}

// --- layout ----------------------------------------------------------------------------------------------------------------------

#[tokio::test]
async fn the_header_is_the_same_on_every_page() {
    let header_re = Regex::new(r#"(?s)<header class="top".*?</header>"#).unwrap();
    let class_re = Regex::new(r#"\s*class="(on)?""#).unwrap();
    let language_re = Regex::new(r#"href="[^"]*language=[^"]*""#).unwrap();
    let header_of = |body: &str| {
        let part = header_re.find(body).expect("a header").as_str().to_string();
        let part = class_re.replace_all(&part, "").into_owned();
        language_re
            .replace_all(&part, "href=\"LANGUAGE\"")
            .into_owned()
    };
    let base = header_of(&get("/?language=en").await.body);
    for path in PAGES {
        assert_eq!(
            header_of(&get(&with_language(path, "en")).await.body),
            base,
            "{path}"
        );
    }
}

async fn stylesheet() -> (Reply, String) {
    let page = get("/verzeichnis").await.body;
    let link =
        Regex::new(r#"<link rel="stylesheet" href="(/assets/app\.css\?v=[0-9a-f]{10})">"#).unwrap();
    let href = link
        .captures(&page)
        .expect("the stylesheet link must name its version")[1]
        .to_string();
    let reply = get(&href).await;
    let css = reply.body.clone();
    (reply, css)
}

#[tokio::test]
async fn active_nav_item_does_not_change_the_layout() {
    let (_, css) = stylesheet().await;
    let active = Regex::new(r"\.top nav a\.on \{([^}]*)\}")
        .unwrap()
        .captures(&css)
        .expect("a rule for the active item")[1]
        .to_string();
    assert!(
        !active.contains("font-weight"),
        "a bolder item is wider and moves its neighbours"
    );
    assert!(!active.contains("padding"));
    assert!(css.contains("scrollbar-gutter: stable"));
}

#[tokio::test]
async fn stylesheet_is_cached_for_a_year() {
    let (reply, css) = stylesheet().await;
    assert_eq!(reply.status, 200);
    assert!(reply.header("cache-control")[0].contains("immutable"));
    assert!(css.contains("content-visibility"));
}

#[tokio::test]
async fn pages_are_prefetched_on_hover_without_javascript() {
    assert_eq!(
        get("/").await.header("speculation-rules"),
        vec!["\"/assets/speculation.json\""]
    );
    let reply = get("/assets/speculation.json").await;
    assert_eq!(reply.status, 200);
    assert_eq!(
        reply.header("content-type"),
        vec!["application/speculationrules+json"]
    );
    let rules: Value = serde_json::from_str(&reply.body).unwrap();
    assert_eq!(rules["prefetch"][0]["eagerness"], "moderate");
    // links that carry a query (language switch, state picker) change a cookie: they must never be prefetched
    assert!(reply.body.contains("[href*='?']"));
}

#[tokio::test]
async fn pages_are_fast_enough() {
    let router = router();
    let started = std::time::Instant::now();
    for _ in 0..50 {
        let request = Request::builder()
            .uri("/verzeichnis?search=wohngeld")
            .body(Body::empty())
            .unwrap();
        let response = router.clone().oneshot(request).await.unwrap();
        to_bytes(response.into_body(), 16 * 1024 * 1024)
            .await
            .unwrap();
    }
    let per_page = started.elapsed().as_secs_f64() / 50.0;
    // debug builds are slow: the limit is generous
    assert!(per_page < 0.25, "{:.1} ms per page", per_page * 1000.0);
}
