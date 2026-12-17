//! Price-tier loot filter: ExileKit rules on top of the user's own filter, rebuilt from the hourly prices.
//! The rules only raise items worth highlighting; everything cheaper falls through to the user's rules unchanged.
//! The user's filter is only ever read: the result goes to "<name> (ExileKit).filter" next to it.

use crate::econ::Snapshot;
use crate::settings::Tier;
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::path::{Path, PathBuf};

pub const SUFFIX: &str = " (ExileKit)";
/// Exchange items traded below this (Divine per day) have placeholder prices on poe.ninja.
const MIN_VOLUME_DIV: f64 = 1.0;
/// Uniques with fewer listings than this are skipped for the same reason.
const MIN_LISTINGS: u32 = 5;
/// Gold has no price, so its pile size picks the look, climbing the General ladder from its cheapest tier.
// ponytail: fixed endgame pile sizes, per-area-level sizes if campaign gold feels too loud.
const GOLD_PILES: [u32; 3] = [0, 2000, 5000];
/// A white (normal) base is worth chancing when its most valuable unique reaches this many Divine.
const CHANCE_DIV: f64 = 1.0;
/// The top base of each gear slot, from game data (`scripts/crafting-bases.mjs`): white ones at a high item level
/// are what crafters look for. Not priced (poe.ninja has no base prices in PoE2), only marked.
const CRAFTING_BASES: &str = include_str!("crafting-bases.txt");
/// Item level for the best mod tiers, and a quieter look for the level below it.
const CRAFT_ILVL: [(u32, &str); 2] = [(82, "82+"), (75, "75-81")];
/// What a bottom (0) tier catches when poe.ninja has no usable price: class names as the game's own filters use them.
const ANY_CURRENCY: &str = "\"Stackable Currency\" \"Omen\" \"Augment\" \"Incubators\" \"Map Fragments\" \"Tablet\" \"Wombgifts\" \"Pinnacle Keys\" \"Vault Keys\" \"Expedition Logbook\"";
/// The game rejects a filter with any other beam/icon colour or icon shape.
pub const COLORS: [&str; 11] = [
    "Red", "Green", "Blue", "Brown", "White", "Yellow", "Cyan", "Grey", "Orange", "Pink", "Purple",
];
pub const SHAPES: [&str; 12] = [
    "Circle",
    "Diamond",
    "Hexagon",
    "Square",
    "Star",
    "Triangle",
    "Cross",
    "Moon",
    "Raindrop",
    "Kite",
    "Pentagon",
    "UpsideDownHouse",
];

/// One priced item as it lands in a tier.
#[derive(Serialize, Clone, Debug)]
pub struct Entry {
    /// What the filter matches: a stackable's name, an uncut gem's base, or a unique's base.
    pub base: String,
    /// stack | gem | unique
    pub kind: &'static str,
    pub level: Option<u32>,
    /// The item that sets the price (for a unique base: its most valuable unique).
    pub name: String,
    pub ex: f64,
    pub category: String,
    /// The category's poe.ninja type, which picks the minimap icon shape.
    #[serde(skip)]
    pub cat_type: String,
}

/// Tier indices from the highest price floor down.
fn order(tiers: &[Tier], rate: f64) -> Vec<usize> {
    let mut o: Vec<usize> = (0..tiers.len()).collect();
    o.sort_by(|a, b| {
        tiers[*b]
            .floor_ex(rate)
            .total_cmp(&tiers[*a].floor_ex(rate))
    });
    o
}

/// The ladder a category uses: its own tiers, or the General ("") ladder when it has none.
fn ladder(tiers: &[Tier], ord: &[usize], cat: &str) -> Vec<usize> {
    let own: Vec<usize> = ord
        .iter()
        .copied()
        .filter(|&i| tiers[i].cat == cat)
        .collect();
    if own.is_empty() {
        ord.iter()
            .copied()
            .filter(|&i| tiers[i].cat.is_empty())
            .collect()
    } else {
        own
    }
}

