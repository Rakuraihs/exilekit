//! Official trade site (pathofexile.com/api/trade2): stat lookup, search, fetch, rate limits.
use crate::item::{clean_mod, stat_key, trade_category, Item};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::{HashMap, VecDeque};
use std::sync::Mutex;
use std::time::{Duration, Instant};

const API: &str = "https://www.pathofexile.com/api/trade2";
pub const SITE: &str = "https://www.pathofexile.com/trade2/search/poe2";

/// The mod types the popup offers for a stat, in its order.
const MOD_KINDS: [&str; 7] = [
    "explicit",
    "implicit",
    "fractured",
    "desecrated",
    "crafted",
    "enchant",
    "rune",
];

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct StatFilter {
    pub id: String,
    pub text: String,
    pub kind: String,
    pub value: Option<f64>,
    pub min: Option<f64>,
    /// Upper bound, typed by the user in the popup; None = no limit.
    #[serde(default)]
    pub max: Option<f64>,
    pub enabled: bool,
    /// Every mod type the trade site knows this stat as, `(kind, stat id)`, for the popup's type picker.
    /// "explicit" also finds fractured, desecrated and crafted copies (checked live 2027-01-01).
    #[serde(default)]
    pub kinds: Vec<(String, String)>,
}

/// Everything the popup can edit and send back for a re-search.
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
pub struct SearchSpec {
    pub league: String,
    pub status: String,
    pub category: Option<String>,
    /// Base type; used when the category is unknown or `use_base` is on.
    pub base: Option<String>,
    pub use_base: bool,
    pub name: Option<String>,
    pub rarity: Option<String>,
    pub ilvl_min: Option<u32>,
    pub use_ilvl: bool,
    pub gem_level: Option<u32>,
    pub waystone_tier: Option<u32>,
    pub pdps_min: Option<f64>,
    pub use_pdps: bool,
    pub edps_min: Option<f64>,
    pub use_edps: bool,
    pub corrupted: Option<bool>,
    /// The item's other states (see `Item::states`) and whether only such items are searched.
    #[serde(default)]
    pub states: Vec<(String, bool)>,
    /// `Some(false)` for an unidentified unique: only other unidentified ones have its price.
    #[serde(default)]
    pub identified: Option<bool>,
    /// Rune/augment socket count of the checked item; searched as a minimum when `use_sockets`.
    #[serde(default)]
    pub sockets_min: Option<u32>,
    #[serde(default)]
    pub use_sockets: bool,
    pub stats: Vec<StatFilter>,
    /// Mod lines no trade stat matched (shown greyed out).
    pub unmatched: Vec<String>,
    /// Most expensive first instead of cheapest first.
    #[serde(default)]
    pub sort_desc: bool,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Listing {
    pub amount: f64,
    pub currency: String,
    pub indexed: Option<String>,
    pub account: Option<String>,
    /// The listed item's mod lines (implicit, augment, explicit...), cleaned like a copied item's.
    #[serde(default)]
    pub mods: Vec<ListingMod>,
    /// The trade site's id for this listing.
    #[serde(default)]
    pub id: String,
    /// Instant buyout (the seller's hideout sells it; the trade site charges a gold fee): travel there from the trade site.
    #[serde(default)]
    pub instant: bool,
    /// The message to whisper the seller, for listings that are not instant buyout.
    #[serde(default)]
    pub whisper: Option<String>,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct ListingMod {
    /// implicit | rune | enchant | explicit | fractured | desecrated | crafted
    pub kind: String,
    pub text: String,
    /// Affix tier as the trade site gives it ("P10" = prefix tier 10, "S3" = suffix tier 3).
    #[serde(default)]
    pub tier: Option<String>,
}

/// The mod lists of a fetched trade item, in tooltip order. PoE2 sends each mod as an object
/// (`description`, `mods[].tier`); a plain string (the PoE1 shape) is read too.
fn listing_mods(item: &Value) -> Vec<ListingMod> {
    [
        ("enchantMods", "enchant"),
        ("runeMods", "rune"),
        ("implicitMods", "implicit"),
        ("fracturedMods", "fractured"),
        ("explicitMods", "explicit"),
        ("desecratedMods", "desecrated"),
        ("craftedMods", "crafted"),
    ]
    .iter()
    .flat_map(|(key, kind)| {
        item[key].as_array().into_iter().flatten().filter_map(|m| {
            let text = m.as_str().or_else(|| m["description"].as_str())?;
            Some(ListingMod {
                kind: kind.to_string(),
                text: clean_mod(text).0,
                tier: m["mods"][0]["tier"].as_str().map(str::to_string),
            })
        })
    })
    .collect()
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct TradeResult {
    pub total: u64,
    pub listings: Vec<Listing>,
    pub url: String,
    /// The search id and the result hashes not fetched yet, for "Show 10 more".
    #[serde(default)]
    pub query_id: String,
    #[serde(default)]
    pub rest: Vec<String>,
}

struct StatEntry {
    id: String,
    group: String,
    local: bool,
}

#[derive(Default)]
struct Limits {
    /// (max hits, period seconds) per rule, from X-Rate-Limit-Ip.
    rules: Vec<(u32, u64)>,
    hits: VecDeque<Instant>,
    blocked_until: Option<Instant>,
}

pub struct Trade {
    client: reqwest::Client,
    stats: Mutex<Option<HashMap<String, Vec<StatEntry>>>>,
    /// Every base type the trade site knows (data/items); a base it doesn't know is a 400.
    bases: Mutex<Option<std::collections::HashSet<String>>>,
    limits: Mutex<Limits>,
}

/// The trade site's name for an item's base. Magic items carry affixes around the base in one line
/// ("Rusted Cuirass of the Fox"), so take the longest known base inside the name.
pub fn known_base(name: &str, bases: &std::collections::HashSet<String>) -> Option<String> {
    if bases.contains(name) {
        return Some(name.to_string());
    }
    bases
        .iter()
        .filter(|b| {
            name.match_indices(b.as_str()).any(|(i, _)| {
                let end = i + b.len();
                (i == 0 || name.as_bytes()[i - 1] == b' ')
                    && (end == name.len() || name.as_bytes()[end] == b' ')
            })
        })
        .max_by_key(|b| b.len())
        .cloned()
}

fn parse_rules(h: &str) -> Vec<(u32, u64)> {
    h.split(',')
        .filter_map(|r| {
            let mut p = r.split(':');
            Some((
                p.next()?.trim().parse().ok()?,
                p.next()?.trim().parse().ok()?,
            ))
        })
        .collect()
}

impl Trade {
    pub fn new(client: reqwest::Client) -> Self {
        Self {
            client,
            stats: Mutex::new(None),
            bases: Mutex::new(None),
            limits: Mutex::new(Limits::default()),
        }
    }

    /// Refuse locally before the server would: GGG penalises clients that keep hitting the limit.
    fn take_slot(&self) -> Result<(), String> {
        let mut l = self.limits.lock().unwrap();
        let now = Instant::now();
        if let Some(t) = l.blocked_until {
            if t > now {
                return Err(format!(
                    "Trade site rate limit: wait {}s",
                    (t - now).as_secs() + 1
                ));
            }
            l.blocked_until = None;
        }
        let longest = l.rules.iter().map(|r| r.1).max().unwrap_or(60);
        while l
            .hits
            .front()
            .is_some_and(|t| now.duration_since(*t).as_secs() >= longest)
        {
            l.hits.pop_front();
        }
        // Before any header arrives, stay well under GGG's usual 5 per 10s.
        let rules = if l.rules.is_empty() {
            vec![(4, 10)]
        } else {
            l.rules.clone()
        };
        for (max, period) in rules {
            let n = l
                .hits
                .iter()
                .filter(|t| now.duration_since(**t).as_secs() < period)
                .count() as u32;
            if n + 1 >= max {
                let oldest = l
                    .hits
                    .iter()
                    .find(|t| now.duration_since(**t).as_secs() < period)
                    .copied()
                    .unwrap_or(now);
                let wait = period.saturating_sub(now.duration_since(oldest).as_secs());
                return Err(format!("Trade site rate limit: wait {}s", wait.max(1)));
            }
        }
        l.hits.push_back(now);
        Ok(())
    }

    fn note_headers(&self, r: &reqwest::Response) {
        let mut l = self.limits.lock().unwrap();
        if let Some(h) = r
            .headers()
            .get("x-rate-limit-ip")
            .and_then(|v| v.to_str().ok())
        {
            let rules = parse_rules(h);
            if !rules.is_empty() {
                l.rules = rules;
            }
        }
        if r.status().as_u16() == 429 {
            let secs = r
                .headers()
                .get("retry-after")
                .and_then(|v| v.to_str().ok()?.parse().ok())
                .unwrap_or(60);
            l.blocked_until = Some(Instant::now() + Duration::from_secs(secs));
        }
    }

    async fn send(&self, req: reqwest::RequestBuilder) -> Result<Value, String> {
        self.take_slot()?;
        let r = req
            .send()
            .await
            .map_err(|e| format!("Trade site unreachable: {e}"))?;
        self.note_headers(&r);
        let status = r.status();
        let body: Value = r.json().await.unwrap_or(Value::Null);
        if !status.is_success() {
            let msg = body["error"]["message"]
                .as_str()
                .unwrap_or("request failed");
            return Err(format!("Trade site: {msg} (HTTP {})", status.as_u16()));
        }
        Ok(body)
    }

    async fn load_stats(&self) -> Result<(), String> {
        if self.stats.lock().unwrap().is_some() {
            return Ok(());
        }
        let body = self
            .send(self.client.get(format!("{API}/data/stats")))
            .await?;
        let mut map: HashMap<String, Vec<StatEntry>> = HashMap::new();
        for g in body["result"].as_array().into_iter().flatten() {
            let group = g["id"].as_str().unwrap_or_default().to_string();
            for e in g["entries"].as_array().into_iter().flatten() {
                let text = e["text"].as_str().unwrap_or_default();
                let local = text.ends_with(" (Local)");
                let key = stat_key(text.trim_end_matches(" (Local)"));
                map.entry(key).or_default().push(StatEntry {
                    id: e["id"].as_str().unwrap_or_default().to_string(),
                    group: group.clone(),
                    local,
                });
            }
        }
        *self.stats.lock().unwrap() = Some(map);
        Ok(())
    }

    /// Every base type the trade site knows, fetched afresh (one request per filter build, so a patch while
    /// ExileKit runs is picked up); the last list when the fetch fails; None when there never was one.
    pub async fn known_bases(&self) -> Option<std::collections::HashSet<String>> {
        if let Ok(set) = self.fetch_bases().await {
            *self.bases.lock().unwrap() = Some(set);
        }
        self.bases.lock().unwrap().clone()
    }

    async fn load_bases(&self) -> Result<(), String> {
        if self.bases.lock().unwrap().is_some() {
            return Ok(());
        }
        let set = self.fetch_bases().await?;
        *self.bases.lock().unwrap() = Some(set);
        Ok(())
    }

    async fn fetch_bases(&self) -> Result<std::collections::HashSet<String>, String> {
        let body = self
            .send(self.client.get(format!("{API}/data/items")))
            .await?;
        Ok(body["result"]
            .as_array()
            .into_iter()
            .flatten()
            .flat_map(|g| g["entries"].as_array().into_iter().flatten())
            .filter_map(|e| e["type"].as_str().map(str::to_string))
            .collect())
    }

    /// Build the default search for an item: matched mods at `pct`% of their roll.
    pub async fn spec_for(
        &self,
        it: &Item,
        league: &str,
        status: &str,
        pct: u32,
    ) -> Result<SearchSpec, String> {
        self.load_stats().await?;
        self.load_bases().await?;
        let base = self
            .bases
            .lock()
            .unwrap()
            .as_ref()
            .and_then(|b| known_base(&it.base, b));
        let guard = self.stats.lock().unwrap();
        let stats = guard.as_ref().unwrap();
        let category = trade_category(&it.class).map(str::to_string);
        let mut spec = SearchSpec {
            league: league.into(),
            status: status.into(),
            // Rares compete across every base of their class; everything else is about the exact base.
            use_base: base.is_some() && !(it.is_equipment() && it.rarity == "Rare"),
            base,
            category,
            ilvl_min: it.ilvl,
            gem_level: it.level.filter(|_| it.class.contains("Gem")),
            waystone_tier: it.waystone_tier,
            corrupted: it.corrupted.then_some(true),
            // Twice corrupted is already searched as corrupted, and Foreseeing is too rare to price by.
            states: it
                .states
                .iter()
                .map(|s| {
                    let on = !matches!(s.as_str(), "twice_corrupted" | "foreseeing");
                    (s.clone(), on)
                })
                .collect(),
            sockets_min: it.sockets.filter(|&n| n > 0),
            ..Default::default()
        };
        if it.rarity == "Unique" {
            // Unidentified: the copy text has only the base, and a base sent as the name is a 400.
            if it.unidentified {
                if spec.base.is_none() {
                    // Without the base this would price every unidentified unique in the league.
                    return Err(format!(
                        "The trade site doesn't know the base \"{}\". If a patch just added it, restart ExileKit.",
                        it.base
                    ));
                }
                spec.identified = Some(false);
            } else {
                spec.name = Some(it.name.clone());
            }
            spec.rarity = Some("unique".into());
            spec.use_base = true;
        } else if it.is_equipment() {
            spec.rarity = Some("nonunique".into());
        }
        let pdps = it.props.pdps().filter(|_| it.is_weapon());
        if let Some(p) = pdps {
            spec.pdps_min = Some((p * pct as f64 / 100.0).floor());
            spec.use_pdps = true;
        }
        if let Some(e) = it.props.edps().filter(|_| it.is_weapon()) {
            spec.edps_min = Some((e * pct as f64 / 100.0).floor());
        }
        let prefer_local = it.is_weapon() || it.is_armour();
        for m in &it.mods {
            let group = if m.kind == "rune" {
                "rune"
            } else {
                m.kind.as_str()
            };
            let mut values = m.values.clone();
            let mut found = stats.get(&stat_key(&m.text));
            if found.is_none_or(|v| v.iter().all(|e| e.group != group))
                && m.text.contains("reduced")
            {
                found = stats.get(&stat_key(&m.text.replace("reduced", "increased")));
                values.iter_mut().for_each(|v| *v = -*v);
            }
            let pick = |group: &str| {
                found?
                    .iter()
                    .filter(|e| e.group == group)
                    .min_by_key(|e| e.local != prefer_local)
            };
            let mut kind = m.kind.as_str();
            let mut entry = pick(group);
            if entry.is_none() && matches!(kind, "fractured" | "desecrated" | "crafted") {
                // No stat of its own on the trade site: explicit finds it too.
                entry = pick("explicit");
                kind = "explicit";
            }
            let Some(e) = entry else {
                spec.unmatched.push(m.text.clone());
                continue;
            };
            let value = if values.is_empty() {
                None
            } else {
                Some(values.iter().sum::<f64>() / values.len() as f64)
            };
            // A granted skill's level sets the price: search that level or higher, not a % below it.
            let min = if m.kind == "skill" {
                value
            } else {
                value.map(|v| min_for(v, pct, m.ranges.first().copied().flatten()))
            };
            // Weapon damage mods are covered by the pDPS filter; implicits/runes/enchants are fixed by the base.
            let covered = pdps.is_some()
                && m.kind == "explicit"
                && (m.text.contains("increased Physical Damage")
                    || (m.text.starts_with("Adds") && m.text.contains("Physical Damage"))
                    || m.text.contains("increased Attack Speed"));
            // A unique's mods are the same lines on every copy: only the ones whose roll can differ say anything
            // (a real range, or a corrupted value outside it). Without ranges (plain copy) all of them count.
            // A value below its range filters nothing (every normal copy beats it), so it starts unticked too.
            let rolls = it.rarity != "Unique"
                || m.ranges
                    .iter()
                    .zip(&m.values)
                    .any(|(r, v)| r.is_none_or(|(lo, hi)| (lo < hi && *v >= lo) || *v > hi));
            // A corrupted item's enchant can carry its price, and nobody can add it afterwards.
            let enabled = (matches!(
                m.kind.as_str(),
                "explicit" | "fractured" | "desecrated" | "crafted" | "skill"
            ) || (m.kind == "enchant" && it.corrupted))
                && !covered
                && rolls;
            spec.stats.push(StatFilter {
                id: e.id.clone(),
                text: m.text.clone(),
                kind: kind.to_string(),
                value,
                min,
                max: None,
                enabled,
                kinds: MOD_KINDS
                    .iter()
                    .filter_map(|k| Some((k.to_string(), pick(k)?.id.clone())))
                    .collect(),
            });
        }
        Ok(spec)
    }

    pub fn query(spec: &SearchSpec) -> Value {
        let mut type_f = serde_json::Map::new();
        if let (Some(c), false) = (&spec.category, spec.use_base) {
            type_f.insert("category".into(), json!({ "option": c }));
        }
        if let Some(r) = &spec.rarity {
            type_f.insert("rarity".into(), json!({ "option": r }));
        }
        if let (Some(l), true) = (spec.ilvl_min, spec.use_ilvl) {
            type_f.insert("ilvl".into(), json!({ "min": l }));
        }
        let mut equip = serde_json::Map::new();
        if let (Some(p), true) = (spec.pdps_min, spec.use_pdps) {
            equip.insert("pdps".into(), json!({ "min": p }));
        }
        if let (Some(p), true) = (spec.edps_min, spec.use_edps) {
            equip.insert("edps".into(), json!({ "min": p }));
        }
        if let (Some(n), true) = (spec.sockets_min, spec.use_sockets) {
            equip.insert("rune_sockets".into(), json!({ "min": n }));
        }
        let mut misc = serde_json::Map::new();
        if let Some(g) = spec.gem_level {
            misc.insert("gem_level".into(), json!({ "min": g }));
        }
        if let Some(c) = spec.corrupted {
            misc.insert("corrupted".into(), json!({ "option": c.to_string() }));
        }
        for (s, _) in spec.states.iter().filter(|(_, on)| *on) {
            misc.insert(s.clone(), json!({ "option": "true" }));
        }
        if let Some(i) = spec.identified {
            misc.insert("identified".into(), json!({ "option": i.to_string() }));
        }
        let mut map_f = serde_json::Map::new();
        if let Some(t) = spec.waystone_tier {
            map_f.insert("map_tier".into(), json!({ "min": t, "max": t }));
        }
        let stats: Vec<Value> = spec
            .stats
            .iter()
            .filter(|s| s.enabled)
            .map(|s| {
                let mut v = serde_json::Map::new();
                if let Some(m) = s.min {
                    v.insert("min".into(), json!(m));
                }
                if let Some(m) = s.max {
                    v.insert("max".into(), json!(m));
                }
                json!({ "id": s.id, "value": v, "disabled": false })
            })
            .collect();
        let mut q = json!({
            "status": { "option": spec.status },
            "stats": [{ "type": "and", "filters": stats }],
            "filters": {
                "type_filters": { "filters": type_f },
                "equipment_filters": { "filters": equip },
                "misc_filters": { "filters": misc },
                "map_filters": { "filters": map_f },
            }
        });
        if spec.use_base {
            if let Some(b) = &spec.base {
                q["type"] = json!(b);
            }
        }
        if let Some(n) = &spec.name {
            q["name"] = json!(n);
        }
        json!({ "query": q, "sort": { "price": if spec.sort_desc { "desc" } else { "asc" } } })
    }

    pub async fn search(&self, spec: &SearchSpec) -> Result<TradeResult, String> {
        let league = urlencode(&spec.league);
        let body = self
            .send(
                self.client
                    .post(format!("{API}/search/poe2/{league}"))
                    .json(&Self::query(spec)),
            )
            .await?;
        let id = body["id"].as_str().unwrap_or_default().to_string();
        let total = body["total"].as_u64().unwrap_or(0);
        let url = format!("{SITE}/{league}/{id}");
        let mut hashes: Vec<String> = body["result"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|v| v.as_str().map(str::to_string))
            .collect();
        let rest = hashes.split_off(hashes.len().min(10));
        let listings = self.fetch(&id, &hashes).await?;
        Ok(TradeResult {
            total,
            listings,
            url,
            query_id: id,
            rest,
        })
    }

    /// Fetch up to 10 listings of a search by their result hashes (the trade site's own limit per request).
    pub async fn fetch(&self, query_id: &str, hashes: &[String]) -> Result<Vec<Listing>, String> {
        if hashes.is_empty() {
            return Ok(vec![]);
        }
        if !listing_request_ok(query_id, hashes) {
            return Err("Bad trade listing request".into());
        }
        let fetched = self
            .send(
                self.client
                    .get(format!("{API}/fetch/{}?query={query_id}", hashes.join(","))),
            )
            .await?;
        Ok(fetched["result"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|r| {
                let l = &r["listing"];
                Some(Listing {
                    amount: l["price"]["amount"].as_f64()?,
                    currency: l["price"]["currency"].as_str()?.to_string(),
                    indexed: l["indexed"].as_str().map(str::to_string),
                    account: l["account"]["name"].as_str().map(str::to_string),
                    mods: listing_mods(&r["item"]),
                    id: r["id"].as_str().unwrap_or_default().to_string(),
                    instant: !l["fee"].is_null(),
                    whisper: l["whisper"].as_str().map(str::to_string),
                })
            })
            .collect())
    }
}

/// What "Show 10 more" may send back to the trade site: at most 10 hashes and ids that are URL-safe as they are.
/// PoE2 search ids are long (base64url, ~150 characters as of 2026-12-15), so the cap is generous.
fn listing_request_ok(query_id: &str, hashes: &[String]) -> bool {
    let ok = |s: &str| {
        !s.is_empty()
            && s.len() <= 1024
            && s.chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
    };
    hashes.len() <= 10 && ok(query_id) && hashes.iter().all(|h| ok(h))
}

pub fn urlencode(s: &str) -> String {
    s.bytes()
        .map(|b| match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                (b as char).to_string()
            }
            _ => format!("%{b:02X}"),
        })
        .collect()
}

/// Search minimum for a mod value: `pct`% of it, kept to the value's own decimals (1.1 -> 0.9, not 0).
/// A corrupted value above its normal range searches above that range, so it finds copies like it.
fn min_for(v: f64, pct: u32, range: Option<(f64, f64)>) -> f64 {
    if v < 0.0 || pct >= 100 {
        return v; // the roll itself: the step maths below would turn 0.3 into 0.2
    }
    let step = if v.fract() == 0.0 { 1.0 } else { 0.1 };
    let mut min = (v * pct as f64 / 100.0 / step).floor() * step;
    if let Some((_, hi)) = range.filter(|&(_, hi)| v > hi) {
        min = min.max(hi + step).min(v);
    }
    (min * 10.0).round() / 10.0
}

#[cfg(test)]
mod tests {
    #[test]
    fn min_keeps_decimals_and_corrupted_rolls() {
        assert_eq!(min_for(92.0, 90, Some((80.0, 99.0))), 82.0);
        assert_eq!(min_for(1.1, 90, None), 0.9);
        assert_eq!(min_for(64.0, 90, Some((40.0, 60.0))), 61.0); // above range: only copies above it
        assert_eq!(min_for(1.1, 90, Some((1.0, 1.0))), 1.1);
        assert_eq!(min_for(-5.0, 90, None), -5.0);
        for v in [3.0, 0.3, 1.25, 64.0] {
            assert_eq!(min_for(v, 100, Some((1.0, 2.0))), v); // 100% is the exact roll
        }
    }

