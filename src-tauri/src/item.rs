//! Parses the text PoE2 puts on the clipboard (Ctrl+C or Ctrl+Alt+C) into an `Item`.
use regex::Regex;
use serde::{Deserialize, Serialize};
use std::sync::LazyLock;

#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(default)] // items are saved in settings (upgrade compare): a new field must not break old ones
pub struct Mod {
    /// Mod line without values-ranges, kind suffix and tags, e.g. "+45% to Fire Resistance".
    pub text: String,
    /// explicit | implicit | rune | enchant | crafted | fractured | desecrated
    pub kind: String,
    pub values: Vec<f64>,
    /// Roll range per value from an advanced copy, "64(40-60)" -> (40, 60), "1.1(1)" -> (1, 1); None without one.
    /// Corruption can push a unique's value outside its range.
    #[serde(default)]
    pub ranges: Vec<Option<(f64, f64)>>,
    pub tier: Option<u32>,
    /// "prefix" | "suffix" (advanced copy only)
    pub affix: Option<String>,
}

#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(default)]
pub struct Props {
    pub phys: Option<(f64, f64)>,
    pub ele: Vec<(f64, f64)>,
    pub chaos: Option<(f64, f64)>,
    pub aps: Option<f64>,
    pub crit: Option<f64>,
    pub armour: Option<f64>,
    pub evasion: Option<f64>,
    pub es: Option<f64>,
    pub block: Option<f64>,
    pub spirit: Option<f64>,
}

impl Props {
    pub fn pdps(&self) -> Option<f64> {
        let (lo, hi) = self.phys?;
        Some((lo + hi) / 2.0 * self.aps?)
    }
    pub fn edps(&self) -> Option<f64> {
        if self.ele.is_empty() {
            return None;
        }
        Some(self.ele.iter().map(|(a, b)| (a + b) / 2.0).sum::<f64>() * self.aps?)
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(default)]
pub struct Item {
    pub class: String,
    pub rarity: String,
    pub name: String,
    pub base: String,
    pub stack: Option<u32>,
    pub ilvl: Option<u32>,
    /// Gem level.
    pub level: Option<u32>,
    pub quality: Option<u32>,
    /// Rune/augment sockets ("Sockets: S S S" -> 3).
    pub sockets: Option<u32>,
    pub waystone_tier: Option<u32>,
    pub corrupted: bool,
    /// Other special states, by their trade filter id: twice_corrupted, sanctified, mirrored, foreseeing, mutated.
    pub states: Vec<String>,
    pub unidentified: bool,
    pub props: Props,
    pub mods: Vec<Mod>,
}

impl Item {
    pub fn is_equipment(&self) -> bool {
        trade_category(&self.class).is_some_and(|c| {
            c.starts_with("weapon")
                || c.starts_with("armour")
                || c.starts_with("accessory")
                || c == "jewel"
        })
    }
    pub fn is_weapon(&self) -> bool {
        trade_category(&self.class).is_some_and(|c| c.starts_with("weapon"))
    }
    pub fn is_armour(&self) -> bool {
        trade_category(&self.class).is_some_and(|c| c.starts_with("armour"))
    }
}

static RE_RANGE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(\d+(?:\.\d+)?)\([^)]*\)").unwrap());
static RE_NUM: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"-?\d+(?:\.\d+)?").unwrap());
static RE_TAG: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\[(?:[^|\]]+\|)?([^\]]+)\]").unwrap());
static RE_SUFFIX: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"\s*\((implicit|enchant|rune|augment|crafted|fractured|desecrated)\)\s*$").unwrap()
});
static RE_TIER: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\(Tier: (\d+)\)").unwrap());
static RE_VALUE_RANGE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(-?\d+(?:\.\d+)?)(?:\((-?\d+(?:\.\d+)?)(?:-(-?\d+(?:\.\d+)?))?\))?").unwrap()
});
static RE_RANGE_PAIR: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(\d+(?:\.\d+)?)-(\d+(?:\.\d+)?)").unwrap());

