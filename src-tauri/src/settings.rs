//! User settings, saved as JSON in the app config folder. Unknown/missing fields fall back to defaults.
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct SavedSearch {
    pub id: String,
    pub name: String,
    pub url: String,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Alert {
    pub id: String,
    /// "<category type>/<item id>"
    pub key: String,
    pub name: String,
    /// above | below (price in exalted) | rise | drop (24h change in %)
    pub rule: String,
    pub value: f64,
    #[serde(default = "yes")]
    pub enabled: bool,
    #[serde(default)]
    pub last_fired: Option<i64>,
}

fn yes() -> bool {
    true
}

/// Every hotkey action: id -> (label shown in Settings, screen it belongs to, default accelerator).
/// Defaults follow poe2mt.com where it has the same feature.
pub const ACTIONS: &[(&str, &str, &str, &str)] = &[
    (
        "price_check",
        "Price check hovered item",
        "Price Checker",
        "Ctrl+E",
    ),
    ("economy", "Open Economy", "Economy", "Ctrl+CapsLock"),
    (
        "trade_link",
        "Open hovered item on the trade site",
        "Trade Links",
        "Ctrl+Alt+E",
    ),
    ("movers", "Open Market Movers", "Market Movers", ""),
    (
        "show_app",
        "Show / hide ExileKit",
        "General",
        "Ctrl+Shift+Space",
    ),
];

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct Settings {
    pub league: String,
    pub hotkeys: BTreeMap<String, String>,
    /// trade2 status filter: available | securable | online | onlineleague | any
    pub trade_status: String,
    /// Mod filter minimum, % of the item's own roll.
    pub stat_min_pct: u32,
    /// cursor | fixed
    pub popup_mode: String,
    pub popup_pos: Option<(i32, i32)>,
    pub restore_clipboard: bool,
    /// Copy with Ctrl+Alt+C (roll ranges and mod tiers) instead of Ctrl+C. Off by default: the game pins the
    /// hovered item's tooltip open when it sees Alt.
    pub advanced_copy: bool,
    pub hotkeys_only_in_game: bool,
    pub close_to_tray: bool,
    pub watch: Vec<String>,
    pub alerts: Vec<Alert>,
    pub saved_searches: Vec<SavedSearch>,
    pub currency_display: String,
    /// Rebuild every profile's price filters whenever prices update.
    pub filter_auto: bool,
    /// Price-filter profiles (e.g. one per build), each with its own filters and tiers.
    pub filter_profiles: Vec<FilterProfile>,
    /// The game's filter folder as the user picked it; empty = find it under Documents.
    pub filter_dir: String,
    /// Main window zoom (1.0 = 100%); 0 = automatic by screen width.
    pub ui_scale: f64,
    /// Waystone mods the user marked as bad for their build, by mod text with numbers as '#'.
    pub waystone_bad: Vec<String>,
    /// The user's own gear for upgrade compare, by slot ("Weapon", "Helmets", "Rings", ...); rings keep two.
    #[serde(deserialize_with = "lenient_items")]
    pub my_items: BTreeMap<String, Vec<crate::item::Item>>,
    /// Show a small overlay (and a sound) when someone whispers to buy from you; read from the game's Client.txt.
    pub whisper_alerts: bool,
    /// Where the whisper overlay was last moved to; None = top centre of the main screen.
    pub whisper_pos: Option<(i32, i32)>,
    /// Settings-format revision; `load` upgrades older files once. Missing in a file = 0.
    #[serde(default)]
    pub rev: u32,
}

/// 1: every filter profile covers every item (a General tier from 0). 2: the mod filter minimum is the item's exact roll.
pub const REV: u32 = 2;

/// A set of the user's filters that share one price-tier setup.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct FilterProfile {
    pub name: String,
    /// File names in the game's filter folder that get an ExileKit price copy.
    pub sources: Vec<String>,
    /// Price-filter tiers: price floor and look of each.
    pub tiers: Vec<Tier>,
    /// Category types (poe.ninja "type") left out.
    pub skip: Vec<String>,
    /// FilterBlade-style strictness: "" = off (every item the tiers cover is shown), "auto" = the source filter's own
    /// level, "0" (Soft) - "6" (Uber Plus Strict).
    pub strict: String,
    /// Minimap icon shape per category type; the tier sets the icon's colour and size. Missing: the tier's shape.
    #[serde(default = "default_shapes")]
    pub shapes: BTreeMap<String, String>,
}