    use super::*;

    #[test]
    fn known_base_strips_magic_affixes() {
        let b: std::collections::HashSet<String> = [
            "Cuirass",
            "Rusted Cuirass",
            "Chaos Orb",
            "Waystone (Tier 15)",
        ]
        .iter()
        .map(|s| s.to_string())
        .collect();
        assert_eq!(
            known_base("Rusted Cuirass of the Fox", &b).as_deref(),
            Some("Rusted Cuirass")
        );
        assert_eq!(known_base("Chaos Orb", &b).as_deref(), Some("Chaos Orb"));
        assert_eq!(
            known_base("Waystone (Tier 15)", &b).as_deref(),
            Some("Waystone (Tier 15)")
        );
        assert_eq!(known_base("Cuirassier Plate", &b), None, "whole words only");
    }

    #[test]
    fn query_shape() {
        let spec = SearchSpec {
            league: "Conquerors of Wraeclast".into(),
            status: "available".into(),
            category: Some("weapon.twomace".into()),
            rarity: Some("nonunique".into()),
            pdps_min: Some(57.0),
            use_pdps: true,
            sockets_min: Some(3),
            use_sockets: true,
            states: vec![("sanctified".into(), true), ("mirrored".into(), false)],
            stats: vec![StatFilter {
                id: "explicit.stat_1".into(),
                text: "x".into(),
                kind: "explicit".into(),
                value: Some(10.0),
                min: Some(9.0),
                max: Some(12.0),
                enabled: true,
                kinds: vec![],
            }],
            sort_desc: true,
            ..Default::default()
        };
        let q = Trade::query(&spec);
        assert_eq!(
            q["query"]["filters"]["type_filters"]["filters"]["category"]["option"],
            "weapon.twomace"
        );
        assert_eq!(
            q["query"]["filters"]["equipment_filters"]["filters"]["pdps"]["min"],
            57.0
        );
        assert_eq!(q["query"]["stats"][0]["filters"][0]["value"]["min"], 9.0);
        assert_eq!(q["query"]["stats"][0]["filters"][0]["value"]["max"], 12.0);
        assert_eq!(q["sort"]["price"], "desc");
        let misc = &q["query"]["filters"]["misc_filters"]["filters"];
        assert_eq!(misc["sanctified"]["option"], "true");
        assert!(misc.get("mirrored").is_none());
        assert_eq!(
            q["query"]["filters"]["equipment_filters"]["filters"]["rune_sockets"]["min"],
            3
        );
        // A fetched item's mods come back cleaned, in tooltip order, tagged by kind.
        // PoE2 objects (as fetched 2026-12-15) and PoE1 strings both read.
        let m = listing_mods(&json!({
            "explicitMods": [{"description": "+27% to [Lightning|Lightning] [Resistances|Resistance]", "domain": "explicit",
                "mods": [{"name": "of the Squall", "tier": "S3", "magnitudes": [{"min": "26", "max": "30"}]}]}],
            "implicitMods": ["+18% to [Fire|Fire] Resistance"],
        }));
        assert_eq!(
            m.iter()
                .map(|x| (x.kind.as_str(), x.text.as_str(), x.tier.as_deref()))
                .collect::<Vec<_>>(),
            [
                ("implicit", "+18% to Fire Resistance", None),
                ("explicit", "+27% to Lightning Resistance", Some("S3"))
            ]
        );
        assert!(q["query"].get("type").is_none());
        // A real PoE2 search id (2026-12-15) passes; anything that would change the URL does not.
        let id = "H4sIAAAAAAAAA6tWKi5JLCktVrKqVsovKMnMz1OyUkosS8zMSUzKSVWq1VEqqSxIBYp5pCaWVSo4peaUKOkopWXmlKQWgTWBpOOR-EjMosSizJJKFJOBQkBDQQAAGK--RHkAAAA";
        let h = vec!["a".repeat(64)];
        assert!(listing_request_ok(id, &h));
        assert!(!listing_request_ok("x/../y", &h) && !listing_request_ok(id, &["a,b".into()]));
        assert!(!listing_request_ok(id, &vec!["a".to_string(); 11]));
        assert_eq!(urlencode("HC Conquerors"), "HC%20Conquerors");
        assert_eq!(parse_rules("5:10:60,15:60:300"), vec![(5, 10), (15, 60)]);
    }

