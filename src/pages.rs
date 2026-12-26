//! The pages.  Plain HTML, no JavaScript; every text goes through `escape_html`.

use std::sync::Arc;

use nyx::axum::{
    extract::{Path, State},
    http::{HeaderMap, HeaderName, HeaderValue, StatusCode, Uri},
    response::Response,
};
use nyx::escape_html;
use serde_json::json;

use crate::data::{CityItem, Lang, LifeEvent, Service};
use crate::site::{Filters, Site, PAGE_SIZE};
use crate::web::{change_query, encode, format_date, host_of, Interface};

pub type Shared = State<Arc<Site>>;

fn esc(text: &str) -> String {
    escape_html(text)
}

/// A text of the page, escaped.
fn tr(i: &Interface, key: &str) -> String {
    esc(&i.t(key))
}

fn trf(i: &Interface, key: &str, values: &[(&str, String)]) -> String {
    esc(&i.tf(key, values))
}

const EXTERNAL: &str = r#"rel="noopener noreferrer" target="_blank""#;

pub struct Page {
    pub title: String,
    pub active: &'static str,
    pub body: String,
    pub status: StatusCode,
}

impl Page {
    fn ok(title: String, active: &'static str, body: String) -> Page {
        Page {
            title,
            active,
            body,
            status: StatusCode::OK,
        }
    }
}

fn set(headers: &mut HeaderMap, name: &'static str, value: &str) {
    if let Ok(value) = HeaderValue::from_str(value) {
        headers.append(HeaderName::from_static(name), value);
    }
}

/// The page inside the layout, with the headers every page carries.
pub fn respond(site: &Site, i: &Interface, page: Page) -> Response {
    let html = layout(site, i, &page);
    let mut response = Response::new(nyx::Body::from(html));
    *response.status_mut() = page.status;
    let headers = response.headers_mut();
    set(headers, "content-type", "text/html; charset=utf-8");
    set(headers, "vary", "Accept-Language, Cookie");
    set(headers, "content-language", i.lang.code());
    // No inline scripts or styles anywhere: the browser may refuse everything but our own files.
    set(
        headers,
        "content-security-policy",
        "default-src 'none'; style-src 'self'; script-src 'self'; img-src 'self' data:; connect-src 'self'; \
         base-uri 'none'; form-action 'self'; frame-ancestors 'none'",
    );
    set(headers, "referrer-policy", "no-referrer");
    set(headers, "speculation-rules", "\"/assets/speculation.json\"");
    for cookie in &i.cookies {
        set(headers, "set-cookie", cookie);
    }
    response
}

fn json_response(status: StatusCode, value: serde_json::Value) -> Response {
    let mut response = Response::new(nyx::Body::from(value.to_string()));
    *response.status_mut() = status;
    let headers = response.headers_mut();
    set(headers, "content-type", "application/json");
    set(headers, "access-control-allow-origin", "*");
    response
}

fn layout(site: &Site, i: &Interface, page: &Page) -> String {
    let nav = |key: &'static str, href: &str, text: &str| {
        let class = if page.active == key { "on" } else { "" };
        format!("<a href=\"{href}\" class=\"{class}\">{}</a>", tr(i, text))
    };
    let languages = if i.lang == Lang::De {
        format!(
            "<strong lang=\"de\" aria-current=\"true\">DE</strong>\n<a lang=\"en\" hreflang=\"en\" href=\"{}\">EN</a>",
            esc(&i.switch_en)
        )
    } else {
        format!(
            "<a lang=\"de\" hreflang=\"de\" href=\"{}\">DE</a>\n<strong lang=\"en\" aria-current=\"true\">EN</strong>",
            esc(&i.switch_de)
        )
    };
    let title = if page.title.is_empty() {
        i.t("site_name")
    } else {
        format!("{} | {}", page.title, i.t("site_name"))
    };
    format!(
        r##"<!doctype html>
<html lang="{lang}">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<meta name="description" content="{description}">
<meta name="color-scheme" content="light dark">
<title>{title}</title>
<link rel="icon" href="data:,">
<link rel="stylesheet" href="/assets/app.css?v={css}">
</head>
<body>
<a class="skip" href="#main">{skip}</a>
<header class="top">
<div class="wrap">
<a class="brand" href="/">{site_name}</a>
<span class="tag">{unofficial}</span>
<nav aria-label="{site_name}">
{home}
{directory}
{states}
{cities}
{start}
{about}
</nav>
<div class="languages" role="group" aria-label="Language / Sprache">
{languages}
</div>
</div>
</header>
<main id="main" class="wrap">
{body}
</main>
<footer>
<div class="wrap">
<p>{footer_unofficial}</p>
<p>{footer_cookies}</p>
<p>{data_version} | <a href="/api/services">{menu_api}</a></p>
</div>
</footer>
</body>
</html>
"##,
        lang = i.lang.code(),
        description = tr(i, "meta_description"),
        title = esc(&title),
        css = site.css_version,
        skip = tr(i, "skip"),
        site_name = tr(i, "site_name"),
        unofficial = tr(i, "unofficial"),
        home = nav("home", "/", "menu_home"),
        directory = nav("directory", "/verzeichnis", "menu_directory"),
        states = nav("states", "/land", "menu_states"),
        cities = nav("cities", "/staedte", "menu_cities"),
        start = nav("start", "/start", "menu_start"),
        about = nav("about", "/about", "menu_about"),
        languages = languages,
        body = page.body,
        footer_unofficial = tr(i, "footer_unofficial"),
        footer_cookies = tr(i, "footer_cookies"),
        data_version = trf(i, "data_version", &[("version", site.data.version.clone())]),
        menu_api = tr(i, "menu_api"),
    )
}

// ------------------------------------------------------------------------------------------------------------------
//  Pieces used on several pages
// ------------------------------------------------------------------------------------------------------------------