fn num(s: &str) -> Option<f64> {
    RE_NUM
        .find(&s.replace(',', ""))
        .and_then(|m| m.as_str().parse().ok())
}

fn ranges(s: &str) -> Vec<(f64, f64)> {
    RE_RANGE_PAIR
        .captures_iter(s)
        .filter_map(|c| Some((c[1].parse().ok()?, c[2].parse().ok()?)))
        .collect()
}

/// Clean a mod line: drop advanced-copy ranges "45(40-49)" -> "45", tags "[A|B]" -> "B", kind suffix.
pub fn clean_mod(line: &str) -> (String, Option<String>) {
    let line = line
        .trim_end()
        .trim_end_matches("— Unscalable Value")
        .trim_end();
    let mut s = RE_TAG.replace_all(line, "$1").to_string();
    s = RE_RANGE.replace_all(&s, "$1").to_string();
    let kind = RE_SUFFIX.captures(&s).map(|c| c[1].to_string());
    if kind.is_some() {
        s = RE_SUFFIX.replace(&s, "").to_string();
    }
    let kind = kind.map(|k| {
        if k == "augment" {
            "rune".to_string()
        } else {
            k
        }
    });
    (s.trim().to_string(), kind)
}

const PROPERTY_PREFIXES: &[&str] = &[
    "Quality:",
    "Physical Damage:",
    "Fire Damage:",
    "Cold Damage:",
    "Lightning Damage:",
    "Chaos Damage:",
    "Elemental Damage:",
    "Critical Hit Chance:",
    "Attacks per Second:",
    "Armour:",
    "Evasion Rating:",
    "Energy Shield:",
    "Block chance:",
    "Chance to Block:",
    "Spirit:",
    "Reload Time:",
    "Waystone Tier:",
    "Stack Size:",
    "Item Level:",
    "Level:",
    "Requirements:",
    "Sockets:",
    "Requires:",
    "Note:",
    "Charm Slots:",
    "Limited to:",
    // Help text on jewels and flasks, not mods.
    "Place into ",
    "Right click to ",
    "Radius:",
    "Cost:",
    "Cast Time:",
    "Experience:",
    "Area Level:",
    "Charges",
];

