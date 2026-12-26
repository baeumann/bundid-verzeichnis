//! Language, state and cookies of a visitor, and small helpers for addresses.

use std::sync::OnceLock;
use std::{collections::HashMap, env};

use nyx::axum::http::{HeaderMap, Uri};

use crate::data::Lang;
use crate::site::Site;
use crate::texts::TEXTS;

const YEAR: u32 = 31_536_000;

pub fn decode(value: &str) -> String {
    let bytes = value.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut index = 0;
    while index < bytes.len() {
        match bytes[index] {
            b'+' => out.push(b' '),
            b'%' if index + 2 < bytes.len() => {
                let pair = std::str::from_utf8(&bytes[index + 1..index + 3])
                    .ok()
                    .and_then(|hex| u8::from_str_radix(hex, 16).ok());
                match pair {
                    Some(byte) => {
                        out.push(byte);
                        index += 2;
                    }
                    None => out.push(b'%'),
                }
            }
            byte => out.push(byte),
        }
        index += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

pub fn encode(value: &str) -> String {
    let mut out = String::new();
    for byte in value.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'_' | b'.' | b'-' | b'~' => {
                out.push(byte as char)
            }
            b' ' => out.push('+'),
            other => out.push_str(&format!("%{other:02X}")),
        }
    }
    out
}

/// The query of an address as (name, value) pairs; a name that comes twice keeps its last value.
pub fn parse_query(raw: &str) -> Vec<(String, String)> {
    let mut pairs: Vec<(String, String)> = Vec::new();
    for part in raw.split('&').filter(|part| !part.is_empty()) {
        let (name, value) = part.split_once('=').unwrap_or((part, ""));
        if value.is_empty() {
            continue; // blank values are dropped, as the form fields that were left empty
        }
        let (name, value) = (decode(name), decode(value));
        match pairs.iter_mut().find(|(known, _)| *known == name) {
            Some(existing) => existing.1 = value,
            None => pairs.push((name, value)),
        }
    }
    pairs
}

/// The address of this page with some query values replaced (`None` removes one).
pub fn change_query(
    path: &str,
    query: &[(String, String)],
    changes: &[(&str, Option<String>)],
) -> String {
    let mut pairs: Vec<(String, String)> = query.to_vec();
    for (key, value) in changes {
        pairs.retain(|(name, _)| name != key);
        if let Some(value) = value.as_deref().filter(|value| !value.is_empty()) {
            pairs.push(((*key).to_string(), value.to_string()));
        }
    }
    if pairs.is_empty() {
        return path.to_string();
    }
    let query: Vec<String> = pairs
        .iter()
        .map(|(name, value)| format!("{}={}", encode(name), encode(value)))
        .collect();
    format!("{path}?{}", query.join("&"))
}

pub fn cookie_of(headers: &HeaderMap, name: &str) -> Option<String> {
    for header in headers.get_all("cookie") {
        let Ok(text) = header.to_str() else { continue };
        for part in text.split(';') {
            if let Some((key, value)) = part.trim().split_once('=') {
                if key == name {
                    return Some(value.to_string());
                }
            }
        }
    }
    None
}

fn cookie_is_secure() -> bool {
    static SECURE: OnceLock<bool> = OnceLock::new();
    *SECURE.get_or_init(|| {
        env::var("NYX_COOKIE_SECURE")
            .map(|value| value.eq_ignore_ascii_case("true"))
            .unwrap_or(false)
            || env::var_os("NYX_TLS_CERT").is_some()
    })
}

fn set_cookie(name: &str, value: &str, max_age: u32) -> String {
    let secure = if cookie_is_secure() { "; Secure" } else { "" };
    format!("{name}={value}; Max-Age={max_age}; Path=/; SameSite=Lax{secure}")
}

fn texts() -> &'static HashMap<&'static str, (&'static str, &'static str)> {
    static MAP: OnceLock<HashMap<&'static str, (&'static str, &'static str)>> = OnceLock::new();
    MAP.get_or_init(|| {
        TEXTS
            .iter()
            .map(|(key, de, en)| (*key, (*de, *en)))
            .collect()
    })
}