fn level_name(site: &Site, i: &Interface, entry: &Service) -> String {
    site.data.levels[&entry.level].get(i.lang).to_string()
}

fn level_badge(site: &Site, i: &Interface, entry: &Service) -> String {
    let mut text = esc(&level_name(site, i, entry));
    if entry.level != "federal" {
        text.push_str(": ");
        text.push_str(&esc(site.region_name(&entry.region, i.lang)));
    }
    format!("<span class=\"badge\">{text}</span>")
}

fn category_name(site: &Site, i: &Interface, entry: &Service) -> String {
    esc(site.data.categories[&entry.category].get(i.lang))
}

fn entry_card(site: &Site, i: &Interface, entry: &Service) -> String {
    format!(
        r#"<li class="card">
<div class="badges">
{level}
<span class="badge">{category}</span>
<span class="badge">{usage}</span>
<span class="badge {confidence}">{confidence_text}</span>
</div>
<h3><a href="/entry/{id}">{name}</a></h3>
<p class="grow">{description}</p>
<div class="links">
<a class="btn" href="{url}" {EXTERNAL}>{open}</a>
<a href="/entry/{id}">{details}</a>
</div>
<p class="meta">{checked}: {date}</p>
</li>
"#,
        level = level_badge(site, i, entry),
        category = category_name(site, i, entry),
        usage = tr(i, &format!("usage_{}", entry.usage)),
        confidence = esc(&entry.confidence),
        confidence_text = tr(i, &entry.confidence),
        id = esc(&entry.id),
        name = esc(entry.name.get(i.lang)),
        description = esc(entry.description.get(i.lang)),
        url = esc(&entry.url),
        open = tr(i, "open_service"),
        details = tr(i, "details"),
        checked = tr(i, "checked"),
        date = esc(&format_date(&entry.checked, i.lang)),
    )
}

fn card_list(site: &Site, i: &Interface, entries: &[&Service], empty_key: &str) -> String {
    let mut html = String::from("<ul class=\"list\">\n");
    if entries.is_empty() {
        html.push_str(&format!("<li class=\"card\">{}</li>\n", tr(i, empty_key)));
    }
    for entry in entries {
        html.push_str(&entry_card(site, i, entry));
    }
    html.push_str("</ul>\n");
    html
}

fn topic_tile(i: &Interface, event: &LifeEvent) -> String {
    format!(
        r#"<a class="tile hue-{hue}" href="/thema/{id}">
<span class="tile-icon" aria-hidden="true">{icon}</span>
<span class="tile-title">{title}</span>
<span class="tile-text">{lead}</span>
<span class="tile-count">{count}</span>
</a>
"#,
        hue = esc(&event.hue),
        id = esc(&event.id),
        icon = esc(&event.icon),
        title = esc(event.title.get(i.lang)),
        lead = esc(event.lead.get(i.lang)),
        count = trf(
            i,
            "tile_count",
            &[("number", event.services.len().to_string())]
        ),
    )
}

fn region_picker(i: &Interface, action: &str) -> String {
    let mut options = format!("<option value=\"-\">{}</option>\n", tr(i, "region_clear"));
    for (code, label) in &i.state_options {
        let selected = if i.region == *code { " selected" } else { "" };
        options.push_str(&format!(
            "<option value=\"{}\"{selected}>{}</option>\n",
            esc(code),
            esc(label)
        ));
    }
    format!(
        r#"<form class="picker" method="get" action="{action}">
<div>
<label for="land">{label}</label>
<select id="land" name="land">
{options}</select>
</div>
<button class="primary" type="submit">{show}</button>
</form>
"#,
        action = esc(action),
        label = tr(i, "region_label"),
        show = tr(i, "region_show"),
    )
}

fn notice(i: &Interface, title: &str, text: String) -> String {
    format!(
        "<div class=\"notice\" role=\"note\">\n<strong>{}</strong>\n<p>{}</p>\n</div>\n",
        tr(i, title),
        text
    )
}

fn count_text(i: &Interface, number: usize) -> String {
    match number {
        0 => i.t("state_count_none"),
        1 => i.t("state_count_one"),
        _ => i.tf("state_count", &[("number", number.to_string())]),
    }
}

fn state_tiles(site: &Site, i: &Interface) -> String {
    let mut html = String::from("<div class=\"tiles\">\n");
    for (code, name) in &i.state_options {
        html.push_str(&format!(
            "<a class=\"tile state\" href=\"/land/{code}\">\n<span class=\"tile-title\">{}</span>\n<span class=\"tile-count\">{}</span>\n</a>\n",
            esc(name),
            esc(&count_text(i, site.local_count[code])),
            code = esc(code),
        ));
    }
    html.push_str("</div>\n");
    html
}

/// Sources that were not included in a state, as list items.
fn not_included_list(site: &Site, i: &Interface, code: &str) -> String {
    let items: Vec<String> = site
        .data
        .not_included
        .iter()
        .filter(|item| item.region.as_deref() == Some(code))
        .map(|item| not_included_item(i, item))
        .collect();
    if items.is_empty() {
        return String::new();
    }
    format!(
        "<h2 class=\"small\">{}</h2>\n<ul class=\"tips\">\n{}</ul>\n",
        tr(i, "not_included_here"),
        items.concat()
    )
}

fn not_included_item(i: &Interface, item: &crate::data::NotIncluded) -> String {
    let link = item
        .url
        .as_deref()
        .map(|url| {
            format!(
                " <a href=\"{}\" {EXTERNAL}>{}</a>",
                esc(url),
                tr(i, "source")
            )
        })
        .unwrap_or_default();
    format!(
        "<li><strong>{}:</strong> {}{link}</li>\n",
        esc(item.name.get(i.lang)),
        esc(item.reason.get(i.lang))
    )
}

