//! Economy data: hourly snapshots of poe.ninja's documented economy endpoints, published by this repo's
//! data workflow to GitHub Pages (poe.ninja asks desktop apps to proxy instead of calling it directly).
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Arc, RwLock};
use std::time::{Duration, Instant};

pub const DEFAULT_BASE: &str = "https://rakuraihs.github.io/exilekit/data";
const FRESH_FOR: Duration = Duration::from_secs(20 * 60);

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
pub struct Rates {
    /// Exalted Orbs per Divine Orb.
    pub exalted: f64,
    /// Chaos Orbs per Divine Orb.
    pub chaos: f64,
}

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
pub struct EconItem {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub icon: Option<String>,
    /// Value in Divine Orbs.
    pub value: f64,
    #[serde(default)]
    pub volume: Option<f64>,
    #[serde(default)]
    pub listings: Option<u32>,
    /// 7-day change in %.
    #[serde(default)]
    pub change: Option<f64>,
    /// Daily cumulative change samples (poe.ninja sparkline).
    #[serde(default)]
    pub spark: Vec<Option<f64>>,
    #[serde(default)]
    pub base: Option<String>,
    #[serde(default)]
    pub variant: Option<String>,
    #[serde(default)]
    pub category: Option<String>,
}

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
pub struct Category {
    #[serde(rename = "type")]
    pub kind_type: String,
    /// exchange | stash
    pub kind: String,
    pub label: String,
    pub group: String,
    pub items: Vec<EconItem>,
}

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
#[serde(rename_all = "camelCase")]
pub struct Snapshot {
    pub updated_at: String,
    pub league: String,
    pub rates: Rates,
    pub categories: Vec<Category>,
}

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
pub struct History {
    /// Unix seconds, oldest first.
    pub times: Vec<i64>,
    /// "<type>/<id>" -> value in Divine Orbs per time (null = not listed then).
    pub series: HashMap<String, Vec<Option<f64>>>,
}

impl History {
    /// Change over the last `hours` in %, using the newest value and the value closest to `hours` ago.
    pub fn change(&self, key: &str, hours: i64) -> Option<f64> {
        let s = self.series.get(key)?;
        let last_i = (0..s.len()).rev().find(|&i| s[i].is_some())?;
        let target = self.times.get(last_i)? - hours * 3600;
        let then_i = (0..last_i)
            .filter(|&i| s[i].is_some())
            .min_by_key(|&i| (self.times[i] - target).abs())?;
        if (self.times[then_i] - target).abs() > hours * 3600 / 2 {
            return None;
        }
        let (now, then) = (s[last_i]?, s[then_i]?);
        (then > 0.0).then(|| (now / then - 1.0) * 100.0)
    }
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct League {
    pub id: String,
    pub name: String,
    pub slug: String,
}

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
#[serde(rename_all = "camelCase")]
pub struct Index {
    pub updated_at: String,
    pub leagues: Vec<League>,
}

pub struct Econ {
    client: reqwest::Client,
    base: String,
    cache_dir: PathBuf,
    state: RwLock<State>,
}

#[derive(Default)]
struct State {
    index: Option<Index>,
    snap: Option<Arc<Snapshot>>,
    history: Option<Arc<History>>,
    league: String,
    fetched: Option<Instant>,
    gems: Option<Arc<HashMap<String, String>>>,
}

pub fn slug(league: &str) -> String {
    let s: String = league
        .to_ascii_lowercase()
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
        .collect();
    s.split('-')
        .filter(|p| !p.is_empty())
        .collect::<Vec<_>>()
        .join("-")
}

impl Econ {
    pub fn new(client: reqwest::Client, cache_dir: PathBuf) -> Self {
        let base = std::env::var("EXILEKIT_DATA_URL").unwrap_or_else(|_| DEFAULT_BASE.to_string());
        Self {
            client,
            base,
            cache_dir,
            state: RwLock::new(State::default()),
        }
    }

