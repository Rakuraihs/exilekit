//! Price-tier loot filter: ExileKit rules on top of the user's own filter, rebuilt from the hourly prices.
//! The rules raise items worth highlighting; everything cheaper falls through to the user's rules unchanged, unless the
//! profile sets a strictness: then the copy also hides cheap drops, by price and by FilterBlade's own levels.
//! The user's filter is only ever read: the result goes to "<name> (ExileKit).filter" next to it.

use crate::econ::Snapshot;
use crate::settings::{FilterProfile, Tier};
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
/// Text and border of a gamble base's label: its best unique is worth `CHANCE_DIV` or more, but a cheaper-tier unique
/// shares the base and the game can't tell them apart on the ground. Sound, beam and icon stay the tier's own.
const GAMBLE: [u8; 4] = [255, 150, 30, 255];
/// The top base of each gear slot, from game data (`scripts/crafting-bases.mjs`): white ones at a high item level
/// are what crafters look for. Not priced (poe.ninja has no base prices in PoE2), only marked.
const CRAFTING_BASES: &str = include_str!("crafting-bases.txt");
/// Item level for the best mod tiers, and a quieter look for the level below it.
const CRAFT_ILVL: [(u32, &str); 2] = [(82, "82+"), (75, "75-81")];
/// What a bottom (0) tier catches when poe.ninja has no usable price: class names as the game's own filters use them.
const ANY_CURRENCY: &str = "\"Stackable Currency\" \"Omen\" \"Augment\" \"Incubators\" \"Map Fragments\" \"Tablet\" \"Wombgifts\" \"Pinnacle Keys\" \"Vault Keys\" \"Expedition Logbook\"";
/// Which NeverSink/FilterBlade rules each strictness level switches on (`scripts/filterblade-strictness.mjs`).
const STRICTNESS: &str = include_str!("filterblade-strictness.txt");
/// FilterBlade's strictness levels, and the price in Exalted below which ExileKit hides a stackable at that level.
// ponytail: fixed floors, a per-profile floor if a league's Exalted price drifts far from the 2026-12 one.
pub const LEVELS: [(&str, f64); 7] = [
    ("Soft", 0.0),
    ("Regular", 0.1),
    ("Semi-Strict", 0.3),
    ("Strict", 1.0),
    ("Very Strict", 3.0),
    ("Uber Strict", 5.0),
    ("Uber Plus Strict", 10.0),
];
/// Never hidden by price: other prices are counted in it.
const ALWAYS_SHOWN: &str = "Exalted Orb";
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
    /// A unique base that can also drop a unique of a lower tier.
    pub gamble: bool,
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

/// Today's items per tier, and the ones the strictness hides.
#[derive(Serialize, Default)]
pub struct Groups {
    pub tiers: Vec<Vec<Entry>>,
    pub hidden: Vec<Entry>,
}