fn not_found_body(
    i: &Interface,
    back_href: &str,
    back_key: &str,
    extra_key: Option<&str>,
) -> String {
    let extra = extra_key
        .map(|key| format!("{} ", tr(i, key)))
        .unwrap_or_default();
    format!(
        "<h1>{}</h1>\n<p>{extra}<a href=\"{back_href}\">{}</a></p>\n",
        tr(i, "not_found_title"),
        tr(i, back_key)
    )
}

fn not_found_page(i: &Interface, back_href: &str, back_key: &str, extra_key: Option<&str>) -> Page {
    Page {
        title: i.t("not_found_title"),
        active: "",
        body: not_found_body(i, back_href, back_key, extra_key),
        status: StatusCode::NOT_FOUND,
    }
}

fn interface(site: &Site, uri: &Uri, headers: &HeaderMap) -> Interface {
    Interface::new(site, uri, headers)
}

// ------------------------------------------------------------------------------------------------------------------
//  Pages
// ------------------------------------------------------------------------------------------------------------------

pub async fn home(State(site): Shared, uri: Uri, headers: HeaderMap) -> Response {
    let i = interface(&site, &uri, &headers);
    let popular: [&str; 6] = if i.lang == Lang::De {
        [
            "Kindergeld",
            "BAföG",
            "Wohngeld",
            "Kfz",
            "Führungszeugnis",
            "Köln",
        ]
    } else {
        [
            "child benefit",
            "BAföG",
            "housing",
            "vehicle",
            "certificate",
            "Cologne",
        ]
    };
    let chips: String = popular
        .iter()
        .map(|word| {
            format!(
                "<a class=\"chip\" href=\"/verzeichnis?search={}\">{}</a>\n",
                encode(word),
                esc(word)
            )
        })
        .collect();
    let tiles: String = site
        .data
        .lifeevents
        .iter()
        .map(|event| topic_tile(&i, event))
        .collect();
    let featured: Vec<&Service> = site
        .data
        .featured
        .iter()
        .filter_map(|id| site.service(id))
        .collect();
    let body = format!(
        r#"<section class="hero">
<h1>{hero_title}</h1>
<p class="lead">{hero_lead}</p>

<form class="searchbar" method="get" action="/verzeichnis" role="search">
<input id="search" name="search" type="search" maxlength="80" placeholder="{hint}" aria-label="{search_label}">
<button class="primary" type="submit">{button}</button>
</form>

<div class="chips">
<span>{popular}</span>
{chips}</div>
</section>

<h2>{what}</h2>
<div class="tiles">
{tiles}<a class="tile hue-slate" href="/land">
<span class="tile-icon" aria-hidden="true">🏛️</span>
<span class="tile-title">{region_title}</span>
<span class="tile-text">{region_text}</span>
<span class="tile-count">{region_count}</span>
</a>
</div>

<section class="band">
<div>
<h2>{start_title}</h2>
<p>{start_lead}</p>
</div>
<a class="btn" href="/start">{start_button}</a>
</section>

<h2>{featured_title}</h2>
{featured}<p><a href="/verzeichnis">{all}</a></p>

<h2>{states_title}</h2>
<p class="lead">{states_lead}</p>
{states}
{notice}"#,
        hero_title = tr(&i, "hero_title"),
        hero_lead = tr(&i, "hero_lead"),
        hint = tr(&i, "hero_search_hint"),
        search_label = tr(&i, "hero_search"),
        button = tr(&i, "hero_button"),
        popular = tr(&i, "popular"),
        what = tr(&i, "what_title"),
        region_title = tr(&i, "tile_region_title"),
        region_text = tr(&i, "tile_region_text"),
        region_count = trf(
            &i,
            "tile_region_count",
            &[("number", site.states.len().to_string())]
        ),
        start_title = tr(&i, "start_title"),
        start_lead = tr(&i, "start_lead"),
        start_button = tr(&i, "start_button"),
        featured_title = tr(&i, "featured_title"),
        featured = card_list(&site, &i, &featured, "none"),
        all = tr(&i, "all_entries"),
        states_title = tr(&i, "states_title"),
        states_lead = tr(&i, "states_lead"),
        states = state_tiles(&site, &i),
        notice = notice(
            &i,
            "notice_title",
            format!(
                "{} <a href=\"/about\">{}</a>",
                trf(
                    &i,
                    "notice",
                    &[("total", site.data.services.len().to_string())]
                ),
                tr(&i, "notice_more")
            )
        ),
    );
    respond(&site, &i, Page::ok(String::new(), "home", body))
}