pub fn parse(text: &str) -> Option<Item> {
    let text = text.replace('\r', "");
    let sections: Vec<Vec<&str>> = text
        .split("--------")
        .map(|s| {
            s.lines()
                .map(str::trim)
                .filter(|l| !l.is_empty())
                .collect::<Vec<_>>()
        })
        .filter(|s| !s.is_empty())
        .collect();
    let head = sections.first()?;
    let mut it = Item::default();
    let mut names = Vec::new();
    for l in head {
        if let Some(v) = l.strip_prefix("Item Class:") {
            it.class = v.trim().to_string();
        } else if let Some(v) = l.strip_prefix("Rarity:") {
            it.rarity = v.trim().to_string();
        } else {
            names.push(*l);
        }
    }
    if it.rarity.is_empty() {
        return None;
    }
    match (it.rarity.as_str(), names.as_slice()) {
        ("Rare" | "Unique", [n, b, ..]) => {
            it.name = n.to_string();
            it.base = b.to_string();
        }
        (_, [n, ..]) => {
            it.name = n.to_string();
            it.base = n.to_string();
        }
        _ => return None,
    }

    let mut after_ilvl = false;
    for sec in &sections[1..] {
        if sec[0].starts_with("Requirements") {
            continue;
        }
        let mut header: Option<(Option<String>, Option<u32>, String)> = None;
        let mut sec_has_mods = false;
        for l in sec {
            let lower = l.to_ascii_lowercase();
            if let Some(v) = l.strip_prefix("Item Level:") {
                it.ilvl = num(v).map(|n| n as u32);
                after_ilvl = true;
                continue;
            }
            if let Some(v) = l.strip_prefix("Stack Size:") {
                let first = v.split('/').next().unwrap_or("");
                it.stack = num(first).map(|n| n as u32);
                continue;
            }
            if let Some(v) = l.strip_prefix("Level:") {
                if it.level.is_none() {
                    it.level = num(v).map(|n| n as u32);
                }
                continue;
            }
            if let Some(v) = l.strip_prefix("Quality:") {
                it.quality = num(v).map(|n| n as u32);
                continue;
            }
            if let Some(v) = l.strip_prefix("Sockets:") {
                it.sockets = Some(v.split_whitespace().count() as u32);
                continue;
            }
            if let Some(v) = l.strip_prefix("Waystone Tier:") {
                it.waystone_tier = num(v).map(|n| n as u32);
                continue;
            }
            if let Some(v) = l.strip_prefix("Physical Damage:") {
                it.props.phys = ranges(v).first().copied();
                continue;
            }
            if let Some(v) = l
                .strip_prefix("Fire Damage:")
                .or_else(|| l.strip_prefix("Cold Damage:"))
                .or_else(|| l.strip_prefix("Lightning Damage:"))
                .or_else(|| l.strip_prefix("Elemental Damage:"))
            {
                it.props.ele.extend(ranges(v));
                continue;
            }
            if let Some(v) = l.strip_prefix("Chaos Damage:") {
                it.props.chaos = ranges(v).first().copied();
                continue;
            }
            if let Some(v) = l.strip_prefix("Attacks per Second:") {
                it.props.aps = num(v);
                continue;
            }
            if let Some(v) = l.strip_prefix("Critical Hit Chance:") {
                it.props.crit = num(v);
                continue;
            }
            if let Some(v) = l.strip_prefix("Armour:") {
                it.props.armour = num(v);
                continue;
            }
            if let Some(v) = l.strip_prefix("Evasion Rating:") {
                it.props.evasion = num(v);
                continue;
            }
            if let Some(v) = l.strip_prefix("Energy Shield:") {
                it.props.es = num(v);
                continue;
            }
            if let Some(v) = l
                .strip_prefix("Block chance:")
                .or_else(|| l.strip_prefix("Chance to Block:"))
            {
                it.props.block = num(v);
                continue;
            }
            if let Some(v) = l.strip_prefix("Spirit:") {
                it.props.spirit = num(v);
                continue;
            }
            if *l == "Corrupted" {
                it.corrupted = true;
                continue;
            }
            if let Some(state) = match *l {
                "Twice Corrupted" => Some("twice_corrupted"),
                "Sanctified" => Some("sanctified"),
                "Mirrored" => Some("mirrored"),
                "Foreseeing" => Some("foreseeing"),
                _ => None,
            } {
                it.corrupted |= state == "twice_corrupted";
                it.states.push(state.into());
                continue;
            }
            // Say what the mod headers already say; not mods.
            if matches!(*l, "Fractured Item" | "Desecrated Item" | "Crafted Item") {
                continue;
            }
            if *l == "Unidentified" {
                it.unidentified = true;
                continue;
            }
            if l.starts_with('{') && l.ends_with('}') {
                let word = l[1..]
                    .split_whitespace()
                    .next()
                    .map(str::to_ascii_lowercase);
                let tier = RE_TIER.captures(l).and_then(|c| c[1].parse().ok());
                // A Cultivated Vaal Unique: its swapped mod is a normal explicit on the trade site.
                if word.as_deref() == Some("vaal") && !it.states.iter().any(|s| s == "mutated") {
                    it.states.push("mutated".into());
                }
                let (affix, kind) = match word.as_deref() {
                    // "Corruption Enhancement", "Enhancement" (instilled): enchants on the trade site.
                    Some("corruption" | "enhancement") => (None, "enchant"),
                    Some("prefix") => (Some("prefix".into()), "explicit"),
                    Some("suffix") => (Some("suffix".into()), "explicit"),
                    Some("implicit") => (None, "implicit"),
                    Some("desecrated") => (None, "desecrated"),
                    Some("fractured") => (None, "fractured"),
                    Some("crafted") => (None, "crafted"),
                    Some("rune") => (None, "rune"),
                    Some("enchant") => (None, "enchant"),
                    _ => (None, "explicit"),
                };
                header = Some((affix, tier, kind.to_string()));
                sec_has_mods = true;
                continue;
            }
            if !after_ilvl
                || PROPERTY_PREFIXES.iter().any(|p| l.starts_with(p))
                // "Grants Skill: Level 11 X" is a trade "skill" stat; other "Grants Skill" lines stay skipped.
                || (lower.starts_with("grants skill") && !lower.starts_with("grants skill: level"))
            {
                continue;
            }
            if it.rarity == "Unique" && !sec_has_mods && l.starts_with('"') {
                continue; // flavour text
            }
            let (clean, suffix_kind) = clean_mod(l);
            let values: Vec<f64> = RE_NUM
                .find_iter(&clean)
                .filter_map(|m| m.as_str().parse().ok())
                .collect();
            let tagless = RE_TAG.replace_all(l, "$1");
            let mut ranges: Vec<Option<(f64, f64)>> = RE_VALUE_RANGE
                .captures_iter(&tagless)
                .map(|c| {
                    let lo: f64 = c.get(2)?.as_str().parse().ok()?;
                    let hi = c.get(3).and_then(|m| m.as_str().parse().ok()).unwrap_or(lo);
                    Some((lo.min(hi), lo.max(hi)))
                })
                .collect();
            ranges.resize(values.len(), None);
            let (affix, tier, hkind) = header.clone().unwrap_or((None, None, "explicit".into()));
            it.mods.push(Mod {
                text: clean,
                kind: if lower.starts_with("grants skill: level") {
                    "skill".into()
                } else {
                    suffix_kind.unwrap_or(hkind)
                },
                values,
                ranges,
                tier,
                affix,
            });
        }
    }
    Some(it)
}