    async fn get_json<T: serde::de::DeserializeOwned>(&self, path: &str) -> Result<T, String> {
        let url = format!("{}/{}", self.base.trim_end_matches('/'), path);
        let bytes = if let Some(local) = url
            .strip_prefix("file:///")
            .or_else(|| url.strip_prefix("file://"))
        {
            std::fs::read(local).map_err(|e| format!("{local}: {e}"))?
        } else {
            let r = self
                .client
                .get(&url)
                .send()
                .await
                .map_err(|e| format!("economy data: {e}"))?;
            if !r.status().is_success() {
                return Err(format!("economy data: HTTP {} for {path}", r.status()));
            }
            r.bytes().await.map_err(|e| e.to_string())?.to_vec()
        };
        let cache = self.cache_dir.join(path.replace('/', "_"));
        let _ = std::fs::create_dir_all(&self.cache_dir);
        let _ = std::fs::write(&cache, &bytes);
        serde_json::from_slice(&bytes).map_err(|e| format!("economy data {path}: {e}"))
    }

    fn cached<T: serde::de::DeserializeOwned>(&self, path: &str) -> Option<T> {
        let bytes = std::fs::read(self.cache_dir.join(path.replace('/', "_"))).ok()?;
        serde_json::from_slice(&bytes).ok()
    }

    /// Load from disk cache first (instant start, works offline), then refresh if stale or league changed.
    pub async fn ensure(&self, league: &str, force: bool) -> Result<Arc<Snapshot>, String> {
        let sl = slug(league);
        {
            let st = self.state.read().unwrap();
            if let (Some(s), Some(t)) = (&st.snap, st.fetched) {
                if !force && st.league == league && t.elapsed() < FRESH_FOR {
                    return Ok(s.clone());
                }
            }
        }
        match self.get_json::<Snapshot>(&format!("{sl}/all.json")).await {
            Ok(snap) => {
                let snap = Arc::new(snap);
                let hist = self
                    .get_json::<History>(&format!("{sl}/history.json"))
                    .await
                    .ok()
                    .map(Arc::new);
                let index = self.get_json::<Index>("index.json").await.ok();
                let mut st = self.state.write().unwrap();
                st.snap = Some(snap.clone());
                if hist.is_some() {
                    st.history = hist;
                }
                if index.is_some() {
                    st.index = index;
                }
                st.league = league.to_string();
                st.fetched = Some(Instant::now());
                Ok(snap)
            }
            Err(e) => {
                let mut st = self.state.write().unwrap();
                if st.league != league || st.snap.is_none() {
                    st.snap = self
                        .cached::<Snapshot>(&format!("{sl}/all.json"))
                        .map(Arc::new);
                    st.history = self
                        .cached::<History>(&format!("{sl}/history.json"))
                        .map(Arc::new);
                    st.index = self.cached("index.json");
                    st.league = league.to_string();
                }
                st.snap.clone().ok_or(e)
            }
        }
    }

    /// Gem id -> in-game name ("gems.json", made by the data workflow from RePoE's export of the game data).
    pub async fn gem_names(&self) -> Arc<HashMap<String, String>> {
        #[derive(Deserialize, Default)]
        struct Gems {
            #[serde(default)]
            names: HashMap<String, String>,
        }
        if let Some(g) = self.state.read().unwrap().gems.clone() {
            return g;
        }
        // ponytail: a failed fetch is kept for the session (no retry per call); next start tries again.
        let got = self.get_json::<Gems>("gems.json").await.ok();
        let g = Arc::new(
            got.or_else(|| self.cached("gems.json"))
                .unwrap_or_default()
                .names,
        );
        self.state.write().unwrap().gems = Some(g.clone());
        g
    }

    pub fn history(&self) -> Option<Arc<History>> {
        self.state.read().unwrap().history.clone()
    }

    pub fn leagues(&self) -> Vec<League> {
        self.state
            .read()
            .unwrap()
            .index
            .as_ref()
            .map(|i| i.leagues.clone())
            .unwrap_or_default()
    }