pub async fn topic(
    State(site): Shared,
    Path(event_id): Path<String>,
    uri: Uri,
    headers: HeaderMap,
) -> Response {
    let i = interface(&site, &uri, &headers);
    let Some(event) = site.event(&event_id) else {
        return respond(&site, &i, not_found_page(&i, "/", "back_home", None));
    };
    let services: Vec<&Service> = event
        .services
        .iter()
        .filter_map(|id| site.service(id))
        .collect();
    let region_title = if i.region.is_empty() {
        tr(&i, "region_label")
    } else {
        trf(&i, "local_title", &[("region", i.region_name.clone())])
    };
    let local_block = if i.region.is_empty() {
        format!("<p class=\"meta\">{}</p>\n", tr(&i, "local_pick"))
    } else {
        let local = site.local_for_event(event, &i.region);
        format!(
            "{}{}",
            card_list(&site, &i, &local, "local_none"),
            not_included_list(&site, &i, &i.region)
        )
    };
    let tips = if event.tips.is_empty() {
        String::new()
    } else {
        let items: String = event
            .tips
            .iter()
            .map(|tip| {
                format!(
                    "<li>{} <a class=\"meta\" href=\"{}\" {EXTERNAL}>{}: {}</a></li>\n",
                    esc(tip.text(i.lang)),
                    esc(&tip.source),
                    tr(&i, "source"),
                    esc(host_of(&tip.source))
                )
            })
            .collect();
        format!(
            "<h2>{}</h2>\n<ul class=\"tips hue-{}\">\n{items}</ul>\n",
            tr(&i, "tips_title"),
            esc(&event.hue)
        )
    };
    let others: String = site
        .data
        .lifeevents
        .iter()
        .filter(|other| other.id != event.id)
        .map(|other| topic_tile(&i, other))
        .collect();
    let body = format!(
        r#"<p class="crumbs"><a href="/">{home}</a></p>

<div class="topic-head hue-{hue}">
<span class="tile-icon" aria-hidden="true">{icon}</span>
<h1>{title}</h1>
</div>
<p class="lead">{lead}</p>

<h2 class="small">{steps}</h2>
<ol class="steps three">
<li><div><h3>{s1t}</h3><p>{s1x} <a href="/start">{start_button}</a></p></div></li>
<li><div><h3>{s2t}</h3><p>{s2x}</p></div></li>
<li><div><h3>{s3t}</h3><p>{s3x}</p></div></li>
</ol>

<h2>{services_title}</h2>
{services}
<h2>{region_title}</h2>
{picker}{local_block}{tips}{security}
<h2>{more}</h2>
<div class="tiles">
{others}</div>
"#,
        home = tr(&i, "menu_home"),
        hue = esc(&event.hue),
        icon = esc(&event.icon),
        title = esc(event.title.get(i.lang)),
        lead = esc(event.lead.get(i.lang)),
        steps = tr(&i, "steps_title"),
        s1t = tr(&i, "step1_title"),
        s1x = tr(&i, "step1_text"),
        start_button = tr(&i, "start_button"),
        s2t = tr(&i, "step2_title"),
        s2x = tr(&i, "step2_text"),
        s3t = tr(&i, "step3_title"),
        s3x = tr(&i, "step3_text"),
        services_title = tr(&i, "services_title"),
        services = card_list(&site, &i, &services, "none"),
        picker = region_picker(&i, &i.path),
        security = notice(&i, "security_title", tr(&i, "security")),
        more = tr(&i, "more_topics"),
    );
    respond(
        &site,
        &i,
        Page::ok(event.title.get(i.lang).to_string(), "home", body),
    )
}

pub async fn start(State(site): Shared, uri: Uri, headers: HeaderMap) -> Response {
    let i = interface(&site, &uri, &headers);
    let steps: String = crate::texts::start_steps()
        .iter()
        .map(|step| {
            let link = step
                .link
                .map(|(url, label)| {
                    format!(" <a href=\"{}\" {EXTERNAL}>{}</a>", esc(url), esc(label))
                })
                .unwrap_or_default();
            format!(
                "<li>\n<div>\n<h3>{}</h3>\n<p>{}{link}</p>\n</div>\n</li>\n",
                esc(step.title.get(i.lang)),
                esc(step.text.get(i.lang))
            )
        })
        .collect();
    let body = format!(
        r#"<h1>{title}</h1>
<p class="lead">{lead}</p>

<ol class="steps">
{steps}</ol>

<h2>{levels_title}</h2>
<p>{levels_lead}</p>
<table class="levels">
<thead><tr><th scope="col">{level}</th><th scope="col">BundID</th></tr></thead>
<tbody>
<tr><td><strong>{high}</strong></td><td>{eid}</td></tr>
<tr><td><strong>{substantial}</strong></td><td>{elster}</td></tr>
<tr><td><strong>{basic}</strong></td><td>{password}</td></tr>
</tbody>
</table>
<p class="meta">{levels_note}
<a href="https://service.wirtschaft.nrw/en/hilfe/nutzerkonto/" {EXTERNAL}>{levels_source}</a></p>

{attack}
<p class="links">
<a class="btn" href="https://id.bund.de" {EXTERNAL}>{open_bundid}</a>
<a class="btn ghost" href="/">{go}</a>
</p>
"#,
        title = tr(&i, "title_start"),
        lead = tr(&i, "start_page_lead"),
        levels_title = tr(&i, "levels_title"),
        levels_lead = tr(&i, "levels_lead"),
        level = tr(&i, "level"),
        high = tr(&i, "level_high"),
        eid = tr(&i, "method_eid"),
        substantial = tr(&i, "level_substantial"),
        elster = tr(&i, "method_elster"),
        basic = tr(&i, "level_basic"),
        password = tr(&i, "method_password"),
        levels_note = tr(&i, "levels_note"),
        levels_source = tr(&i, "levels_source"),
        attack = notice(
            &i,
            "attack_title",
            format!(
                "{}\n<a href=\"https://web.de/magazine/digital/bundid-konto-gesperrt-betroffene-42951652\" {EXTERNAL}>{}</a>",
                tr(&i, "attack_text"),
                tr(&i, "attack_source")
            )
        ),
        open_bundid = tr(&i, "open_bundid"),
        go = tr(&i, "go_directory"),
    );
    respond(&site, &i, Page::ok(i.t("title_start"), "start", body))
}

pub async fn states(State(site): Shared, uri: Uri, headers: HeaderMap) -> Response {
    let i = interface(&site, &uri, &headers);
    let body = format!(
        "<h1>{}</h1>\n<p class=\"lead\">{}</p>\n\n{}",
        tr(&i, "title_states"),
        tr(&i, "states_page_lead"),
        state_tiles(&site, &i)
    );
    respond(&site, &i, Page::ok(i.t("title_states"), "states", body))
}