/// Items per tier (same order as `tiers`), most valuable first. Each item goes to the highest tier of its
/// category's ladder that it reaches; items below every tier are left out, so the user's own filter keeps them.
/// With a bottom tier (General from 0) thinly traded items are priced too: otherwise the catch-alls would give a
/// rare chase item the quiet bottom look over the source filter's loud rule.
pub fn groups(snap: &Snapshot, tiers: &[Tier], skip: &[String]) -> Vec<Vec<Entry>> {
    let rate = snap.rates.exalted;
    let ord = order(tiers, rate);
    let cover = ord
        .iter()
        .any(|&i| tiers[i].cat.is_empty() && tiers[i].floor_ex(rate) <= 0.0);
    let gem = regex::Regex::new(r"^(Uncut \w+ Gem) \(Level (\d+)\)$").unwrap();
    let mut out = vec![Vec::new(); tiers.len()];
    for c in snap
        .categories
        .iter()
        .filter(|c| !skip.contains(&c.kind_type))
    {
        let lad = ladder(tiers, &ord, &c.kind_type);
        let pick = |ex: f64| lad.iter().copied().find(|&i| ex >= tiers[i].floor_ex(rate));
        let mut uniques: BTreeMap<String, Entry> = BTreeMap::new();
        for i in &c.items {
            if i.name.contains(['"', '\n', '\r']) {
                continue;
            }
            let ex = i.value * rate;
            let entry = |base: String, kind, level| Entry {
                base,
                kind,
                level,
                name: i.name.clone(),
                ex,
                category: c.label.clone(),
                cat_type: c.kind_type.clone(),
            };
            if c.kind == "stash" {
                if let Some(b) = i.base.as_ref().filter(|b| {
                    (cover || i.listings.unwrap_or(0) >= MIN_LISTINGS) && !b.contains('"')
                }) {
                    if uniques.get(b).is_none_or(|e| e.ex < ex) {
                        uniques.insert(b.clone(), entry(b.clone(), "unique", None));
                    }
                }
                continue;
            }
            if !cover && i.volume.unwrap_or(0.0) < MIN_VOLUME_DIV {
                continue;
            }
            let e = match gem.captures(&i.name) {
                Some(g) => entry(g[1].to_string(), "gem", g[2].parse().ok()),
                None => entry(i.name.clone(), "stack", None),
            };
            if let Some(t) = pick(ex) {
                out[t].push(e);
            }
        }
        for e in uniques.into_values() {
            if let Some(t) = pick(e.ex) {
                out[t].push(e);
            }
        }
    }
    for g in &mut out {
        g.sort_by(|a, b| b.ex.total_cmp(&a.ex));
    }
    out
}

/// Filter lines for a tier's look. Values the game would reject are dropped, not written.
fn style(t: &Tier, shape: Option<&String>) -> String {
    let shape = shape.map_or(t.icon_shape.as_str(), |s| s.as_str());
    let c = |v: [u8; 4]| format!("{} {} {} {}", v[0], v[1], v[2], v[3]);
    let mut s = format!(
        "\tSetFontSize {}\n\tSetTextColor {}\n\tSetBorderColor {}\n\tSetBackgroundColor {}\n",
        t.font.clamp(1, 45),
        c(t.text),
        c(t.border),
        c(t.bg)
    );
    if is_sound_file(&t.custom_sound) {
        s += &format!(
            "\tCustomAlertSound \"{}\" {}\n",
            t.custom_sound,
            t.volume.min(300)
        );
    } else if (1..=16).contains(&t.sound) {
        s += &format!("\tPlayAlertSound {} {}\n", t.sound, t.volume.min(300));
    }
    if COLORS.contains(&t.beam.as_str()) {
        s += &format!(
            "\tPlayEffect {}{}\n",
            t.beam,
            if t.beam_temp { " Temp" } else { "" }
        );
    }
    if (0..=2).contains(&t.icon_size)
        && COLORS.contains(&t.icon_color.as_str())
        && SHAPES.contains(&shape)
    {
        s += &format!("\tMinimapIcon {} {} {shape}\n", t.icon_size, t.icon_color);
    }
    s
}

fn quoted<'a>(names: impl Iterator<Item = &'a String>) -> String {
    names
        .collect::<BTreeSet<_>>()
        .iter()
        .map(|n| format!("\"{n}\""))
        .collect::<Vec<_>>()
        .join(" ")
}

/// A tier name made safe for a filter comment.
fn label(t: &Tier) -> String {
    let n: String = t
        .name
        .chars()
        .map(|c| if c.is_control() { ' ' } else { c })
        .collect();
    format!("{} (>= {} {})", n.trim(), t.min, t.unit)
}