/// One shape per kind of drop: uniques a star, gems a triangle, augments a diamond, each league mechanic its own.
pub fn default_shapes() -> BTreeMap<String, String> {
    [
        ("Currency", "Circle"),
        ("Fragments", "Square"),
        ("Abyss", "Moon"),
        ("UncutGems", "Triangle"),
        ("LineageSupportGems", "Triangle"),
        ("Essences", "Raindrop"),
        ("SoulCores", "Diamond"),
        ("Runes", "Diamond"),
        ("Idols", "UpsideDownHouse"),
        ("Ritual", "Kite"),
        ("Expedition", "Pentagon"),
        ("Delirium", "Cross"),
        ("Breach", "Hexagon"),
        ("Verisium", "Pentagon"),
        ("Forgemarks", "Square"),
        ("PrecursorTablets", "Square"),
        ("UniqueWeapons", "Star"),
        ("UniqueArmours", "Star"),
        ("UniqueAccessories", "Star"),
        ("UniqueFlasks", "Star"),
        ("UniqueCharms", "Star"),
        ("UniqueJewels", "Star"),
        ("UniqueSanctumRelics", "Star"),
        ("UniqueTablets", "Star"),
    ]
    .into_iter()
    .map(|(k, v)| (k.to_string(), v.to_string()))
    .collect()
}

impl Default for FilterProfile {
    fn default() -> Self {
        Self {
            name: "My builds".into(),
            sources: Vec::new(),
            tiers: default_tiers(),
            skip: Vec::new(),
            strict: String::new(),
            shapes: default_shapes(),
        }
    }
}

/// One price-filter tier: items worth at least `min` (in `unit`) get this look.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct Tier {
    pub name: String,
    /// Price floor in `unit`. A Divine floor follows the Divine price, so "1 div" stays 1 Divine.
    pub min: f64,
    /// ex | div
    pub unit: String,
    /// poe.ninja category type this tier belongs to; "" = the default ladder, used by every category without its own.
    pub cat: String,
    pub font: u8,
    pub text: [u8; 4],
    pub border: [u8; 4],
    pub bg: [u8; 4],
    /// 0 = no sound, else the game's alert sound 1-16.
    pub sound: u8,
    pub volume: u16,
    /// Sound file in the game's filter folder (CustomAlertSound); replaces `sound` when set.
    pub custom_sound: String,
    /// Beam colour, "" = no beam.
    pub beam: String,
    pub beam_temp: bool,
    /// Minimap icon size 0 (large) - 2 (small), -1 = no icon.
    pub icon_size: i8,
    pub icon_color: String,
    pub icon_shape: String,
}

impl Tier {
    /// The floor in exalted at `ex_per_div`.
    pub fn floor_ex(&self, ex_per_div: f64) -> f64 {
        if self.unit == "div" {
            self.min * ex_per_div
        } else {
            self.min
        }
    }
}

impl Default for Tier {
    fn default() -> Self {
        Self {
            name: "New tier".into(),
            min: 1.0,
            unit: "ex".into(),
            cat: String::new(),
            font: 40,
            text: [255, 255, 255, 255],
            border: [255, 255, 255, 255],
            bg: [40, 40, 40, 240],
            sound: 0,
            volume: 300,
            custom_sound: String::new(),
            beam: String::new(),
            beam_temp: false,
            icon_size: -1,
            icon_color: "White".into(),
            icon_shape: "Circle".into(),
        }
    }
}

/// The bottom tier: from 0, so every priced item reaches it, and it also catches every currency, unique and gem
/// poe.ninja has no usable price for. Quiet: no sound, beam or map icon.
pub fn bottom_tier() -> Tier {
    Tier {
        name: "Everything else".into(),
        min: 0.0,
        font: 34,
        text: [200, 200, 200, 255],
        border: [90, 90, 90, 255],
        bg: [20, 20, 20, 220],
        ..Default::default()
    }
}

