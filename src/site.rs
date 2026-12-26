//! Everything that is worked out once, when the program starts: search texts, ratings, counts.

use std::collections::{HashMap, HashSet};

use crate::data::{City, Data, Lang, LifeEvent, Service};

pub const PAGE_SIZE: usize = 40;

const CSS: &str = include_str!("../assets/app.css");

pub struct Rating {
    pub done: usize,
    pub verified: usize,
    pub score: Option<u32>,
    pub band: &'static str,
}

pub struct Site {
    pub data: Data,
    /// One searchable text per entry, in both languages, so a search in German also finds the English wording.
    pub haystacks: Vec<String>,
    pub by_id: HashMap<String, usize>,
    pub event_by_id: HashMap<String, usize>,
    pub city_by_id: HashMap<String, usize>,
    /// The state codes (all regions but "DE") in the order of the data.
    pub states: Vec<String>,
    pub local_count: HashMap<String, usize>,
    pub federal_count: usize,
    pub ratings: Vec<Rating>,
    /// City indexes, best first; unrated cities last.
    pub city_order: Vec<usize>,
    pub css_version: String,
}

/// `100 * verified / done`, rounded to the nearest whole number; exact halves go to the even number.
pub fn percent(verified: usize, done: usize) -> u32 {
    let numerator = 100 * verified;
    let (quotient, remainder) = (numerator / done, numerator % done);
    let rounded = match (2 * remainder).cmp(&done) {
        std::cmp::Ordering::Greater => quotient + 1,
        std::cmp::Ordering::Equal => quotient + quotient % 2,
        std::cmp::Ordering::Less => quotient,
    };
    rounded as u32
}

fn rate_city(city: &City, data: &Data) -> Rating {
    let statuses: Vec<&str> = data
        .city_ratings
        .checklist
        .iter()
        .map(|item| city.items[&item.id].status.as_str())
        .collect();
    let done = statuses
        .iter()
        .filter(|status| **status != "unchecked")
        .count();
    let verified = statuses
        .iter()
        .filter(|status| **status == "verified")
        .count();
    let score = (done >= data.city_ratings.min_checks && done > 0).then(|| percent(verified, done));
    let band = match score {
        None => "none",
        Some(score) if score >= 60 => "broad",
        Some(score) if score >= 30 => "partial",
        Some(_) => "little",
    };
    Rating {
        done,
        verified,
        score,
        band,
    }
}

fn fnv1a(text: &str) -> u64 {
    text.bytes().fold(0xcbf29ce484222325, |hash, byte| {
        (hash ^ u64::from(byte)).wrapping_mul(0x100000001b3)
    })
}

impl Site {
    pub fn new(data: Data) -> Site {
        let haystacks = data
            .services
            .iter()
            .map(|entry| {
                let region = &data.regions[&entry.region];
                let category = &data.categories[&entry.category];
                [
                    entry.name.de.as_str(),
                    &entry.name.en,
                    &entry.description.de,
                    &entry.description.en,
                    &entry.operator,
                    &region.de,
                    &region.en,
                    &category.de,
                    &category.en,
                ]
                .join(" ")
                .to_lowercase()
            })
            .collect();
        let by_id = data
            .services
            .iter()
            .enumerate()
            .map(|(index, entry)| (entry.id.clone(), index))
            .collect();
        let event_by_id = data
            .lifeevents
            .iter()
            .enumerate()
            .map(|(index, event)| (event.id.clone(), index))
            .collect();
        let city_by_id = data
            .city_ratings
            .cities
            .iter()
            .enumerate()
            .map(|(index, city)| (city.id.clone(), index))
            .collect();
        let states: Vec<String> = data
            .regions
            .keys()
            .filter(|code| code.as_str() != "DE")
            .cloned()
            .collect();
        let local_count = states
            .iter()
            .map(|code| {
                (
                    code.clone(),
                    data.services
                        .iter()
                        .filter(|entry| &entry.region == code)
                        .count(),
                )
            })
            .collect();
        let federal_count = data
            .services
            .iter()
            .filter(|entry| entry.level == "federal")
            .count();
        let ratings: Vec<Rating> = data
            .city_ratings
            .cities
            .iter()
            .map(|city| rate_city(city, &data))
            .collect();
        let mut city_order: Vec<usize> = (0..ratings.len()).collect();
        city_order.sort_by(|&a, &b| {
            let key = |index: usize| {
                let rating = &ratings[index];
                (
                    rating.score.is_none(),
                    std::cmp::Reverse(rating.score.unwrap_or(0)),
                    std::cmp::Reverse(rating.verified),
                    std::cmp::Reverse(rating.done),
                    data.city_ratings.cities[index].name.de.clone(),
                )
            };
            key(a).cmp(&key(b))
        });
        let css_version = format!("{:016x}", fnv1a(CSS))[..10].to_string();
        Site {
            data,
            haystacks,
            by_id,
            event_by_id,
            city_by_id,
            states,
            local_count,
            federal_count,
            ratings,
            city_order,
            css_version,
        }
    }