pub async fn state(
    State(site): Shared,
    Path(code): Path<String>,
    uri: Uri,
    headers: HeaderMap,
) -> Response {
    let i = interface(&site, &uri, &headers);
    let code = code.to_uppercase();
    if !site.is_state(&code) {
        let mut page = not_found_page(&i, "/land", "menu_states", None);
        page.active = "states";
        return respond(&site, &i, page);
    }
    let name = site.region_name(&code, i.lang).to_string();
    let local = site.entries_of_region(&code);
    let body = format!(
        r#"<p class="crumbs"><a href="/land">{states}</a></p>
<h1>{name}</h1>
<p class="lead">{federal}
<a href="/verzeichnis?level=federal">{federal_link}</a></p>

<h2>{entries}</h2>
{list}{skipped}
<p><a class="btn ghost" href="/land/{code}?land={code}">{label}: {name}</a></p>
"#,
        states = tr(&i, "menu_states"),
        name = esc(&name),
        federal = trf(
            &i,
            "land_federal",
            &[("number", site.federal_count.to_string())]
        ),
        federal_link = tr(&i, "land_federal_link"),
        entries = tr(&i, "land_entries"),
        list = card_list(&site, &i, &local, "local_none"),
        skipped = not_included_list(&site, &i, &code),
        code = esc(&code),
        label = tr(&i, "region_label"),
    );
    respond(&site, &i, Page::ok(name, "states", body))
}

fn rating_facts(site: &Site, i: &Interface, index: usize) -> (String, String) {
    let rating = &site.ratings[index];
    let band = format!(
        "<span class=\"badge band-{}\">{}</span>",
        rating.band,
        tr(i, &format!("band_{}", rating.band))
    );
    let facts = if rating.score.is_some() {
        trf(
            i,
            "checks_done",
            &[
                ("verified", rating.verified.to_string()),
                ("done", rating.done.to_string()),
            ],
        )
    } else {
        trf(
            i,
            "checks_few",
            &[
                ("done", rating.done.to_string()),
                ("total", site.data.city_ratings.checklist.len().to_string()),
                ("minimum", site.data.city_ratings.min_checks.to_string()),
            ],
        )
    };
    (band, facts)
}

pub async fn cities(State(site): Shared, uri: Uri, headers: HeaderMap) -> Response {
    let i = interface(&site, &uri, &headers);
    let minimum = site.data.city_ratings.min_checks.to_string();
    let mut ranked = String::new();
    let mut unrated = String::new();
    for &index in &site.city_order {
        let city = &site.data.city_ratings.cities[index];
        let rating = &site.ratings[index];
        let (band, facts) = rating_facts(&site, &i, index);
        let name = esc(city.name.get(i.lang));
        let state = esc(site.region_name(&city.region, i.lang));
        match (rating.score, site.city_rank(index)) {
            (Some(score), Some(rank)) => ranked.push_str(&format!(
                r#"<li class="card rank-card">
<div class="rank-no">{rank}</div>
<div class="rank-body">
<h3><a href="/staedte/{id}">{name}</a>
<span class="rank-state">{state}</span></h3>
<meter min="0" max="100" value="{score}">{score}%</meter>
<p class="rank-facts">{band}
{facts}</p>
</div>
<div class="rank-score" aria-label="{score_label}">
<strong>{score}</strong><span>{score_label}</span>
</div>
</li>
"#,
                id = esc(&city.id),
                score_label = tr(&i, "score_label"),
            )),
            _ => unrated.push_str(&format!(
                r#"<li class="card">
<h3><a href="/staedte/{id}">{name}</a>
<span class="rank-state">{state}</span></h3>
<p class="rank-facts">{band}
{facts}</p>
</li>
"#,
                id = esc(&city.id),
            )),
        }
    }
    let checklist: String = site
        .data
        .city_ratings
        .checklist
        .iter()
        .map(|item| format!("<li>{}</li>\n", esc(item.name.get(i.lang))))
        .collect();
    let body = format!(
        r#"<h1>{title}</h1>
<p class="lead">{lead}</p>

{caution}
<h2>{ranked_title}</h2>
<ol class="ranking">
{ranked}</ol>

<h2>{unrated_title}</h2>
<p>{unrated_note}</p>
<ul class="list">
{unrated}</ul>

<h2>{how_title}</h2>
<p>{how}</p>
<h3 class="small">{checklist_title}</h3>
<ol class="plain">
{checklist}</ol>
"#,
        title = tr(&i, "title_cities"),
        lead = tr(&i, "cities_lead"),
        caution = notice(&i, "cities_caution_title", tr(&i, "cities_caution")),
        ranked_title = tr(&i, "cities_ranked"),
        unrated_title = tr(&i, "cities_unrated"),
        unrated_note = tr(&i, "cities_unrated_note"),
        how_title = tr(&i, "cities_how_title"),
        how = trf(&i, "cities_how", &[("minimum", minimum)]),
        checklist_title = tr(&i, "cities_checklist"),
    );
    respond(&site, &i, Page::ok(i.t("title_cities"), "cities", body))
}

fn city_row(i: &Interface, label: &str, item: &CityItem) -> String {
    let mut evidence = String::new();
    if let Some(url) = item.url.as_deref().filter(|url| !url.is_empty()) {
        evidence.push_str(&format!(
            "<a href=\"{}\" {EXTERNAL}>{} ({})</a>",
            esc(url),
            tr(i, "city_full_page"),
            esc(host_of(url))
        ));
    }
    if let Some(url) = item.login_url.as_deref().filter(|url| !url.is_empty()) {
        evidence.push_str(&format!(
            "<br />\n<a href=\"{}\" {EXTERNAL}>{} ({})</a>",
            esc(url),
            tr(i, "city_login_page"),
            esc(host_of(url))
        ));
    }
    format!(
        "<tr>\n<td>{}</td>\n<td><span class=\"status status-{status}\">{}</span></td>\n<td>{evidence}</td>\n</tr>\n",
        esc(label),
        tr(i, &format!("city_status_{}", item.status)),
        status = esc(&item.status),
    )
}

