//! The data set (`data/services.json`) as Rust types.  The file is compiled into the program.

use indexmap::IndexMap;
use serde::{Deserialize, Serialize};

pub const DATA_JSON: &str = include_str!("../data/services.json");

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lang {
    De,
    En,
}

impl Lang {
    pub fn code(self) -> &'static str {
        match self {
            Lang::De => "de",
            Lang::En => "en",
        }
    }

    pub fn from_code(code: &str) -> Option<Lang> {
        match code {
            "de" => Some(Lang::De),
            "en" => Some(Lang::En),
            _ => None,
        }
    }
}

/// A text in both languages.
#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct L10n {
    pub de: String,
    pub en: String,
}

impl L10n {
    pub fn get(&self, lang: Lang) -> &str {
        match lang {
            Lang::De => &self.de,
            Lang::En => &self.en,
        }
    }
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct Source {
    pub url: String,
    pub label: String,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct Service {
    pub id: String,
    pub name: L10n,
    pub operator: String,
    pub description: L10n,
    pub category: String,
    pub level: String,
    pub region: String,
    pub url: String,
    pub usage: String,
    pub confidence: String,
    pub source: Source,
    pub checked: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub note: Option<L10n>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct Tip {
    pub de: String,
    pub en: String,
    pub source: String,
}

impl Tip {
    pub fn text(&self, lang: Lang) -> &str {
        match lang {
            Lang::De => &self.de,
            Lang::En => &self.en,
        }
    }
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct LifeEvent {
    pub id: String,
    pub icon: String,
    pub hue: String,
    pub title: L10n,
    pub lead: L10n,
    pub services: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tips: Vec<Tip>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct CheckItem {
    pub id: String,
    pub name: L10n,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct CityItem {
    pub status: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub login_url: Option<String>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct City {
    pub id: String,
    pub name: L10n,
    pub region: String,
    pub portal: String,
    pub checked: String,
    pub items: IndexMap<String, CityItem>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct CityRatings {
    pub min_checks: usize,
    pub checklist: Vec<CheckItem>,
    pub cities: Vec<City>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct NotIncluded {
    pub name: L10n,
    pub reason: L10n,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub region: Option<String>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct Data {
    pub version: String,
    pub categories: IndexMap<String, L10n>,
    pub levels: IndexMap<String, L10n>,
    pub regions: IndexMap<String, L10n>,
    pub services: Vec<Service>,
    pub not_included: Vec<NotIncluded>,
    pub not_researched: Vec<L10n>,
    pub featured: Vec<String>,
    pub lifeevents: Vec<LifeEvent>,
    pub city_ratings: CityRatings,
}

impl Data {
    pub fn parse(json: &str) -> Result<Data, serde_json::Error> {
        serde_json::from_str(json)
    }

    pub fn embedded() -> Data {
        Data::parse(DATA_JSON).expect("data/services.json must be valid (the tests check it)")
    }
}