/// Normalised stat text used to match trade stat entries: numbers -> '#', no '+', lower case.
pub fn stat_key(text: &str) -> String {
    let s = RE_NUM
        .replace_all(text, "#")
        .replace('+', "")
        .to_ascii_lowercase();
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Item class (from the copy text) -> trade2 category id.
pub fn trade_category(class: &str) -> Option<&'static str> {
    let c = class.to_ascii_lowercase();
    let table: &[(&str, &str)] = &[
        ("two hand mace", "weapon.twomace"),
        ("one hand mace", "weapon.onemace"),
        ("two hand sword", "weapon.twosword"),
        ("one hand sword", "weapon.onesword"),
        ("two hand axe", "weapon.twoaxe"),
        ("one hand axe", "weapon.oneaxe"),
        ("quarterstave", "weapon.warstaff"),
        ("crossbow", "weapon.crossbow"),
        ("bow", "weapon.bow"),
        ("spear", "weapon.spear"),
        ("flail", "weapon.flail"),
        ("claw", "weapon.claw"),
        ("dagger", "weapon.dagger"),
        ("wand", "weapon.wand"),
        ("sceptre", "weapon.sceptre"),
        ("stave", "weapon.staff"),
        ("talisman", "weapon.talisman"),
        ("helmet", "armour.helmet"),
        ("body armour", "armour.chest"),
        ("glove", "armour.gloves"),
        ("boot", "armour.boots"),
        ("quiver", "armour.quiver"),
        ("buckler", "armour.buckler"),
        ("shield", "armour.shield"),
        ("foci", "armour.focus"),
        ("amulet", "accessory.amulet"),
        ("belt", "accessory.belt"),
        ("ring", "accessory.ring"),
        ("jewel", "jewel"),
        ("life flask", "flask.life"),
        ("mana flask", "flask.mana"),
        ("charm", "flask.charm"),
        ("waystone", "map.waystone"),
        ("tablet", "map.tablet"),
        ("relic", "sanctum.relic"),
        ("support gem", "gem.supportgem"),
        ("skill gem", "gem.activegem"),
        ("meta gem", "gem.metagem"),
    ];
    table.iter().find(|(k, _)| c.contains(k)).map(|(_, v)| *v)
}

#[cfg(test)]
mod tests {
    use super::*;