pub async fn city(
    State(site): Shared,
    Path(city_id): Path<String>,
    uri: Uri,
    headers: HeaderMap,
) -> Response {
    let i = interface(&site, &uri, &headers);
    let Some(&index) = site.city_by_id.get(&city_id) else {
        let mut page = not_found_page(&i, "/staedte", "title_cities", None);
        page.active = "cities";
        return respond(&site, &i, page);
    };
    let city = &site.data.city_ratings.cities[index];
    let rating = &site.ratings[index];
    let (band, facts) = rating_facts(&site, &i, index);
    let score_card = match rating.score {
        Some(score) => {
            let rank = site
                .city_rank(index)
                .map(|rank| {
                    format!(
                        "&middot; {}",
                        trf(&i, "rank_label", &[("number", rank.to_string())])
                    )
                })
                .unwrap_or_default();
            format!(
                r#"<div class="rank-score big"><strong>{score}</strong><span>{label}</span></div>
<div class="rank-body">
<meter min="0" max="100" value="{score}">{score}%</meter>
<p class="rank-facts">{band}
{facts}
{rank}</p>
</div>"#,
                label = tr(&i, "score_label"),
            )
        }
        None => format!(
            "<div class=\"rank-body\">\n<p class=\"rank-facts\">{band}\n{facts}</p>\n</div>"
        ),
    };
    let rows: String = site
        .data
        .city_ratings
        .checklist
        .iter()
        .map(|item| city_row(&i, item.name.get(i.lang), &city.items[&item.id]))
        .collect();
    let portal = site.service(&city.portal);
    let portal_link = portal
        .map(|portal| {
            format!(
                "<a href=\"/entry/{}\">{}: {}</a>",
                esc(&portal.id),
                tr(&i, "city_portal"),
                esc(portal.name.get(i.lang))
            )
        })
        .unwrap_or_default();
    let name = city.name.get(i.lang).to_string();
    let body = format!(
        r#"<p class="crumbs"><a href="/staedte">{all}</a></p>
<h1>{name} <span class="rank-state">{state}</span></h1>

<div class="card score-card">
{score_card}
</div>

<table class="levels checks">
<thead>
<tr><th scope="col">{service}</th><th scope="col">{result}</th><th scope="col">{evidence}</th></tr>
</thead>
<tbody>
{rows}</tbody>
</table>

<p class="muted">{checked}. {portal_link}</p>

{caution}"#,
        all = tr(&i, "city_all"),
        name = esc(&name),
        state = esc(site.region_name(&city.region, i.lang)),
        service = tr(&i, "city_service"),
        result = tr(&i, "city_result"),
        evidence = tr(&i, "city_evidence"),
        checked = trf(
            &i,
            "city_checked",
            &[("date", format_date(&city.checked, i.lang))]
        ),
        caution = notice(&i, "cities_caution_title", tr(&i, "cities_caution")),
    );
    let title = format!("{name} | {}", i.t("title_cities"));
    respond(&site, &i, Page::ok(title, "cities", body))
}

fn first_chars(value: &str, count: usize) -> String {
    value.trim().chars().take(count).collect()
}

fn select(
    i: &Interface,
    id: &str,
    label_key: &str,
    options: &[(String, String)],
    chosen: &str,
) -> String {
    let mut html = format!(
        "<div>\n<label for=\"{id}\">{}</label>\n<select id=\"{id}\" name=\"{id}\">\n<option value=\"\">{}</option>\n",
        tr(i, label_key),
        tr(i, "any")
    );
    for (code, label) in options {
        let selected = if chosen == code { " selected" } else { "" };
        html.push_str(&format!(
            "<option value=\"{}\"{selected}>{}</option>\n",
            esc(code),
            esc(label)
        ));
    }
    html.push_str("</select>\n</div>\n");
    html
}