    #[test]
    fn local_limiter_refuses_before_server() {
        let t = Trade::new(reqwest::Client::new());
        assert!(t.take_slot().is_ok());
        assert!(t.take_slot().is_ok());
        assert!(t.take_slot().is_ok());
        assert!(t.take_slot().is_err());
    }

    #[test]
    fn granted_skill_level_is_ticked_at_its_level() {
        let t = Trade::new(reqwest::Client::new());
        let entry = |id: &str| StatEntry {
            id: id.into(),
            group: "skill".into(),
            local: false,
        };
        *t.stats.lock().unwrap() = Some(HashMap::from([(
            "grants skill: level # frostflame".to_string(),
            vec![entry("skill.frostflame")],
        )]));
        *t.bases.lock().unwrap() = Some(["Vaal Gauntlets".to_string()].into());
        let text = "Item Class: Gloves\nRarity: Unique\nBlueflame Bracers\nVaal Gauntlets\n--------\nRequires: Level 33\n--------\nItem Level: 79\n--------\nGrants Skill: Level 20 Frostflame\n--------\n100% of Fire Damage Converted to Cold Damage\n";
        let it = crate::item::parse(text).unwrap();
        let rt = tokio::runtime::Builder::new_current_thread()
            .build()
            .unwrap();
        let spec = rt
            .block_on(t.spec_for(&it, "Standard", "available", 90))
            .unwrap();
        let f = spec
            .stats
            .iter()
            .find(|f| f.id == "skill.frostflame")
            .unwrap();
        assert!(f.enabled);
        assert_eq!(f.min, Some(20.0)); // exact level, not 90% of it
    }