/// The ExileKit rules followed by the source filter. `known`: the base types the game knows today (the trade
/// site's list); a base outside it is left out, because one unknown BaseType makes the game reject the whole
/// filter (a patch that renames bases before poe.ninja catches up).
pub fn build(
    snap: &Snapshot,
    source: &str,
    source_name: &str,
    tiers: &[Tier],
    skip: &[String],
    shapes: &BTreeMap<String, String>,
    known: Option<&HashSet<String>>,
) -> String {
    let ok = |b: &str| known.is_none_or(|k| k.contains(b));
    let mut g = groups(snap, tiers, skip);
    for v in &mut g {
        v.retain(|e| ok(&e.base));
    }
    let rate = snap.rates.exalted;
    let ord = order(tiers, rate);
    // The General ladder from its cheapest tier up; a tier from 0 is the bottom tier that covers every item.
    let asc: Vec<usize> = ord
        .iter()
        .rev()
        .copied()
        .filter(|&i| tiers[i].cat.is_empty())
        .collect();
    let bottom = asc
        .first()
        .copied()
        .filter(|&i| tiers[i].floor_ex(rate) <= 0.0);
    let mut out = format!(
        "# ExileKit price tiers: generated from poe.ninja prices ({}, league {}).\n\
         # Rebuilt automatically when prices change. Edit \"{source_name}\" or the tiers in ExileKit: this file is overwritten.\n\
         # Tiers: {}. {}\n\n",
        snap.updated_at,
        snap.league,
        ord.iter().map(|&i| label(&tiers[i])).collect::<Vec<_>>().join(", "),
        if bottom.is_some() {
            "Every currency, unique and gem gets at least the lowest tier's look.".to_string()
        } else {
            format!("Cheaper items fall through to the rules of \"{source_name}\" below.")
        }
    );
    for &i in &ord {
        let (t, l) = (&tiers[i], label(&tiers[i]));
        // One block per category, so each category keeps its own minimap icon shape.
        let cats: BTreeSet<(&str, &str)> = g[i]
            .iter()
            .map(|e| (e.cat_type.as_str(), e.category.as_str()))
            .collect();
        for (ct, cl) in cats {
            let look = style(t, shapes.get(ct));
            let of = |k: &'static str| g[i].iter().filter(move |e| e.kind == k && e.cat_type == ct);
            if of("stack").next().is_some() {
                out += &format!(
                    "Show # ExileKit {l}: {cl}\n\tBaseType == {}\n{look}\n",
                    quoted(of("stack").map(|e| &e.base))
                );
            }
            let gems: BTreeSet<(&String, u32)> = of("gem")
                .filter_map(|e| Some((&e.base, e.level?)))
                .collect();
            for (base, level) in gems {
                out += &format!("Show # ExileKit {l}: {base} level {level}\n\tGemLevel == {level}\n\tBaseType == \"{base}\"\n{look}\n");
            }
            if of("unique").next().is_some() {
                out += &format!(
                    "Show # ExileKit {l}: unique {cl}, by the most valuable unique on the base\n\tRarity Unique\n\tBaseType == {}\n{look}\n",
                    quoted(of("unique").map(|e| &e.base))
                );
            }
        }
    }
    let on = |group: &str| !skip.iter().any(|s| s == group);
    let piles = if on("Gold") {
        &GOLD_PILES[usize::from(bottom.is_none())..]
    } else {
        &[][..]
    };
    for (&size, &i) in piles.iter().zip(&asc).collect::<Vec<_>>().into_iter().rev() {
        let at_least = if size > 0 {
            format!("\tStackSize >= {size}\n")
        } else {
            String::new()
        };
        out += &format!(
            "Show # ExileKit {}: gold pile of {size}+\n\tBaseType == \"Gold\"\n{at_least}{}\n",
            label(&tiers[i]),
            style(&tiers[i], None)
        );
    }
    let chance: BTreeSet<&String> = snap
        .categories
        .iter()
        .filter(|c| c.kind == "stash" && !skip.contains(&c.kind_type))
        .flat_map(|c| &c.items)
        .filter(|i| i.value >= CHANCE_DIV && i.listings.unwrap_or(0) >= MIN_LISTINGS)
        .filter_map(|i| i.base.as_ref())
        .filter(|b| !b.contains('"') && ok(b))
        .collect();
    if !chance.is_empty() && on("ChanceBases") {
        let green = Tier {
            font: 40,
            text: [125, 255, 89, 255],
            border: [125, 255, 89, 255],
            bg: [0, 50, 0, 255],
            icon_size: 2,
            icon_color: "Green".into(),
            icon_shape: "Kite".into(),
            ..Default::default()
        };
        out += &format!(
            "Show # ExileKit chance base: a unique on this base is worth {CHANCE_DIV}+ div\n\tRarity Normal\n\tCorrupted False\n\tMirrored False\n\tBaseType == {}\n{}\n",
            quoted(chance.into_iter()),
            style(&green, None)
        );
    }
    let crafting: Vec<String> = CRAFTING_BASES
        .lines()
        .filter(|l| !l.is_empty() && !l.starts_with('#') && ok(l))
        .map(str::to_string)
        .collect();
    if on("CraftingBases") && !crafting.is_empty() {
        for (k, (ilvl, what)) in CRAFT_ILVL.iter().enumerate() {
            let look = Tier {
                font: if k == 0 { 40 } else { 34 },
                text: [255, 255, 255, 255],
                border: if k == 0 {
                    [100, 180, 255, 255]
                } else {
                    [70, 110, 160, 255]
                },
                bg: [15, 30, 60, 255],
                icon_size: if k == 0 { 2 } else { -1 },
                icon_color: "Blue".into(),
                icon_shape: "Diamond".into(),
                ..Default::default()
            };
            out += &format!(
                "Show # ExileKit crafting base, item level {what}: the top base of its slot\n\tRarity Normal\n\tCorrupted False\n\tMirrored False\n\tItemLevel >= {ilvl}\n\tBaseType == {}\n{}\n",
                quoted(crafting.iter()),
                style(&look, None)
            );
        }
    }
    if let Some(b) = bottom {
        let (l, look) = (label(&tiers[b]), style(&tiers[b], None));
        for (what, rule) in [
            ("currency", format!("Class == {ANY_CURRENCY}")),
            ("unique", "Rarity Unique".to_string()),
            (
                "gem",
                "Class == \"Skill Gems\" \"Support Gems\"".to_string(),
            ),
            (
                "uncut gem",
                "BaseType \"Uncut Skill Gem\" \"Uncut Spirit Gem\" \"Uncut Support Gem\""
                    .to_string(),
            ),
        ] {
            out += &format!("Show # ExileKit {l}: any other {what}\n\t{rule}\n{look}\n");
        }
    }
    out += "# ---------------------------------------------------------------------------------------------\n\n";
    let source = source.trim_start_matches('\u{feff}');
    match known {
        // A base the price data lists as an item but the trade site no longer knows was renamed or removed
        // by a patch: the source filter (e.g. an older FilterBlade download) would make the game reject it all.
        // Names the price data never had (Gold, keys) are left alone: they are real items trade doesn't list.
        Some(k) => {
            let priced: HashSet<&str> = snap
                .categories
                .iter()
                .flat_map(|c| &c.items)
                .flat_map(|it| std::iter::once(it.name.as_str()).chain(it.base.as_deref()))
                .collect();
            out += &drop_bases(source, |b| {
                !k.contains(b) && (priced.contains(b) || RENAMED_BY_PATCH.contains(&b))
            });
        }
        None => out += source,
    }
    out
}