/// Everything a page needs about language, state and wording.
pub struct Interface {
    pub lang: Lang,
    /// The visitor's state code, or "".
    pub region: String,
    pub region_name: String,
    pub state_options: Vec<(String, String)>,
    pub switch_de: String,
    pub switch_en: String,
    pub path: String,
    pub query: Vec<(String, String)>,
    /// `Set-Cookie` values to send with the answer.
    pub cookies: Vec<String>,
}

impl Interface {
    pub fn new(site: &Site, uri: &Uri, headers: &HeaderMap) -> Interface {
        let path = uri.path().to_string();
        let query = parse_query(uri.query().unwrap_or(""));
        let get = |name: &str| {
            query
                .iter()
                .find(|(key, _)| key == name)
                .map(|(_, value)| value.as_str())
        };
        let mut cookies = Vec::new();

        // ?language=de|en wins and is remembered; then the cookie; then the browser's language; then German.
        let lang = if let Some(wanted) = get("language").and_then(Lang::from_code) {
            cookies.push(set_cookie("language", wanted.code(), YEAR));
            wanted
        } else if let Some(saved) = cookie_of(headers, "language")
            .as_deref()
            .and_then(Lang::from_code)
        {
            saved
        } else {
            let header = headers
                .get("accept-language")
                .and_then(|value| value.to_str().ok())
                .unwrap_or("");
            header
                .split(',')
                .map(|part| part.split(';').next().unwrap_or("").trim().to_lowercase())
                .find_map(|code| {
                    if code.starts_with("de") {
                        Some(Lang::De)
                    } else if code.starts_with("en") {
                        Some(Lang::En)
                    } else {
                        None
                    }
                })
                .unwrap_or(Lang::De)
        };

        // ?land=XX picks the visitor's state and is remembered (?land=- forgets it).
        let region = match get("land") {
            Some(code) if site.is_state(code) => {
                cookies.push(set_cookie("land", code, YEAR));
                code.to_string()
            }
            Some("-") => {
                cookies.push(set_cookie("land", "", 0));
                String::new()
            }
            _ => cookie_of(headers, "land")
                .filter(|code| site.is_state(code))
                .unwrap_or_default(),
        };

        let state_options = site
            .states
            .iter()
            .map(|code| (code.clone(), site.region_name(code, lang).to_string()))
            .collect();
        Interface {
            lang,
            region_name: if region.is_empty() {
                String::new()
            } else {
                site.region_name(&region, lang).to_string()
            },
            region,
            state_options,
            switch_de: change_query(
                &path,
                &query,
                &[("language", Some("de".into())), ("page", None)],
            ),
            switch_en: change_query(
                &path,
                &query,
                &[("language", Some("en".into())), ("page", None)],
            ),
            path,
            query,
            cookies,
        }
    }

    pub fn param(&self, name: &str) -> &str {
        self.query
            .iter()
            .find(|(key, _)| key == name)
            .map(|(_, value)| value.as_str())
            .unwrap_or("")
    }

    pub fn t(&self, key: &str) -> String {
        match texts().get(key) {
            Some((de, en)) => (if self.lang == Lang::De { de } else { en }).to_string(),
            None => format!("[{key}]"),
        }
    }

    /// A text with `{name}` places filled in.
    pub fn tf(&self, key: &str, values: &[(&str, String)]) -> String {
        let mut text = self.t(key);
        for (name, value) in values {
            text = text.replace(&format!("{{{name}}}"), value);
        }
        text
    }
}

pub fn host_of(address: &str) -> &str {
    let rest = address
        .split_once("//")
        .map(|(_, rest)| rest)
        .unwrap_or(address);
    rest.split('/').next().unwrap_or(rest)
}

pub fn format_date(iso: &str, lang: Lang) -> String {
    let parts: Vec<&str> = iso.split('-').collect();
    match (lang, parts.as_slice()) {
        (Lang::De, [year, month, day]) => format!("{day}.{month}.{year}"),
        _ => iso.to_string(),
    }
}