    #[test]
    fn a_mod_offers_every_type_the_trade_site_has() {
        let t = Trade::new(reqwest::Client::new());
        let entry = |group: &str, local: bool| StatEntry {
            id: format!("{group}.life{}", if local { "_local" } else { "" }),
            group: group.into(),
            local,
        };
        *t.stats.lock().unwrap() = Some(HashMap::from([(
            "# to maximum life".to_string(),
            vec![
                entry("pseudo", false),
                entry("implicit", false),
                entry("explicit", true),
                entry("explicit", false),
                entry("fractured", false),
            ],
        )]));
        *t.bases.lock().unwrap() = Some(["Ruby Ring".to_string()].into());
        let text = "Item Class: Rings\nRarity: Rare\nDoom Loop\nRuby Ring\n--------\nItem Level: 79\n--------\n+103 to maximum Life (fractured)\n";
        let it = crate::item::parse(text).unwrap();
        let rt = tokio::runtime::Builder::new_current_thread()
            .build()
            .unwrap();
        let spec = rt
            .block_on(t.spec_for(&it, "Standard", "available", 100))
            .unwrap();
        let f = &spec.stats[0];
        assert_eq!(
            (f.id.as_str(), f.min, f.max),
            ("fractured.life", Some(103.0), None)
        );
        let k = |a: &str, b: &str| (a.to_string(), b.to_string());
        assert_eq!(
            f.kinds,
            [
                k("explicit", "explicit.life"),
                k("implicit", "implicit.life"),
                k("fractured", "fractured.life")
            ]
        );
    }