pub async fn directory(State(site): Shared, uri: Uri, headers: HeaderMap) -> Response {
    let i = interface(&site, &uri, &headers);
    let filters = filters_of(&i);
    let page_text = first_chars(i.param("page"), 80);
    let matches = site.find_entries(&filters);
    let pages = matches.len().div_ceil(PAGE_SIZE).max(1);
    let page = if !page_text.is_empty() && page_text.chars().all(|c| c.is_ascii_digit()) {
        page_text.parse::<usize>().unwrap_or(usize::MAX)
    } else {
        1
    }
    .clamp(1, pages);
    let shown: Vec<&Service> = matches
        .iter()
        .skip((page - 1) * PAGE_SIZE)
        .take(PAGE_SIZE)
        .copied()
        .collect();

    let labels = |group: &indexmap::IndexMap<String, crate::data::L10n>,
                  skip: &[&str]|
     -> Vec<(String, String)> {
        group
            .iter()
            .filter(|(code, _)| !skip.contains(&code.as_str()))
            .map(|(code, label)| (code.clone(), label.get(i.lang).to_string()))
            .collect()
    };
    let usage_options = vec![
        ("login".to_string(), i.t("usage_login")),
        ("mailbox".to_string(), i.t("usage_mailbox")),
    ];
    let filtered = !(filters.search.is_empty()
        && filters.category.is_empty()
        && filters.level.is_empty()
        && filters.region.is_empty()
        && filters.usage.is_empty());
    let previous_page = change_query(
        &i.path,
        &i.query,
        &[("page", (page > 2).then(|| (page - 1).to_string()))],
    );
    let next_page = change_query(&i.path, &i.query, &[("page", Some((page + 1).to_string()))]);
    let pager = if pages > 1 {
        let previous = if page > 1 {
            format!(
                "<a rel=\"prev\" href=\"{}\">{}</a>",
                esc(&previous_page),
                tr(&i, "previous")
            )
        } else {
            "<span></span>".to_string()
        };
        let next = if page < pages {
            format!(
                "<a rel=\"next\" href=\"{}\">{}</a>",
                esc(&next_page),
                tr(&i, "next")
            )
        } else {
            String::new()
        };
        format!(
            "<nav class=\"pager\" aria-label=\"{}\">\n{previous}\n{next}\n</nav>\n",
            trf(
                &i,
                "results_page",
                &[("page", page.to_string()), ("pages", pages.to_string())]
            )
        )
    } else {
        String::new()
    };
    let page_count = if pages > 1 {
        format!(
            " | {}",
            trf(
                &i,
                "results_page",
                &[("page", page.to_string()), ("pages", pages.to_string())]
            )
        )
    } else {
        String::new()
    };
    let body = format!(
        r#"<h1>{title}</h1>
<p class="lead">{lead}</p>

<form class="filters" method="get" action="/verzeichnis" role="search">
<div class="wide">
<label for="search">{search}</label>
<input id="search" name="search" type="search" maxlength="80" value="{search_value}" placeholder="{hint}">
</div>

{categories}{levels}{regions}{usages}
<div class="wide actions">
<button class="primary" type="submit">{apply}</button>
{reset}</div>
</form>

<p class="count" aria-live="polite">
{count}{page_count}
</p>

{list}
{pager}
{notice}
<p class="meta">{external}</p>
"#,
        title = tr(&i, "title_directory"),
        lead = tr(&i, "dir_lead"),
        search = tr(&i, "search"),
        search_value = esc(&filters.search),
        hint = tr(&i, "hero_search_hint"),
        categories = select(
            &i,
            "category",
            "category",
            &labels(&site.data.categories, &[]),
            &filters.category
        ),
        levels = select(
            &i,
            "level",
            "level",
            &labels(&site.data.levels, &[]),
            &filters.level
        ),
        regions = select(
            &i,
            "region",
            "region",
            &labels(&site.data.regions, &["DE"]),
            &filters.region
        ),
        usages = select(&i, "usage", "usage", &usage_options, &filters.usage),
        apply = tr(&i, "apply"),
        reset = if filtered {
            format!("<a href=\"/verzeichnis\">{}</a>\n", tr(&i, "reset"))
        } else {
            String::new()
        },
        count = trf(
            &i,
            "results",
            &[
                ("shown", matches.len().to_string()),
                ("total", site.data.services.len().to_string())
            ]
        ),
        list = card_list(&site, &i, &shown, "none"),
        notice = notice(
            &i,
            "notice_title",
            format!(
                "{} <a href=\"/about\">{}</a>",
                trf(
                    &i,
                    "notice",
                    &[("total", site.data.services.len().to_string())]
                ),
                tr(&i, "notice_more")
            )
        ),
        external = tr(&i, "external_hint"),
    );
    respond(
        &site,
        &i,
        Page::ok(i.t("title_directory"), "directory", body),
    )
}

fn filters_of(i: &Interface) -> Filters {
    Filters {
        search: first_chars(i.param("search"), 80),
        category: first_chars(i.param("category"), 80),
        level: first_chars(i.param("level"), 80),
        region: first_chars(i.param("region"), 80),
        usage: first_chars(i.param("usage"), 80),
    }
}

pub async fn entry(
    State(site): Shared,
    Path(entry_id): Path<String>,
    uri: Uri,
    headers: HeaderMap,
) -> Response {
    let i = interface(&site, &uri, &headers);
    let Some(entry) = site.service(&entry_id) else {
        let mut page = not_found_page(&i, "/verzeichnis", "back", Some("entry_not_found"));
        page.active = "directory";
        return respond(&site, &i, page);
    };
    let topics: String = site
        .data
        .lifeevents
        .iter()
        .filter(|event| event.services.contains(&entry.id))
        .map(|event| {
            format!(
                "<a class=\"chip\" href=\"/thema/{}\">{} {}</a> ",
                esc(&event.id),
                esc(&event.icon),
                esc(event.title.get(i.lang))
            )
        })
        .collect();
    let note = entry
        .note
        .as_ref()
        .map(|note| {
            format!(
                "<dt>{}</dt>\n<dd>{}</dd>\n",
                tr(&i, "note"),
                esc(note.get(i.lang))
            )
        })
        .unwrap_or_default();
    let topics_row = if topics.is_empty() {
        String::new()
    } else {
        format!("<dt>{}</dt>\n<dd>\n{topics}\n</dd>\n", tr(&i, "topics"))
    };
    let body = format!(
        r#"<p class="crumbs"><a href="/verzeichnis">{back}</a></p>

<div class="badges">
{level}
<span class="badge">{category}</span>
<span class="badge {confidence}">{confidence_text}</span>
</div>

<h1>{name}</h1>
<p class="lead">{description}</p>

<div class="panel">
<dl class="facts">
<dt>{usage}</dt>
<dd>{usage_long}</dd>

<dt>{operator}</dt>
<dd>{operator_value}</dd>

{note}<dt>{source}</dt>
<dd>
<a href="{source_url}" {EXTERNAL}>{source_label}</a><br>
<span class="meta">{confidence_long}</span>
</dd>

<dt>{checked}</dt>
<dd>{date}</dd>

{topics_row}</dl>

<p><a class="btn" href="{url}" {EXTERNAL}>{open}</a>
<span class="meta">{url}</span></p>
</div>

{security}
<p class="meta">{external}</p>
"#,
        back = tr(&i, "back"),
        level = level_badge(&site, &i, entry),
        category = category_name(&site, &i, entry),
        confidence = esc(&entry.confidence),
        confidence_text = tr(&i, &entry.confidence),
        name = esc(entry.name.get(i.lang)),
        description = esc(entry.description.get(i.lang)),
        usage = tr(&i, "usage"),
        usage_long = tr(&i, &format!("usage_{}_long", entry.usage)),
        operator = tr(&i, "operator"),
        operator_value = esc(&entry.operator),
        source = tr(&i, "source"),
        source_url = esc(&entry.source.url),
        source_label = esc(&entry.source.label),
        confidence_long = tr(&i, &format!("{}_long", entry.confidence)),
        checked = tr(&i, "checked"),
        date = esc(&format_date(&entry.checked, i.lang)),
        url = esc(&entry.url),
        open = tr(&i, "open_service"),
        security = notice(&i, "security_title", tr(&i, "security")),
        external = tr(&i, "external_hint"),
    );
    respond(
        &site,
        &i,
        Page::ok(entry.name.get(i.lang).to_string(), "directory", body),
    )
}

