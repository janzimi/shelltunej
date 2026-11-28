use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::OnceLock;

const KNOWN_ITEMS_JSON: &str = include_str!("../../../assets/data/known_items.json");

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RiskLevel {
    Safe,
    Caution,
    Critical,
}

#[derive(Debug, Clone, Deserialize)]
pub struct KnownEntry {
    pub risk: RiskLevel,
    #[serde(default)]
    pub title_ru: Option<String>,
    #[serde(default)]
    pub title_en: Option<String>,
    pub desc_ru: String,
    pub desc_en: String,
}

#[derive(Debug, Deserialize)]
struct KnownDatabase {
    verbs: HashMap<String, KnownEntry>,
    clsids: HashMap<String, KnownEntry>,
}

static DB: OnceLock<KnownDatabase> = OnceLock::new();

fn database() -> &'static KnownDatabase {
    DB.get_or_init(|| {
        serde_json::from_str::<KnownDatabase>(KNOWN_ITEMS_JSON).unwrap_or(KnownDatabase {
            verbs: HashMap::new(),
            clsids: HashMap::new(),
        })
    })
}

pub fn lookup_verb(verb: &str) -> Option<&'static KnownEntry> {
    database().verbs.get(&verb.to_ascii_lowercase())
}

pub fn lookup_clsid(clsid: &str) -> Option<&'static KnownEntry> {
    database().clsids.get(&clsid.to_ascii_uppercase())
}