    #[test]
    fn a_corrupted_items_enchant_is_ticked() {
        let t = Trade::new(reqwest::Client::new());
        let entry = StatEntry {
            id: "enchant.armour".into(),
            group: "enchant".into(),
            local: false,
        };
        *t.stats.lock().unwrap() = Some(HashMap::from([(
            "#% increased armour".to_string(),
            vec![entry],
        )]));
        *t.bases.lock().unwrap() = Some(["Altar Robe".to_string()].into());
        let rt = tokio::runtime::Builder::new_current_thread()
            .build()
            .unwrap();
        for (end, ticked) in [("--------\nCorrupted\n", true), ("", false)] {
            let text = format!("Item Class: Body Armours\nRarity: Rare\nX\nAltar Robe\n--------\nItem Level: 80\n--------\n{{ Corruption Enhancement — Armour }}\n24(15-25)% increased Armour\n{end}");
            let it = crate::item::parse(&text).unwrap();
            let spec = rt
                .block_on(t.spec_for(&it, "Standard", "available", 100))
                .unwrap();
            assert_eq!(spec.stats[0].enabled, ticked);
        }
    }

    #[test]
    fn unidentified_unique_searches_its_base_not_a_name() {
        let t = Trade::new(reqwest::Client::new());
        *t.stats.lock().unwrap() = Some(HashMap::new());
        *t.bases.lock().unwrap() = Some(["Diamond".to_string()].into());
        let text = "Item Class: Jewels\nRarity: Unique\nDiamond\n--------\nItem Level: 82\n--------\nUnidentified\n--------\nPlace into an allocated Jewel Socket on the Passive Skill Tree. Right click to remove from the Socket.\n";
        let it = crate::item::parse(text).unwrap();
        let rt = tokio::runtime::Builder::new_current_thread()
            .build()
            .unwrap();
        let spec = rt
            .block_on(t.spec_for(&it, "Standard", "available", 90))
            .unwrap();
        let q = Trade::query(&spec);
        assert!(q["query"].get("name").is_none());
        assert_eq!(q["query"]["type"], "Diamond");
        let f = &q["query"]["filters"];
        assert_eq!(f["type_filters"]["filters"]["rarity"]["option"], "unique");
        assert_eq!(
            f["misc_filters"]["filters"]["identified"]["option"],
            "false"
        );
        assert!(spec.unmatched.is_empty(), "help text is not a mod");
        // Unknown base: an error, not the price of every unidentified unique.
        *t.bases.lock().unwrap() = Some(["Ruby".to_string()].into());
        assert!(rt
            .block_on(t.spec_for(&it, "Standard", "available", 90))
            .is_err());
    }

    /// Live check against the real trade site: `cargo test -- --ignored live_trade`.
    #[test]
    #[ignore]
    fn live_trade() {
        let text = std::fs::read_to_string(std::env::var("EXILEKIT_SAMPLE").unwrap()).unwrap();
        let it = crate::item::parse(&text).unwrap();
        let client = reqwest::Client::builder()
            .user_agent("ExileKit-test/0.1 (+https://github.com/Rakuraihs/exilekit)")
            .build()
            .unwrap();
        let t = Trade::new(client);
        let rt = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap();
        let (spec, res) = rt.block_on(async {
            let spec = t
                .spec_for(&it, "Conquerors of Wraeclast", "available", 90)
                .await
                .unwrap();
            let res = t.search(&spec).await;
            (spec, res)
        });
        println!("{}", serde_json::to_string_pretty(&spec).unwrap());
        println!("{res:#?}");
        assert!(
            spec.unmatched.is_empty(),
            "unmatched mods: {:?}",
            spec.unmatched
        );
        let res = res.unwrap();
        assert!(res.total > 0, "no listings");
        assert!(res
            .listings
            .iter()
            .any(|l| l.amount > 0.0 && !l.currency.is_empty()));
    }
}