    const RARE_MACE: &str = "Item Class: Two Hand Maces\nRarity: Rare\nDoom Crusher\nTemple Maul\n--------\nPhysical Damage: 35-72 (augmented)\nFire Damage: 5-9 (augmented)\nCritical Hit Chance: 5.00%\nAttacks per Second: 1.20\n--------\nRequirements:\nLevel: 33\nStr: 76\n--------\nItem Level: 35\n--------\n+12 to Strength (implicit)\n--------\n45% increased Physical Damage\nAdds 5 to 9 Fire Damage\n+12% to Fire Resistance\n--------\nCorrupted\n";

    const ADVANCED: &str = "Item Class: Rings\nRarity: Rare\nHate Loop\nRuby Ring\n--------\nItem Level: 80\n--------\n{ Implicit Modifier — Elemental, Fire, Resistance }\n+25(20-30)% to Fire Resistance (implicit)\n--------\n{ Prefix Modifier \"Vigorous\" (Tier: 3) — Life }\n+92(80-99) to maximum Life\n{ Suffix Modifier \"of the Whelpling\" (Tier: 8) — Elemental, Cold, Resistance }\n+12(11-15)% to Cold Resistance\n";

    #[test]
    fn parses_rare_weapon() {
        let it = parse(RARE_MACE).unwrap();
        assert_eq!(it.class, "Two Hand Maces");
        assert_eq!(
            (it.name.as_str(), it.base.as_str()),
            ("Doom Crusher", "Temple Maul")
        );
        assert_eq!(it.ilvl, Some(35));
        assert!(it.corrupted);
        assert_eq!(it.props.phys, Some((35.0, 72.0)));
        assert!((it.props.pdps().unwrap() - 64.2).abs() < 0.01);
        assert_eq!(it.mods.len(), 4);
        assert_eq!(it.mods[0].kind, "implicit");
        assert_eq!(it.mods[0].text, "+12 to Strength");
        assert_eq!(it.mods[2].values, vec![5.0, 9.0]);
        assert!(it.is_weapon());
    }

    #[test]
    fn parses_advanced_copy() {
        let it = parse(ADVANCED).unwrap();
        assert_eq!(it.mods.len(), 3);
        assert_eq!(it.mods[0].kind, "implicit");
        assert_eq!(it.mods[0].values, vec![25.0]);
        assert_eq!(it.mods[1].text, "+92 to maximum Life");
        assert_eq!(it.mods[1].tier, Some(3));
        assert_eq!(it.mods[1].affix.as_deref(), Some("prefix"));
        assert_eq!(it.mods[2].affix.as_deref(), Some("suffix"));
    }

    #[test]
    fn special_headers_and_states() {
        let it = parse("Item Class: Body Armours\nRarity: Unique\nX\nAltar Robe\n--------\nItem Level: 80\n--------\n{ Corruption Enhancement — Armour }\n24(15-25)% increased Armour\n--------\n{ Vaal Unique Modifier — Gem, Curse }\n+3(3-5) to Level of all Curse Skills\n{ Fractured Crafted Prefix Modifier \"B\" (Tier: 1) }\n+20% to Maximum Quality — Unscalable Value\n--------\nFractured Item\n--------\nSanctified\n--------\nTwice Corrupted\n").unwrap();
        let kinds: Vec<&str> = it.mods.iter().map(|m| m.kind.as_str()).collect();
        assert_eq!(kinds, ["enchant", "explicit", "fractured"]);
        assert_eq!(it.states, ["mutated", "sanctified", "twice_corrupted"]);
        assert!(it.corrupted);
    }