/// Base types a game patch renamed or removed, which old filters (e.g. FilterBlade downloads) still list. Once
/// poe.ninja drops them the price data can no longer tell, so they are named here.
// ponytail: hand-kept list, extend per patch; a stored copy of the trade site's last base list could find them alone.
const RENAMED_BY_PATCH: &[&str] = &[
    // 17 Dec 2026 patch: Forgemarks renamed (now Crimson Iron, Vermilion Gold, ...).
    "Crimson Copper",
    "Crimson Leather",
    "Crimson Silver",
];

/// The filter text without the base types `gone` names. A block whose BaseType list ends up empty is commented
/// out whole: without its BaseType condition it would match far more than it did.
fn drop_bases(text: &str, gone: impl Fn(&str) -> bool) -> String {
    let lines: Vec<&str> = text.lines().collect();
    let starts = |l: &str| {
        let w = l.split_whitespace().next().unwrap_or("");
        matches!(w, "Show" | "Hide" | "Minimal")
    };
    let mut out: Vec<String> = Vec::with_capacity(lines.len());
    let mut block_start: Option<usize> = None;
    let mut kill_block = false;
    let close = |out: &mut Vec<String>, from: Option<usize>, kill: bool| {
        if let (Some(f), true) = (from, kill) {
            for l in &mut out[f..] {
                if !l.trim_start().starts_with('#') && !l.trim().is_empty() {
                    *l = format!("# ExileKit: base no longer in the game # {l}");
                }
            }
        }
    };
    for l in lines {
        if starts(l) {
            close(&mut out, block_start, kill_block);
            block_start = Some(out.len());
            kill_block = false;
        }
        let t = l.trim_start();
        if t.starts_with("BaseType") && !t.starts_with("BaseType !") {
            let names: Vec<&str> = t.split('"').skip(1).step_by(2).collect();
            if names.iter().any(|n| gone(n)) {
                let keep: Vec<&str> = names.into_iter().filter(|n| !gone(n)).collect();
                if keep.is_empty() {
                    kill_block = true;
                    out.push(l.to_string());
                } else {
                    let head = &l[..l.find('"').unwrap()];
                    out.push(format!(
                        "{head}{}",
                        keep.iter()
                            .map(|n| format!("\"{n}\""))
                            .collect::<Vec<_>>()
                            .join(" ")
                    ));
                }
                continue;
            }
        }
        out.push(l.to_string());
    }
    close(&mut out, block_start, kill_block);
    let mut s = out.join("\n");
    if text.ends_with('\n') {
        s.push('\n');
    }
    s
}

/// A name for a new filter typed by the user: no path or characters Windows rejects, not an ExileKit copy.
pub fn new_filter_name(name: &str) -> Result<String, String> {
    let n = name.trim().trim_end_matches(".filter").trim();
    if n.is_empty()
        || n.len() > 80
        || n.starts_with('.')
        || n.contains(['/', '\\', ':', '*', '?', '"', '<', '>', '|'])
        || n.chars().any(char::is_control)
        || n.ends_with(SUFFIX)
    {
        return Err(
            "Use a plain name without / \\ : * ? \" < > | that doesn't end in (ExileKit)".into(),
        );
    }
    Ok(n.to_string())
}

/// A bare audio file name in the filter folder (no path, no quotes): the only thing CustomAlertSound may point at.
pub fn is_sound_file(name: &str) -> bool {
    let n = name.to_ascii_lowercase();
    !name.starts_with('.')
        && !name.contains(['/', '\\', '"', ':', '\n', '\r'])
        && [".mp3", ".wav", ".ogg"]
            .iter()
            .any(|e| n.len() > e.len() && n.ends_with(e))
}

/// Audio files in `dir`, sorted by name.
pub fn sounds(dir: &Path) -> Vec<String> {
    let mut v: Vec<String> = std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| e.file_name().into_string().ok())
        .filter(|n| is_sound_file(n))
        .collect();
    v.sort();
    v
}