/// The default ladder: four Divine ranges and three Exalted ranges, louder and brighter as the price climbs, and the
/// bottom tier under them.
pub fn default_tiers() -> Vec<Tier> {
    type Rgb = [u8; 4];
    #[allow(clippy::type_complexity)]
    let rows: [(
        &str,
        f64,
        &str,
        u8,
        Rgb,
        Rgb,
        Rgb,
        u8,
        &str,
        bool,
        i8,
        &str,
        &str,
    ); 7] = [
        // Summit Pastel, the default theme (the UI's Themes restyle it in one click).
        (
            "Mirror tier",
            50.0,
            "div",
            45,
            [27, 21, 48, 255],
            [255, 255, 255, 255],
            [255, 119, 168, 255],
            6,
            "Pink",
            false,
            0,
            "Pink",
            "Star",
        ),
        (
            "Huge",
            10.0,
            "div",
            45,
            [255, 119, 168, 255],
            [255, 119, 168, 255],
            [27, 21, 48, 255],
            6,
            "Pink",
            false,
            0,
            "Pink",
            "Diamond",
        ),
        (
            "Big",
            5.0,
            "div",
            45,
            [183, 156, 255, 255],
            [183, 156, 255, 255],
            [42, 31, 79, 255],
            1,
            "Purple",
            false,
            0,
            "Purple",
            "Star",
        ),
        (
            "Divine+",
            1.0,
            "div",
            44,
            [92, 225, 230, 255],
            [92, 225, 230, 255],
            [29, 42, 79, 255],
            1,
            "Cyan",
            false,
            1,
            "Cyan",
            "Triangle",
        ),
        (
            "Good",
            30.0,
            "ex",
            42,
            [166, 240, 198, 255],
            [95, 191, 143, 255],
            [27, 36, 64, 255],
            2,
            "Green",
            true,
            1,
            "Green",
            "Triangle",
        ),
        (
            "Decent",
            10.0,
            "ex",
            40,
            [214, 209, 245, 255],
            [107, 100, 150, 255],
            [23, 29, 51, 255],
            2,
            "",
            false,
            2,
            "Purple",
            "Circle",
        ),
        (
            "Worth a look",
            3.0,
            "ex",
            38,
            [176, 171, 212, 255],
            [77, 72, 112, 255],
            [20, 24, 41, 255],
            0,
            "",
            false,
            2,
            "Grey",
            "Circle",
        ),
    ];
    rows.iter()
        .map(
            |&(
                name,
                min,
                unit,
                font,
                text,
                border,
                bg,
                sound,
                beam,
                beam_temp,
                icon_size,
                color,
                shape,
            )| Tier {
                name: name.into(),
                min,
                unit: unit.into(),
                font,
                text,
                border,
                bg,
                sound,
                volume: if sound == 2 { 200 } else { 300 },
                beam: beam.into(),
                beam_temp,
                icon_size,
                icon_color: color.into(),
                icon_shape: shape.into(),
                ..Default::default()
            },
        )
        .chain([bottom_tier()])
        .collect()
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            league: "Conquerors of Wraeclast".into(),
            hotkeys: ACTIONS
                .iter()
                .map(|(id, _, _, k)| (id.to_string(), k.to_string()))
                .collect(),
            trade_status: "available".into(),
            stat_min_pct: 100,
            popup_mode: "cursor".into(),
            popup_pos: None,
            restore_clipboard: true,
            advanced_copy: false,
            hotkeys_only_in_game: true,
            close_to_tray: true,
            watch: Vec::new(),
            alerts: Vec::new(),
            saved_searches: Vec::new(),
            currency_display: "adaptive".into(),
            filter_auto: false,
            filter_profiles: vec![FilterProfile::default()],
            ui_scale: 0.0,
            waystone_bad: Vec::new(),
            my_items: BTreeMap::new(),
            whisper_alerts: true,
            whisper_pos: None,
            filter_dir: String::new(),
            rev: REV,
        }
    }
}