/// Items per tier (same order as `tiers`), most valuable first. Each item goes to the highest tier of its
/// category's ladder that it reaches; items below every tier are left out, so the user's own filter keeps them.
/// With a bottom tier (General from 0) thinly traded items are priced too: otherwise the catch-alls would give a
/// rare chase item the quiet bottom look over the source filter's loud rule.
/// With a strictness `level`, items under its price floor reach no tier; the ones safe to hide come back in `hidden`:
/// stackables with a real price. Uniques (a cheap one can share its base with a chase one), gems and thinly traded
/// items are left to the source filter.
pub fn groups(snap: &Snapshot, p: &FilterProfile, level: Option<usize>) -> Groups {
    let (tiers, skip) = (&p.tiers, &p.skip);
    // Without an Exalted rate every price reads as 0: hide nothing then.
    let floor = level
        .filter(|_| snap.rates.exalted > 0.0)
        .map_or(0.0, |l| LEVELS[l].1);
    let mut hidden = Vec::new();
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
        // Per base: its most valuable unique, and the price of its cheapest one.
        let mut uniques: BTreeMap<String, (Entry, f64)> = BTreeMap::new();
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
                gamble: false,
                cat_type: c.kind_type.clone(),
            };
            if c.kind == "stash" {
                if let Some(b) = i.base.as_ref().filter(|b| {
                    (cover || i.listings.unwrap_or(0) >= MIN_LISTINGS) && !b.contains('"')
                }) {
                    let low = uniques.get(b).map_or(ex, |(_, low)| low.min(ex));
                    let best = uniques
                        .remove(b)
                        .map(|(e, _)| e)
                        .filter(|e| e.ex >= ex)
                        .unwrap_or_else(|| entry(b.clone(), "unique", None));
                    uniques.insert(b.clone(), (best, low));
                }
                continue;
            }
            let traded = i.volume.unwrap_or(0.0) >= MIN_VOLUME_DIV;
            if !cover && !traded {
                continue;
            }
            let e = match gem.captures(&i.name) {
                Some(g) => entry(g[1].to_string(), "gem", g[2].parse().ok()),
                None => entry(i.name.clone(), "stack", None),
            };
            // Prices are stored in Divine, so an item at the floor can come out a hair under it.
            if ex < floor * 0.999 && i.name != ALWAYS_SHOWN {
                if traded && e.kind == "stack" {
                    hidden.push(e);
                }
            } else if let Some(t) = pick(ex) {
                out[t].push(e);
            }
        }
        for (mut e, low) in uniques.into_values() {
            if e.ex < floor * 0.999 {
                continue;
            }
            if let Some(t) = pick(e.ex) {
                e.gamble = e.ex >= CHANCE_DIV * rate && pick(low) != Some(t);
                out[t].push(e);
            }
        }
    }
    for g in out.iter_mut().chain([&mut hidden]) {
        g.sort_by(|a, b| b.ex.total_cmp(&a.ex));
    }
    Groups { tiers: out, hidden }
}

/// The strictness level a NeverSink/FilterBlade filter says it has ("# TYPE:     3-STRICT").
pub fn source_level(source: &str) -> Option<usize> {
    source
        .lines()
        .find_map(|l| l.strip_prefix("# TYPE:"))
        .and_then(|t| t.trim().split('-').next()?.parse().ok())
        .filter(|l| *l < LEVELS.len())
}

/// The level a profile's strictness setting means for this source: None = off, "auto" = the source's own level.
pub fn strict_level(setting: &str, source: &str) -> Option<usize> {
    match setting {
        "auto" => Some(source_level(source).unwrap_or(0)),
        n => n.parse().ok().filter(|l| *l < LEVELS.len()),
    }
}