    pub fn css(&self) -> &'static str {
        CSS
    }

    pub fn service(&self, id: &str) -> Option<&Service> {
        self.by_id.get(id).map(|&index| &self.data.services[index])
    }

    pub fn event(&self, id: &str) -> Option<&LifeEvent> {
        self.event_by_id
            .get(id)
            .map(|&index| &self.data.lifeevents[index])
    }

    pub fn is_state(&self, code: &str) -> bool {
        self.states.iter().any(|state| state == code)
    }

    pub fn region_name<'a>(&'a self, code: &'a str, lang: Lang) -> &'a str {
        self.data
            .regions
            .get(code)
            .map(|name| name.get(lang))
            .unwrap_or(code)
    }

    pub fn city_rank(&self, index: usize) -> Option<usize> {
        self.ratings[index].score?;
        self.city_order
            .iter()
            .position(|&candidate| candidate == index)
            .map(|position| position + 1)
    }

    /// The entries that match search / category / level / region / usage (values that are not known are ignored).
    pub fn find_entries(&self, params: &Filters) -> Vec<&Service> {
        let words: Vec<String> = params
            .search
            .to_lowercase()
            .split_whitespace()
            .take(8)
            .map(str::to_string)
            .collect();
        let mut found: Vec<(usize, &Service)> = Vec::new();
        for (index, entry) in self.data.services.iter().enumerate() {
            if self.data.categories.contains_key(&params.category)
                && entry.category != params.category
            {
                continue;
            }
            if self.data.levels.contains_key(&params.level) && entry.level != params.level {
                continue;
            }
            if self.data.regions.contains_key(&params.region) && entry.region != params.region {
                continue;
            }
            if matches!(params.usage.as_str(), "login" | "mailbox") && entry.usage != params.usage {
                continue;
            }
            if words
                .iter()
                .any(|word| !self.haystacks[index].contains(word.as_str()))
            {
                continue;
            }
            found.push((index, entry));
        }
        found.sort_by_key(|(_, entry)| {
            (
                level_order(&entry.level),
                self.region_name(&entry.region, Lang::De).to_string(),
                entry.name.de.to_lowercase(),
            )
        });
        found.into_iter().map(|(_, entry)| entry).collect()
    }

    /// State portal first, then the cities, of one state.
    pub fn entries_of_region(&self, code: &str) -> Vec<&Service> {
        let mut found: Vec<&Service> = self
            .data
            .services
            .iter()
            .filter(|entry| entry.region == code)
            .collect();
        found.sort_by_key(|entry| (level_order(&entry.level), entry.name.de.to_lowercase()));
        found
    }

    /// What to show a visitor from state `code` under a topic: the portals, plus anything else of the topic's areas.
    pub fn local_for_event(&self, event: &LifeEvent, code: &str) -> Vec<&Service> {
        let mut areas: HashSet<&str> = event
            .services
            .iter()
            .filter_map(|id| self.service(id))
            .map(|entry| entry.category.as_str())
            .collect();
        areas.insert("portal");
        self.entries_of_region(code)
            .into_iter()
            .filter(|entry| {
                areas.contains(entry.category.as_str()) && !event.services.contains(&entry.id)
            })
            .collect()
    }
}

fn level_order(level: &str) -> u8 {
    match level {
        "federal" => 0,
        "state" => 1,
        _ => 2,
    }
}

/// The directory's filters, as typed into the address.
#[derive(Default, Clone)]
pub struct Filters {
    pub search: String,
    pub category: String,
    pub level: String,
    pub region: String,
    pub usage: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn percent_rounds_like_python_does() {
        assert_eq!(percent(1, 2), 50);
        assert_eq!(percent(1, 3), 33);
        assert_eq!(percent(2, 3), 67);
        assert_eq!(percent(5, 8), 62); // 62.5 goes to the even number
        assert_eq!(percent(7, 8), 88); // 87.5 goes to the even number
        assert_eq!(percent(0, 7), 0);
        assert_eq!(percent(7, 7), 100);
    }
}