/// "<dir>/<name> (ExileKit).filter" for a source filter; refuses the ExileKit copy itself as a source.
pub fn output_path(source: &Path) -> Result<PathBuf, String> {
    let stem = source
        .file_stem()
        .and_then(|s| s.to_str())
        .filter(|_| source.extension().is_some_and(|e| e == "filter"))
        .ok_or("Pick a .filter file")?;
    if stem.ends_with(SUFFIX) {
        return Err("That is the ExileKit copy. Pick your own filter.".into());
    }
    Ok(source.with_file_name(format!("{stem}{SUFFIX}.filter")))
}

/// Writes the price filter next to `source` (atomic, skipped when unchanged). Returns the output path.
pub fn write(
    snap: &Snapshot,
    source: &Path,
    tiers: &[Tier],
    skip: &[String],
    shapes: &BTreeMap<String, String>,
    known: Option<&HashSet<String>>,
) -> Result<PathBuf, String> {
    let out = output_path(source)?;
    let text = std::fs::read_to_string(source)
        .map_err(|e| format!("Could not read {}: {e}", source.display()))?;
    let name = source
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or_default();
    let new = build(snap, &text, name, tiers, skip, shapes, known);
    if std::fs::read_to_string(&out).is_ok_and(|old| old == new) {
        return Ok(out);
    }
    let tmp = out.with_extension("filter.tmp");
    std::fs::write(&tmp, &new)
        .and_then(|_| std::fs::rename(&tmp, &out))
        .map_err(|e| format!("Could not write {}: {e}", out.display()))?;
    Ok(out)
}

/// The game's filter folder: the folder the user picked, else `<Documents>\My Games\Path of Exile 2`, where
/// Documents is Windows' own Documents folder (moved or OneDrive-redirected ones included), then the usual spots.
pub fn game_dir(picked: &str, documents: Option<PathBuf>) -> Option<PathBuf> {
    if !picked.is_empty() {
        return Some(PathBuf::from(picked)).filter(|p| p.is_dir());
    }
    let home = std::env::var_os("USERPROFILE").map(PathBuf::from);
    documents
        .into_iter()
        .chain(
            home.iter()
                .flat_map(|h| [h.join("Documents"), h.join("OneDrive/Documents")]),
        )
        .map(|d| d.join("My Games/Path of Exile 2"))
        .find(|p| p.is_dir())
}

/// The user's own filters in `dir` (ExileKit copies left out), sorted by name.
pub fn list(dir: &Path) -> Vec<String> {
    let mut v: Vec<String> = std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| e.file_name().into_string().ok())
        .filter(|n| n.ends_with(".filter") && !n.ends_with(&format!("{SUFFIX}.filter")))
        .collect();
    v.sort();
    v
}

/// The ExileKit filter the game last failed to load, read from its `poe2_production_Config.ini` in `dir`
/// (read only; the game's files are never written).
pub fn rejected(dir: &Path) -> Option<String> {
    let ini = std::fs::read(dir.join("poe2_production_Config.ini")).ok()?;
    rejected_in(&String::from_utf8_lossy(&ini))
}