    #[test]
    fn unique_roll_ranges_and_corrupted_values() {
        let text = "Item Class: Amulets\nRarity: Unique\nSurefooted Sigil\nJade Amulet\n--------\nRequires: Level 8\n--------\nItem Level: 68\n--------\n{ Implicit Modifier \u{2014} Attribute }\n+15(10-15) to Dexterity\n--------\n{ Unique Modifier \u{2014} Life }\n+64(40-60) to maximum Life\n{ Unique Modifier \u{2014} Attribute }\n+9(10-15) to Dexterity\n{ Unique Modifier }\n+1.1(1) metres to Dodge Roll distance\n{ Unique Modifier }\n42(50)% increased Evasion Rating if you've Dodge Rolled Recently\n{ Unique Modifier }\nSkills which leap into the air grant Agility when you land \u{2014} Unscalable Value\n--------\nNatural grace is born, not earned.\n--------\nCorrupted\n";
        let it = parse(text).unwrap();
        assert!(it.corrupted);
        let m = |t: &str| it.mods.iter().find(|m| m.text == t).unwrap();
        assert_eq!(m("+64 to maximum Life").ranges, vec![Some((40.0, 60.0))]);
        assert_eq!(m("+9 to Dexterity").ranges, vec![Some((10.0, 15.0))]);
        assert_eq!(
            m("+1.1 metres to Dodge Roll distance").ranges,
            vec![Some((1.0, 1.0))]
        );
        let leap = m("Skills which leap into the air grant Agility when you land");
        assert!(leap.values.is_empty() && leap.ranges.is_empty());
        // A plain copy has no ranges; values still line up.
        let plain = parse(&text.replace("(40-60)", "")).unwrap();
        assert_eq!(
            plain
                .mods
                .iter()
                .find(|m| m.text == "+64 to maximum Life")
                .unwrap()
                .ranges,
            vec![None]
        );
    }

    #[test]
    fn parses_sockets_and_granted_skill() {
        let t = "Item Class: Two Hand Maces\nRarity: Unique\nTidebreaker\nPointed Maul\n--------\nQuality: +20% (augmented)\nPhysical Damage: 242-363 (augmented)\n--------\nRequires: Level 45, 80 Str\n--------\nSockets: S S S \n--------\nItem Level: 45\n--------\n54% increased Physical Damage (rune)\n--------\nGrants Skill: Level 11 Anchor Drop\n--------\n{ Unique Modifier \u{2014} Attack }\n+3(2-3) to Level of all Melee Skills\n--------\nCorrupted\n";
        let it = parse(t).unwrap();
        assert_eq!(it.sockets, Some(3));
        let skill = it.mods.iter().find(|m| m.kind == "skill").unwrap();
        assert_eq!(skill.text, "Grants Skill: Level 11 Anchor Drop");
        assert_eq!(skill.values, vec![11.0]);
        assert_eq!(stat_key(&skill.text), "grants skill: level # anchor drop");
        assert!(it.mods.iter().any(|m| m.kind == "rune"));
    }

    #[test]
    fn parses_currency_and_gem() {
        let c = parse("Item Class: Stackable Currency\nRarity: Currency\nExalted Orb\n--------\nStack Size: 1,234/5,000\n--------\nAugments a Rare item\n").unwrap();
        assert_eq!((c.name.as_str(), c.stack), ("Exalted Orb", Some(1234)));
        assert!(c.mods.is_empty());
        let g = parse("Item Class: Uncut Skill Gems\nRarity: Currency\nUncut Skill Gem\n--------\nLevel: 14\n--------\nCreates a Skill Gem\n").unwrap();
        assert_eq!(g.level, Some(14));
    }

    #[test]
    fn stat_keys_match_trade_text() {
        assert_eq!(stat_key("+92 to maximum Life"), "# to maximum life");
        assert_eq!(stat_key("+#% to Fire Resistance"), "#% to fire resistance");
        assert_eq!(
            stat_key("Adds 5 to 9.5 Fire Damage"),
            "adds # to # fire damage"
        );
        assert_eq!(trade_category("Quarterstaves"), Some("weapon.warstaff"));
        assert_eq!(trade_category("Crossbows"), Some("weapon.crossbow"));
        assert_eq!(trade_category("Bows"), Some("weapon.bow"));
        assert_eq!(trade_category("Rings"), Some("accessory.ring"));
        assert_eq!(parse("garbage"), None);
    }
}