/// A saved item that no longer parses is dropped on its own; it must never reset the whole settings file.
fn lenient_items<'de, D: serde::Deserializer<'de>>(
    d: D,
) -> Result<BTreeMap<String, Vec<crate::item::Item>>, D::Error> {
    let serde_json::Value::Object(raw) = serde_json::Value::deserialize(d)? else {
        return Ok(BTreeMap::new());
    };
    Ok(raw
        .into_iter()
        .filter_map(|(k, v)| match v {
            serde_json::Value::Array(v) => Some((
                k,
                v.into_iter()
                    .filter_map(|i| serde_json::from_value(i).ok())
                    .collect(),
            )),
            _ => None,
        })
        .collect())
}

impl Settings {
    pub fn load(path: &Path) -> Self {
        let mut s: Settings = std::fs::read_to_string(path)
            .ok()
            .and_then(|t| serde_json::from_str(&t).ok())
            .unwrap_or_default();
        for (id, _, _, k) in ACTIONS {
            s.hotkeys
                .entry(id.to_string())
                .or_insert_with(|| k.to_string());
        }
        if s.rev < 1 {
            for p in &mut s.filter_profiles {
                if !p.tiers.iter().any(|t| t.cat.is_empty() && t.min <= 0.0) {
                    p.tiers.push(bottom_tier());
                }
            }
        }
        // 90 was the old default; any other value was picked by the user.
        if s.rev < 2 && s.stat_min_pct == 90 {
            s.stat_min_pct = 100;
        }
        s.rev = REV;
        s
    }

    /// Write to a temp file, then rename, so a crash mid-write never leaves a half file.
    pub fn save(&self, path: &Path) -> std::io::Result<()> {
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir)?;
        }
        let tmp: PathBuf = path.with_extension("json.tmp");
        std::fs::write(&tmp, serde_json::to_vec_pretty(self)?)?;
        std::fs::rename(tmp, path)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip_and_defaults() {
        let dir = std::env::temp_dir().join(format!("exilekit-test-{}", std::process::id()));
        let p = dir.join("settings.json");
        let mut s = Settings::default();
        s.watch.push("Currency/divine".into());
        s.save(&p).unwrap();
        assert_eq!(Settings::load(&p), s);
        std::fs::write(&p, r#"{"league":"Standard"}"#).unwrap();
        let l = Settings::load(&p);
        assert_eq!(l.league, "Standard");
        assert_eq!(l.hotkeys["price_check"], "Ctrl+E");
        // Saved gear from an older/newer version: missing fields default, an unreadable item is dropped alone.
        std::fs::write(&p, r#"{"league":"Standard","my_items":{"Rings":[{"name":"Old Ring","mods":[{"text":"+1 to Life"}]},{"name":7},"x"],"Bad":5}}"#).unwrap();
        let l = Settings::load(&p);
        assert_eq!(l.league, "Standard");
        assert_eq!(l.my_items["Rings"].len(), 1);
        assert_eq!(l.my_items["Rings"][0].name, "Old Ring");
        // A file from before rev 1 gets the bottom tier once; a rev 1 file where the user removed it stays as it is.
        let one = r#"{"filter_profiles":[{"name":"A","tiers":[{"name":"Big","min":5,"unit":"div"}]}]PLACEHOLDER}"#;
        std::fs::write(&p, one.replace("PLACEHOLDER", "")).unwrap();
        let l = Settings::load(&p);
        assert_eq!(l.rev, REV);
        assert_eq!(
            l.filter_profiles[0].strict, "",
            "strictness is off until picked"
        );
        let t = &l.filter_profiles[0].tiers;
        assert_eq!(
            (t.len(), t[1].min, t[1].name.as_str()),
            (2, 0.0, "Everything else")
        );
        std::fs::write(&p, one.replace("PLACEHOLDER", r#","rev":1"#)).unwrap();
        assert_eq!(Settings::load(&p).filter_profiles[0].tiers.len(), 1);
        // The old 90% default becomes the exact roll once; a picked value, or 90 picked later, stays.
        for (saved, want) in [
            (r#"{"stat_min_pct":90,"rev":1}"#, 100),
            (r#"{"stat_min_pct":80,"rev":1}"#, 80),
            (r#"{"stat_min_pct":90,"rev":2}"#, 90),
        ] {
            std::fs::write(&p, saved).unwrap();
            assert_eq!(Settings::load(&p).stat_min_pct, want);
        }
        std::fs::remove_dir_all(dir).unwrap();
    }
}