pub async fn about(State(site): Shared, uri: Uri, headers: HeaderMap) -> Response {
    let i = interface(&site, &uri, &headers);
    let official = site
        .data
        .services
        .iter()
        .filter(|entry| entry.confidence == "official")
        .count();
    let total = site.data.services.len();
    let excluded: String = site
        .data
        .not_included
        .iter()
        .map(|item| not_included_item(&i, item))
        .collect();
    let not_researched: String = site
        .data
        .not_researched
        .iter()
        .map(|item| format!("<li>{}</li>\n", esc(item.get(i.lang))))
        .collect();
    let template = if i.lang == Lang::De {
        include_str!("../templates/about.de.html")
    } else {
        include_str!("../templates/about.en.html")
    };
    let prose = template
        .replace("{total}", &total.to_string())
        .replace("{official}", &official.to_string())
        .replace("{secondary}", &(total - official).to_string())
        .replace("{excluded}", excluded.trim_end())
        .replace("{not_researched}", not_researched.trim_end());
    let body = format!(
        "<h1>{}</h1>\n\n<div class=\"prose\">\n{prose}</div>\n",
        tr(&i, "about_title")
    );
    respond(&site, &i, Page::ok(i.t("about_title"), "about", body))
}

pub async fn not_found(State(site): Shared, uri: Uri, headers: HeaderMap) -> Response {
    let i = interface(&site, &uri, &headers);
    let body = format!(
        "<h1>404</h1>\n<p>{} <a href=\"/\">{}</a></p>\n",
        tr(&i, "not_found_text"),
        tr(&i, "back_home")
    );
    respond(
        &site,
        &i,
        Page {
            title: i.t("not_found_title"),
            active: "",
            body,
            status: StatusCode::NOT_FOUND,
        },
    )
}

// ------------------------------------------------------------------------------------------------------------------
//  JSON interface: read only, open to every website
// ------------------------------------------------------------------------------------------------------------------

pub async fn api_services(State(site): Shared, uri: Uri, headers: HeaderMap) -> Response {
    let i = interface(&site, &uri, &headers);
    let matches = site.find_entries(&filters_of(&i));
    json_response(
        StatusCode::OK,
        json!({
            "version": site.data.version,
            "count": matches.len(),
            "total": site.data.services.len(),
            "services": matches,
        }),
    )
}

pub async fn api_service(State(site): Shared, Path(entry_id): Path<String>) -> Response {
    match site.service(&entry_id) {
        Some(entry) => json_response(StatusCode::OK, json!(entry)),
        None => json_response(StatusCode::NOT_FOUND, json!({"error": "not found"})),
    }
}

pub async fn api_lifeevents(State(site): Shared) -> Response {
    json_response(
        StatusCode::OK,
        json!({"version": site.data.version, "lifeevents": site.data.lifeevents}),
    )
}

pub async fn api_cities(State(site): Shared) -> Response {
    let cities: Vec<serde_json::Value> = site
        .city_order
        .iter()
        .map(|&index| {
            let city = &site.data.city_ratings.cities[index];
            let rating = &site.ratings[index];
            json!({
                "id": city.id, "name": city.name, "region": city.region, "rank": site.city_rank(index),
                "score": rating.score, "band": rating.band, "confirmed": rating.verified,
                "checks_completed": rating.done, "checks_total": site.data.city_ratings.checklist.len(),
                "checked": city.checked, "items": city.items,
            })
        })
        .collect();
    json_response(
        StatusCode::OK,
        json!({
            "version": site.data.version, "min_checks": site.data.city_ratings.min_checks,
            "checklist": site.data.city_ratings.checklist, "cities": cities,
        }),
    )
}

pub async fn api_meta(State(site): Shared) -> Response {
    let official = site
        .data
        .services
        .iter()
        .filter(|entry| entry.confidence == "official")
        .count();
    let secondary = site
        .data
        .services
        .iter()
        .filter(|entry| entry.confidence == "secondary")
        .count();
    json_response(
        StatusCode::OK,
        json!({
            "version": site.data.version, "total": site.data.services.len(), "official": official, "secondary": secondary,
            "categories": site.data.categories, "levels": site.data.levels, "regions": site.data.regions,
            "not_included": site.data.not_included, "not_researched": site.data.not_researched,
        }),
    )
}

// ------------------------------------------------------------------------------------------------------------------
//  Files
// ------------------------------------------------------------------------------------------------------------------

pub async fn stylesheet(State(site): Shared) -> Response {
    let mut response = Response::new(nyx::Body::from(site.css()));
    let headers = response.headers_mut();
    set(headers, "content-type", "text/css; charset=utf-8");
    set(
        headers,
        "cache-control",
        "public, max-age=31536000, immutable",
    );
    response
}

pub async fn speculation() -> Response {
    let mut response = Response::new(nyx::Body::from(
        r#"{"prefetch": [{"where": {"and": [{"href_matches": "/*"}, {"not": {"selector_matches": "[href*='?']"}}]}, "eagerness": "moderate"}]}"#,
    ));
    set(
        response.headers_mut(),
        "content-type",
        "application/speculationrules+json",
    );
    response
}

pub async fn robots() -> Response {
    let mut response = Response::new(nyx::Body::from("User-agent: *\nAllow: /\n"));
    set(
        response.headers_mut(),
        "content-type",
        "text/plain; charset=utf-8",
    );
    response
}