    pub fn snapshot(&self) -> Option<Arc<Snapshot>> {
        self.state.read().unwrap().snap.clone()
    }
}

/// Find priced entries for a copied item. Returns (category type, item) pairs, best match first.
pub fn find<'a>(snap: &'a Snapshot, it: &crate::item::Item) -> Vec<(&'a str, &'a EconItem)> {
    let name = it.name.to_ascii_lowercase();
    let want: Vec<String> = match (it.rarity.as_str(), it.level) {
        (_, Some(l)) if name.starts_with("uncut ") => vec![format!("{name} (level {l})")],
        _ => vec![name.clone()],
    };
    let mut out = Vec::new();
    for c in &snap.categories {
        let unique_cat = c.kind == "stash";
        if unique_cat != (it.rarity == "Unique") {
            continue;
        }
        for e in &c.items {
            let en = e.name.to_ascii_lowercase();
            if !want.contains(&en) {
                continue;
            }
            if unique_cat
                && e.base
                    .as_deref()
                    .is_some_and(|b| !b.eq_ignore_ascii_case(&it.base))
            {
                continue;
            }
            out.push((c.kind_type.as_str(), e));
        }
    }
    // Prefer the uncorrupted / plain variant first, then the most listed.
    out.sort_by(|a, b| {
        b.1.listings
            .unwrap_or(0)
            .cmp(&a.1.listings.unwrap_or(0))
            .then(a.1.variant.is_some().cmp(&b.1.variant.is_some()))
    });
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slugs_and_change() {
        assert_eq!(
            slug("HC Conquerors of Wraeclast"),
            "hc-conquerors-of-wraeclast"
        );
        let h = History {
            times: (0..30).map(|i| i * 3600).collect(),
            series: HashMap::from([(
                "Currency/divine".into(),
                (0..30).map(|i| Some(100.0 + i as f64)).collect(),
            )]),
        };
        let c = h.change("Currency/divine", 24).unwrap();
        assert!((c - (129.0 / 105.0 - 1.0) * 100.0).abs() < 1e-9);
        assert_eq!(h.change("Currency/none", 24), None);
    }

    #[test]
    fn finds_currency_and_uniques() {
        let snap = Snapshot {
            categories: vec![
                Category {
                    kind_type: "Currency".into(),
                    kind: "exchange".into(),
                    items: vec![EconItem {
                        id: "exalted".into(),
                        name: "Exalted Orb".into(),
                        value: 0.0127,
                        ..Default::default()
                    }],
                    ..Default::default()
                },
                Category {
                    kind_type: "UniqueArmours".into(),
                    kind: "stash".into(),
                    items: vec![EconItem {
                        id: "a".into(),
                        name: "Constricting Command".into(),
                        base: Some("Viper Cap".into()),
                        value: 0.5,
                        ..Default::default()
                    }],
                    ..Default::default()
                },
                Category {
                    kind_type: "UncutGems".into(),
                    kind: "exchange".into(),
                    items: vec![EconItem {
                        id: "g14".into(),
                        name: "Uncut Skill Gem (Level 14)".into(),
                        value: 0.1,
                        ..Default::default()
                    }],
                    ..Default::default()
                },
            ],
            ..Default::default()
        };
        let ex = crate::item::Item {
            rarity: "Currency".into(),
            name: "Exalted Orb".into(),
            ..Default::default()
        };
        assert_eq!(find(&snap, &ex)[0].1.id, "exalted");
        let u = crate::item::Item {
            rarity: "Unique".into(),
            name: "Constricting Command".into(),
            base: "Viper Cap".into(),
            ..Default::default()
        };
        assert_eq!(find(&snap, &u)[0].0, "UniqueArmours");
        let g = crate::item::Item {
            rarity: "Currency".into(),
            name: "Uncut Skill Gem".into(),
            level: Some(14),
            ..Default::default()
        };
        assert_eq!(find(&snap, &g)[0].1.id, "g14");
    }
}