/// A FilterBlade filter moved to another strictness level: the rules that differ between the two levels are switched
/// on, off or to Hide, as FilterBlade does. A rule the user changed themselves is left as it is. A filter that doesn't
/// say its level is returned unchanged.
fn restrict(source: &str, to: usize) -> String {
    let Some(from) = source_level(source).filter(|f| *f != to) else {
        return source.to_string();
    };
    let table: BTreeMap<&str, &[u8]> = STRICTNESS
        .lines()
        .filter(|l| !l.starts_with('#'))
        .filter_map(|l| l.split_once(' '))
        .map(|(s, k)| (k, s.as_bytes()))
        .collect();
    let mut out = String::with_capacity(source.len());
    // The new state of the block being copied; None = copy as is.
    let mut now: Option<u8> = None;
    let mut was_off = false;
    for line in source.split_inclusive('\n') {
        let bare = line.strip_prefix('#').unwrap_or(line);
        let word = bare.split_whitespace().next().unwrap_or("");
        if !bare.starts_with([' ', '\t']) && matches!(word, "Show" | "Hide" | "Minimal") {
            was_off = bare.len() < line.len();
            let state = if was_off { b'-' } else { word.as_bytes()[0] };
            let tag = bare
                .split_whitespace()
                .filter(|w| w.starts_with('$'))
                .collect::<Vec<_>>()
                .join(" ");
            now = table
                .get(tag.as_str())
                .filter(|s| s[from] == state && s[to] != state)
                .map(|s| s[to]);
            match now {
                Some(b'-') => out += &format!("#{line}"),
                Some(b'H') => out += &format!("Hide{}", &bare[word.len()..]),
                Some(_) => out += &format!("Show{}", &bare[word.len()..]),
                None => out += line,
            }
            continue;
        }
        // A blank line or a section comment ends the block; "#\tRarity Rare" is one of its lines, switched off.
        let commented = bare.len() < line.len();
        if line.trim().is_empty()
            || commented && !bare.starts_with(['\t']) && !bare.starts_with("  ")
        {
            now = None;
        }
        match now {
            Some(b'-') => out += &format!("#{line}"),
            // A hidden item must not beep, beam or show on the minimap.
            Some(b'H')
                if [
                    "PlayAlertSound",
                    "CustomAlertSound",
                    "PlayEffect",
                    "MinimapIcon",
                ]
                .iter()
                .any(|k| bare.trim_start().starts_with(k)) => {}
            Some(_) if was_off => out += bare,
            // A condition the user commented out in a rule that was on stays commented out.
            _ => out += line,
        }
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
    p: &FilterProfile,
    known: Option<&HashSet<String>>,
) -> String {
    let (tiers, skip, shapes) = (&p.tiers, &p.skip, &p.shapes);
    let level = strict_level(&p.strict, source);
    let ok = |b: &str| known.is_none_or(|k| k.contains(b));
    let Groups {
        tiers: mut g,
        mut hidden,
    } = groups(snap, p, level);
    for v in g.iter_mut().chain([&mut hidden]) {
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
        // A strictness leaves unpriced and cheap items to the source filter instead of showing them all.
        .filter(|&i| level.is_none() && tiers[i].floor_ex(rate) <= 0.0);
    let mut out = format!(
        "# ExileKit price tiers: generated from poe.ninja prices ({}, league {}).\n\
         # Rebuilt automatically when prices change. Edit \"{source_name}\" or the tiers in ExileKit: this file is overwritten.\n\
         # Tiers: {}. {}\n{}\n",
        snap.updated_at,
        snap.league,
        ord.iter().map(|&i| label(&tiers[i])).collect::<Vec<_>>().join(", "),
        if bottom.is_some() {
            "Every currency, unique and gem gets at least the lowest tier's look.".to_string()
        } else {
            format!("Cheaper items fall through to the rules of \"{source_name}\" below.")
        },
        level.map_or(String::new(), |l| format!(
            "# Strictness: {}. Stackables under {} ex are hidden in maps.\n",
            LEVELS[l].0, LEVELS[l].1
        ))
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
            let unsure = Tier {
                text: GAMBLE,
                border: GAMBLE,
                bg: [0, 0, 0, 255],
                ..t.clone()
            };
            for (gamble, what, look) in [
                (false, "by the most valuable unique on the base", &look),
                (
                    true,
                    "a gamble: a cheaper unique shares the base",
                    &style(&unsure, shapes.get(ct)),
                ),
            ] {
                let bases = || of("unique").filter(|e| e.gamble == gamble).map(|e| &e.base);
                if bases().next().is_some() {
                    out += &format!(
                        "Show # ExileKit {l}: unique {cl}, {what}\n\tRarity Unique\n\tBaseType == {}\n{look}\n",
                        quoted(bases())
                    );
                }
            }
        }
    }
    let on = |group: &str| !skip.iter().any(|s| s == group);
    // With a strictness, gold follows FilterBlade's own pile sizes for that level.
    let piles = if on("Gold") && level.is_none() {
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
    // From Very Strict on, white bases are left to the source filter.
    let whites = level.is_none_or(|l| l < 4);
    if whites && !chance.is_empty() && on("ChanceBases") {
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
    if whites && on("CraftingBases") && !crafting.is_empty() {
        // Strict keeps only the best item level.
        let looks = if level == Some(3) {
            1
        } else {
            CRAFT_ILVL.len()
        };
        for (k, (ilvl, what)) in CRAFT_ILVL.iter().take(looks).enumerate() {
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
    // Cheap stackables, by the smallest stack worth the floor: a stack that big stays with the source filter.
    let mut cheap: BTreeMap<u32, Vec<&String>> = BTreeMap::new();
    for e in &hidden {
        let floor = level.map_or(0.0, |l| LEVELS[l].1);
        cheap
            .entry((floor / e.ex).ceil() as u32)
            .or_default()
            .push(&e.base);
    }
    for (stack, bases) in cheap {
        out += &format!(
            "Hide # ExileKit strictness: a stack under {stack} is worth too little\n\tAreaLevel >= 65\n\tStackSize < {stack}\n\tBaseType == {}\n\n",
            quoted(bases.into_iter())
        );
    }
    out += "# ---------------------------------------------------------------------------------------------\n\n";
    let source = source.trim_start_matches('\u{feff}');
    let source = &level.map_or_else(|| source.to_string(), |l| restrict(source, l));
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
    p: &FilterProfile,
    known: Option<&HashSet<String>>,
) -> Result<PathBuf, String> {
    let out = output_path(source)?;
    let text = std::fs::read_to_string(source)
        .map_err(|e| format!("Could not read {}: {e}", source.display()))?;
    let name = source
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or_default();
    let new = build(snap, &text, name, p, known);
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
            &prof(&tiers(), &[]),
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
    fn a_base_shared_with_a_cheaper_unique_is_a_gamble() {
        let mut s = snap();
        s.categories[2].items = vec![
            item("Bristleboar", 0.003, None, Some("Leather Vest"), Some(7000)),
            item("The Wanderer", 7.9, None, Some("Leather Vest"), Some(800)),
            item("Alone", 8.0, None, Some("Garment"), Some(20)),
            item("Twin A", 9.0, None, Some("Wraps"), Some(20)),
            item("Twin B", 7.0, None, Some("Wraps"), Some(20)),
            item("Cheap", 0.003, None, Some("Viper Cap"), Some(50)),
            item("Decent", 0.3, None, Some("Viper Cap"), Some(20)), // under 1 div: not worth its own look
        ];
        let f = build(&s, "", "Mine.filter", &prof(&tiers(), &[]), None);
        let block = |base: &str| {
            let hits: Vec<&str> = f
                .split("\n\n")
                .filter(|b| b.contains("Rarity Unique") && b.contains(base))
                .collect();
            assert_eq!(hits.len(), 1, "{base} is in one unique block");
            hits[0]
        };
        let (vest, sure) = (block("\"Leather Vest\""), block("\"Garment\""));
        assert!(vest.contains("a gamble") && vest.contains("SetTextColor 255 150 30 255"));
        assert!(!sure.contains("a gamble") && sure.contains("\"Wraps\""));
        assert!(!block("\"Viper Cap\"").contains("a gamble"));
        // Only the label differs: the gamble may still be the chase item.
        let loud = |b: &str| {
            b.lines()
                .filter(|l| {
                    ["PlayAlertSound", "PlayEffect", "MinimapIcon"]
                        .iter()
                        .any(|k| l.contains(k))
                })
                .map(String::from)
                .collect::<Vec<_>>()
        };
        assert!(!loud(vest).is_empty());
        assert_eq!(loud(vest), loud(sure));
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
        let f = build(&s, "Show # mine\n", "Mine.filter", &prof(&t, &[]), None);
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
        let f = build(&snap(), "", "Mine.filter", &prof(&tiers(), &[]), None);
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
            &prof(&crate::settings::default_tiers(), &off),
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
            &prof(&tiers(), &[]),
            Some(&known),
        );
        assert!(f.contains("\"Divine Orb\"") && f.contains("\"Viper Cap\""));
        assert!(!f.contains("\"Chaos Orb\""));
    }

    fn prof(tiers: &[Tier], skip: &[String]) -> FilterProfile {
        FilterProfile {
            tiers: tiers.to_vec(),
            skip: skip.to_vec(),
            ..Default::default()
        }
    }

    #[test]
    fn strictness_hides_cheap_stackables_and_drops_the_catch_alls() {
        let mut s = snap();
        s.categories[0]
            .items
            .push(item("Exalted Orb", 1.0 / 80.0, Some(900.0), None, None));
        let mut p = prof(&crate::settings::default_tiers(), &[]);
        let off = build(&s, "Show # mine\n", "Mine.filter", &p, None);
        assert!(!off.contains("\nHide") && off.contains("any other currency"));
        p.strict = "4".into(); // 3 ex
        let f = build(&s, "Show # mine\n", "Mine.filter", &p, None);
        // Alchemy 0.8 ex: hidden in maps unless 4 of them drop together (3.2 ex).
        assert!(
            f.contains("\tAreaLevel >= 65\n\tStackSize < 4\n\tBaseType == \"Orb of Alchemy\"\n")
        );
        assert_eq!(f.matches("\nHide").count(), 1);
        // Exalted is never hidden.
        let hide = f.find("\nHide").unwrap();
        assert!(f[..hide].contains("\"Exalted Orb\"") && f[..hide].contains("\"Chaos Orb\""));
        // (Regal Shard's 1 div reaches a tier: a thinly traded item is never hidden, and never loses its tier.)
        assert!(f[..hide].contains("\"Regal Shard\"") && !f[hide..].contains("Regal Shard"));
        assert!(!f.contains("any other") && !f.contains("\"Gold\""));
        s.categories[0].items[3].value = 0.01; // thin and cheap: left to the source
        assert!(!build(&s, "", "Mine.filter", &p, None).contains("Regal Shard"));
        // No Exalted rate in the price data: every price reads as 0, nothing may be hidden.
        let mut none = s.clone();
        none.rates.exalted = 0.0;
        assert!(!build(&none, "", "Mine.filter", &p, None).contains("\nHide"));
        assert!(!f.contains("Rarity Normal") && f.ends_with("Show # mine\n"));
        // At exactly the floor an item stays.
        p.strict = "3".into();
        s.categories[0].items[2].value = 1.0 / 80.0;
        assert!(!build(&s, "", "Mine.filter", &p, None).contains("\nHide"));
        // Bases the game doesn't know are left out of the Hide rules too.
        p.strict = "4".into();
        let known: HashSet<String> = ["Divine Orb".to_string()].into();
        assert!(!build(&s, "", "Mine.filter", &p, Some(&known)).contains("\nHide"));
    }

    #[test]
    fn strictness_setting_follows_the_source_or_the_picked_level() {
        let src = "# VERSION:  1.0.3\n# TYPE:     3-STRICT\n";
        assert_eq!(source_level(src), Some(3));
        assert_eq!(source_level("# TYPE: 9-X\nShow\n"), None);
        assert_eq!(strict_level("", src), None);
        assert_eq!(strict_level("auto", src), Some(3));
        assert_eq!(strict_level("auto", "Show\n"), Some(0));
        assert_eq!(strict_level("6", src), Some(6));
        assert_eq!(strict_level("7", src), None);
    }

    #[test]
    fn restrict_switches_only_the_rules_that_differ_between_levels() {
        let row = |want: &str| {
            let l = STRICTNESS.lines().find(|l| l.starts_with(want)).unwrap();
            l.split_once(' ').unwrap().1.to_string()
        };
        let (off, hide) = (row("SSSS--- "), row("SSSSHHH "));
        let src = format!(
            "# TYPE:     3-STRICT\r\n\r\nShow # %D3 {off} !x\r\n\tRarity Rare\r\n\tSetFontSize 40\r\n\r\nShow # {hide} !x\r\n\tPlayAlertSound 2 300\r\n\tRarity Magic\r\n\r\n# note\r\nShow # mine\r\n\tPlayAlertSound 1 300\r\n"
        );
        let f = restrict(&src, 4);
        assert!(f.contains(&format!(
            "#Show # %D3 {off} !x\r\n#\tRarity Rare\r\n#\tSetFontSize 40\r\n\r\n"
        )));
        assert!(f.contains(&format!(
            "Hide # {hide} !x\r\n\tRarity Magic\r\n\r\n# note\r\n"
        )));
        assert!(f.ends_with("Show # mine\r\n\tPlayAlertSound 1 300\r\n"));
        assert_eq!(restrict(&src, 3), src);
        // Back down again, from the stricter file.
        let strict = f.replace("3-STRICT", "4-VERY-STRICT");
        assert!(
            restrict(&strict, 3).contains(&format!("\nShow # %D3 {off} !x\r\n\tRarity Rare\r\n"))
        );
        // A rule the user switched off themselves stays off; a filter without a level is left alone.
        let mine = src.replace(&format!("Show # {hide}"), &format!("#Show # {hide}"));
        assert!(restrict(&mine, 4).contains(&format!("#Show # {hide}")));
        assert_eq!(restrict("Show # mine\n", 6), "Show # mine\n");
        // Lines indented with spaces belong to the block too, and a condition the user commented out stays out.
        let own = format!("# TYPE: 3-STRICT\nShow # {off}\n    Rarity Rare\n\nShow # {hide}\n#\tItemLevel >= 80\n\tRarity Magic\n");
        let f = restrict(&own, 4);
        assert!(f.contains(&format!("#Show # {off}\n#    Rarity Rare\n\n")));
        assert!(f.ends_with(&format!(
            "Hide # {hide}\n#\tItemLevel >= 80\n\tRarity Magic\n"
        )));
    }

    /// EXILEKIT_LEVELS=<folder with NeverSink's seven levels as 0.filter ... 6.filter> cargo test -- --ignored every_level
    #[test]
    #[ignore]
    fn every_level_turns_into_every_other_one() {
        let dir = std::env::var("EXILEKIT_LEVELS").unwrap();
        // The rules in force: active lines without looks (a published Hide has fewer) and comments.
        let rules = |t: &str| {
            t.lines()
                .map(|l| l.trim_end().to_string())
                .filter(|l| !l.is_empty() && !l.starts_with('#'))
                .filter(|l| {
                    !["\tPlayAlertSound", "\tPlayEffect", "\tMinimapIcon"]
                        .iter()
                        .any(|k| l.starts_with(k))
                })
                .collect::<Vec<_>>()
        };
        let all: Vec<String> = (0..7)
            .map(|i| std::fs::read_to_string(format!("{dir}/{i}.filter")).unwrap())
            .collect();
        for from in &all {
            for (to, want) in all.iter().enumerate() {
                assert_eq!(rules(&restrict(from, to)), rules(want), "to {to}");
            }
        }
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
        let g = groups(&snap(), &prof(&t, &["UncutGems".into()]), None).tiers;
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
        let g = groups(&snap(), &prof(&t, &[]), None).tiers;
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
    /// json>] [EXILEKIT_SETTINGS=<copy of a settings.json: its first profile's tiers>] [EXILEKIT_STRICT=4]
    /// cargo test -- --ignored live_filter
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
        let mut p = std::env::var("EXILEKIT_SETTINGS").map_or_else(
            |_| prof(&tiers(), &[]),
            |f| crate::settings::Settings::load(Path::new(&f)).filter_profiles[0].clone(),
        );
        p.strict = std::env::var("EXILEKIT_STRICT").unwrap_or_default();
        let out = write(
            &snap,
            Path::new(&std::env::var("EXILEKIT_FILTER").unwrap()),
            &p,
            known.as_ref(),
        )
        .unwrap();
        println!("{}", out.display());
    }
}