/// The game writes `item_filter=<file>` and `item_filter_loaded_successfully=<file or None>`; a picked
/// ExileKit filter that isn't the loaded one was rejected (usually item bases a game patch renamed).
fn rejected_in(ini: &str) -> Option<String> {
    let get = |key: &str| {
        ini.lines()
            .find_map(|l| {
                l.trim_start_matches('\u{feff}')
                    .trim()
                    .strip_prefix(key)?
                    .strip_prefix('=')
            })
            .map(|v| v.trim().trim_end_matches(".filter"))
    };
    let picked = get("item_filter")?;
    (picked.ends_with(SUFFIX) && get("item_filter_loaded_successfully") != Some(picked))
        .then(|| format!("{picked}.filter"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::econ::{Category, EconItem, Rates};

    #[test]
    fn rejected_only_when_game_failed_to_load_an_exilekit_filter() {
        let ini = |picked: &str, loaded: &str| {
            format!("\u{feff}item_filter={picked}\r\n[GENERAL]\r\nitem_filter_loaded_successfully={loaded}\r\n")
        };
        let ek = "Maps (ExileKit).filter";
        assert_eq!(rejected_in(&ini(ek, "None")), Some(ek.into()));
        assert_eq!(rejected_in(&ini(ek, "Other.filter")), Some(ek.into()));
        assert_eq!(rejected_in(&ini(ek, ek)), None);
        assert_eq!(rejected_in(&ini(ek, "Maps (ExileKit)")), None);
        // The user's own filter failing is not ours to report; no filter picked, nothing to say.
        assert_eq!(rejected_in(&ini("Maps.filter", "None")), None);
        assert_eq!(
            rejected_in("[GENERAL]\nitem_filter_sound_volume2=100\n"),
            None
        );
    }

    #[test]
    fn game_dir_prefers_picked_then_documents() {
        let docs = std::env::temp_dir().join(format!("exilekit-docs-{}", std::process::id()));
        let poe = docs.join("My Games/Path of Exile 2");
        std::fs::create_dir_all(&poe).unwrap();
        assert_eq!(game_dir("", Some(docs.clone())), Some(poe.clone()));
        let picked = docs.to_string_lossy().into_owned();
        assert_eq!(game_dir(&picked, None), Some(docs.clone()));
        // A picked folder that is gone is not silently swapped for another one.
        assert_eq!(
            game_dir(&poe.join("gone").to_string_lossy(), Some(docs.clone())),
            None
        );
        std::fs::remove_dir_all(&docs).unwrap();
    }

    fn item(
        name: &str,
        value: f64,
        volume: Option<f64>,
        base: Option<&str>,
        listings: Option<u32>,
    ) -> EconItem {
        EconItem {
            id: name.into(),
            name: name.into(),
            value,
            volume,
            listings,
            base: base.map(str::to_string),
            ..Default::default()
        }
    }

    fn snap() -> Snapshot {
        Snapshot {
            updated_at: "2026-12-13T11:00:00Z".into(),
            league: "Conquerors of Wraeclast".into(),
            rates: Rates {
                exalted: 80.0,
                chaos: 20.0,
            },
            categories: vec![
                Category {
                    kind_type: "Currency".into(),
                    kind: "exchange".into(),
                    label: "Currency".into(),
                    group: "Currency".into(),
                    items: vec![
                        item("Divine Orb", 1.0, Some(9000.0), None, None),
                        item("Chaos Orb", 0.05, Some(5000.0), None, None), // 4 ex
                        item("Orb of Alchemy", 0.01, Some(100.0), None, None), // 0.8 ex: no rule
                        item("Regal Shard", 1.0, Some(0.0), None, None), // no trades: placeholder price
                    ],
                },
                Category {
                    kind_type: "UncutGems".into(),
                    kind: "exchange".into(),
                    label: "Gems".into(),
                    group: "Gems".into(),
                    items: vec![item(
                        "Uncut Skill Gem (Level 20)",
                        1.2,
                        Some(60.0),
                        None,
                        None,
                    )],
                },
                Category {
                    kind_type: "UniqueArmours".into(),
                    kind: "stash".into(),
                    label: "Armour".into(),
                    group: "Uniques".into(),
                    items: vec![
                        item("Cheap Cap", 0.01, None, Some("Viper Cap"), Some(50)),
                        item("Rich Cap", 0.3, None, Some("Viper Cap"), Some(20)), // 24 ex wins the base
                        item("Rare Find", 5.0, None, Some("Grand Regalia"), Some(2)), // too few listings
                    ],
                },
            ],
        }
    }

    #[test]
    fn tiers_rules_and_keeps_source() {
        let f = build(
            &snap(),
            "\u{feff}Show # mine\n\tRarity Rare\n",
            "Mine.filter",
            &tiers(),
            &[],
            &crate::settings::default_shapes(),
            None,
        );
        // 80 ex per div: Divine 80 ex and the level 20 gem 96 ex reach "Divine+" (1 div), the Viper Cap's best unique
        // 24 ex reaches "Decent" (10 ex), Chaos 4 ex reaches "Worth a look" (3 ex). Empty tiers write no block.
        let d = f.find("ExileKit Divine+").unwrap();
        let dec = f.find("ExileKit Decent").unwrap();
        let w = f.find("ExileKit Worth a look").unwrap();
        assert!(d < dec && dec < w);
        assert!(f[d..dec].contains("\"Divine Orb\"") && f[d..dec].contains("GemLevel == 20"));
        assert!(f[dec..w].contains("Rarity Unique\n\tBaseType == \"Viper Cap\""));
        assert!(f[w..].contains("BaseType == \"Chaos Orb\""));
        // The shape follows the category, the colour follows the tier: Divine+ is Cyan size 1 in the default ladder.
        assert!(
            f[d..dec].contains("MinimapIcon 1 Cyan Circle")
                && f[d..dec].contains("MinimapIcon 1 Cyan Triangle")
        );
        assert!(f[dec..w].contains("MinimapIcon 2 Purple Star"));
        assert!(!f.contains("Show # ExileKit Mirror tier"));
        assert!(
            !f.contains("Orb of Alchemy")
                && !f.contains("Regal Shard")
                && !f.contains("Grand Regalia")
        );
        assert!(
            f.ends_with("Show # mine\n\tRarity Rare\n"),
            "source kept, BOM dropped"
        );
    }

    #[test]
    fn bottom_tier_covers_every_currency_unique_gem_gold_and_chance_bases() {
        let mut t = tiers();
        let low = Tier {
            name: "Everything else".into(),
            min: 0.0,
            ..Default::default()
        };
        t.push(low);
        let mut s = snap();
        s.categories[2]
            .items
            .push(item("Belt Prize", 2.0, None, Some("Heavy Belt"), Some(30)));
        let f = build(
            &s,
            "Show # mine\n",
            "Mine.filter",
            &t,
            &[],
            &crate::settings::default_shapes(),
            None,
        );
        let src = f.find("Show # mine").unwrap();
        // Priced items under every other tier land in the bottom tier; thinly traded ones are priced too (Regal Shard
        // 1 div, Rare Find 5 div), so the catch-alls never give them the quiet look.
        let dv = f.find("ExileKit Divine+").unwrap();
        let big = f.find("ExileKit Big").unwrap();
        assert!(f[dv..].contains("\"Regal Shard\"") && f[big..dv].contains("\"Grand Regalia\""));
        assert!(f.contains(
            "ExileKit Everything else (>= 0 ex): Currency\n\tBaseType == \"Orb of Alchemy\""
        ));
        let any = f
            .find("any other currency\n\tClass == \"Stackable Currency\"")
            .unwrap();
        for k in [
            "any other unique\n\tRarity Unique\n",
            "any other gem\n",
            "any other uncut gem\n\tBaseType \"Uncut Skill Gem\"",
        ] {
            let at = f.find(k).unwrap();
            assert!(any < at && at < src, "{k}");
        }
        // Gold: biggest pile first, each pile one tier up from the bottom.
        let (g5, g2, g0) = (
            f.find("pile of 5000+").unwrap(),
            f.find("pile of 2000+").unwrap(),
            f.find("pile of 0+").unwrap(),
        );
        assert!(g5 < g2 && g2 < g0 && g0 < any);
        assert!(f.contains(
            "Decent (>= 10 ex): gold pile of 5000+\n\tBaseType == \"Gold\"\n\tStackSize >= 5000\n"
        ));
        assert!(f.contains("Worth a look (>= 3 ex): gold pile of 2000+\n"));
        assert!(f.contains(
            "Everything else (>= 0 ex): gold pile of 0+\n\tBaseType == \"Gold\"\n\tSetFontSize"
        ));
        // Chance bases: a reliable 2 div unique marks its white base; 2 listings or under 1 div does not.
        let c = f.find("Rarity Normal\n\tCorrupted False\n\tMirrored False\n\tBaseType == \"Heavy Belt\"\n").unwrap();
        assert!(
            c < any && !f[c..any].contains("Viper Cap") && !f[c..any].contains("Grand Regalia")
        );
        // Crafting bases from game data: white, 82+ first (the 75+ block comes after it), exact base names.
        let c82 = f.find("crafting base, item level 82+").unwrap();
        let c75 = f.find("crafting base, item level 75-81").unwrap();
        assert!(
            c82 < c75
                && f[c82..].contains("ItemLevel >= 82")
                && f[c82..c75].contains("\"Warlord Cuirass\"")
        );
        // Without a bottom tier: no catch-alls, and the smallest gold piles keep the source's look.
        let f = build(
            &snap(),
            "",
            "Mine.filter",
            &tiers(),
            &[],
            &crate::settings::default_shapes(),
            None,
        );
        assert!(
            !f.contains("any other") && !f.contains("pile of 0+") && f.contains("pile of 2000+")
        );
        // Gold and chance bases are groups like any category: ticked off, they write nothing.
        let off = ["Gold", "ChanceBases", "CraftingBases"].map(String::from);
        let mut s = snap();
        s.categories[2]
            .items
            .push(item("Belt Prize", 2.0, None, Some("Heavy Belt"), Some(30)));
        let f = build(
            &s,
            "",
            "Mine.filter",
            &crate::settings::default_tiers(),
            &off,
            &crate::settings::default_shapes(),
            None,
        );
        assert!(
            !f.contains("\"Gold\"")
                && !f.contains("Rarity Normal")
                && f.contains("any other unique")
        );
    }

    #[test]
    fn source_filter_loses_only_renamed_bases() {
        let src = "Show\n\tBaseType == \"Crimson Copper\" \"Divine Orb\"\n\tSetFontSize 40\n\nShow # forge\n\tBaseType == \"Crimson Copper\"\n\tSetFontSize 45\n\nShow\n\tBaseType == \"Gold\"\n";
        let gone = |b: &str| b == "Crimson Copper";
        let f = drop_bases(src, gone);
        assert!(f.starts_with("Show\n\tBaseType == \"Divine Orb\"\n\tSetFontSize 40\n"));
        assert!(f.contains("# ExileKit: base no longer in the game # Show # forge\n# ExileKit: base no longer in the game # \tBaseType == \"Crimson Copper\"\n# ExileKit: base no longer in the game # \tSetFontSize 45\n"));
        assert!(f.ends_with("Show\n\tBaseType == \"Gold\"\n"));
        assert_eq!(drop_bases(src, |_| false), src);
    }

    #[test]
    fn leaves_out_bases_the_game_no_longer_knows() {
        // A patch renamed Chaos Orb: one unknown BaseType would make the game reject the whole filter.
        let known: HashSet<String> = ["Divine Orb", "Viper Cap", "Uncut Skill Gem"]
            .map(String::from)
            .into();
        let f = build(
            &snap(),
            "",
            "Mine.filter",
            &tiers(),
            &[],
            &crate::settings::default_shapes(),
            Some(&known),
        );
        assert!(f.contains("\"Divine Orb\"") && f.contains("\"Viper Cap\""));
        assert!(!f.contains("\"Chaos Orb\""));
    }

    /// The default ladder without its bottom tier, so cheaper items fall through.
    fn tiers() -> Vec<Tier> {
        crate::settings::default_tiers()
            .into_iter()
            .filter(|t| t.min > 0.0)
            .collect()
    }

    #[test]
    fn groups_follow_tier_floors_in_any_order_and_skip_categories() {
        let mut t = tiers();
        t.reverse(); // the user's list order must not matter
        let g = groups(&snap(), &t, &["UncutGems".into()]);
        let names = |i: usize| g[i].iter().map(|e| e.name.as_str()).collect::<Vec<_>>();
        assert_eq!(names(3), ["Divine Orb"]); // Divine+ (1 div), same place reversed
        assert_eq!(names(1), ["Rich Cap"]); // Decent: the base's best unique sets its tier
        assert_eq!(g[1][0].base, "Viper Cap");
        assert_eq!(names(0), ["Chaos Orb"]); // Worth a look
    }

    #[test]
    fn a_category_ladder_replaces_general_for_that_category_only() {
        let mut t = tiers();
        t.push(Tier {
            name: "Currency big".into(),
            min: 50.0,
            unit: "ex".into(),
            cat: "Currency".into(),
            ..Default::default()
        });
        let g = groups(&snap(), &t, &[]);
        let names = |i: usize| g[i].iter().map(|e| e.name.as_str()).collect::<Vec<_>>();
        assert_eq!(names(7), ["Divine Orb"]);
        assert!(
            g.iter().flatten().all(|e| e.name != "Chaos Orb"),
            "4 ex is below Currency's own ladder"
        );
        assert_eq!(
            names(3),
            ["Uncut Skill Gem (Level 20)"],
            "other categories keep General"
        );
    }

    #[test]
    fn style_drops_values_the_game_rejects() {
        let mut t = Tier {
            font: 90,
            sound: 40,
            beam: "Gold".into(),
            icon_size: 1,
            icon_color: "Red".into(),
            icon_shape: "Blob".into(),
            ..Default::default()
        };
        let s = style(&t, None);
        assert!(
            s.contains("SetFontSize 45")
                && !s.contains("PlayAlertSound")
                && !s.contains("PlayEffect")
                && !s.contains("MinimapIcon")
        );
        t.icon_shape = "Star".into();
        t.name = "evil\n\tHide".into();
        assert!(style(&t, None).contains("MinimapIcon 1 Red Star"));
        assert!(!label(&t).contains('\n'));
        t.sound = 3;
        t.custom_sound = "drop.mp3".into();
        assert!(
            style(&t, None).contains("CustomAlertSound \"drop.mp3\" 300")
                && !style(&t, None).contains("PlayAlertSound")
        );
        t.custom_sound = "..\\evil.mp3".into();
        assert!(
            style(&t, None).contains("PlayAlertSound 3 300"),
            "a path is not a sound file"
        );
        assert!(
            is_sound_file("Big Drop.ogg") && !is_sound_file("a\"b.mp3") && !is_sound_file(".mp3")
        );
    }

    #[test]
    fn new_filter_names_stay_in_the_folder() {
        assert_eq!(
            new_filter_name(" Spark - Maps.filter ").unwrap(),
            "Spark - Maps"
        );
        for bad in ["", "..\\evil", "a/b", "x (ExileKit)", "C:thing", ".hidden"] {
            assert!(new_filter_name(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn output_next_to_source_never_over_it() {
        let p = output_path(Path::new("C:/x/Sunder Titan - Maps.filter")).unwrap();
        assert_eq!(p, Path::new("C:/x/Sunder Titan - Maps (ExileKit).filter"));
        assert!(output_path(&p).is_err());
        assert!(output_path(Path::new("C:/x/notes.txt")).is_err());
    }

    /// Real data: EXILEKIT_SNAPSHOT=all.json EXILEKIT_FILTER=<copy of a filter> [EXILEKIT_ITEMS=<trade data/items
    /// json>] cargo test -- --ignored live_filter
    #[test]
    #[ignore]
    fn live_filter() {
        let snap: Snapshot = serde_json::from_str(
            &std::fs::read_to_string(std::env::var("EXILEKIT_SNAPSHOT").unwrap()).unwrap(),
        )
        .unwrap();
        let known: Option<HashSet<String>> = std::env::var("EXILEKIT_ITEMS").ok().map(|p| {
            let v: serde_json::Value =
                serde_json::from_str(&std::fs::read_to_string(p).unwrap()).unwrap();
            v["result"]
                .as_array()
                .unwrap()
                .iter()
                .flat_map(|g| g["entries"].as_array().unwrap())
                .filter_map(|e| e["type"].as_str().map(String::from))
                .collect()
        });
        let out = write(
            &snap,
            Path::new(&std::env::var("EXILEKIT_FILTER").unwrap()),
            &tiers(),
            &[],
            &crate::settings::default_shapes(),
            known.as_ref(),
        )
        .unwrap();
        println!("{}", out.display());
    }
}
