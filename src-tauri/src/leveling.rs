//! Leveling helper. Reads the game's own build-planner exports (`Documents/My Games/Path of Exile 2/BuildPlanner/
//! *.build`, read only), groups them into guides by their link, and stages each file by the level range at the start
//! of its name ("1-40 - ...", "41-65 (Campaign Finish) - ..."; a file without one is the last stage). The level comes
//! from Client.txt ("<name> (<class>) is now level <n>").
use regex::Regex;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap};
use std::io::{Read, Seek, SeekFrom};
use std::path::Path;
use std::sync::LazyLock;

static RE_RANGE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^(\d+)\s*-\s*(\d+)").unwrap());
static RE_LEVEL: LazyLock<Regex> =
    // System lines only ("] : "); chat is "] @From Name: ..." / "] Name: ...", so typed text can't fake a level-up.
    LazyLock::new(|| Regex::new(r"\] : (\S+) \(([^)]+)\) is now level (\d+)\s*$").unwrap());

#[derive(Deserialize)]
struct File {
    #[serde(default)]
    author: String,
    #[serde(default)]
    link: String,
    #[serde(default)]
    passives: Vec<serde_json::Value>,
    #[serde(default)]
    skills: Vec<RawSkill>,
}
#[derive(Deserialize)]
struct RawSkill {
    id: String,
    #[serde(default)]
    support_skills: Vec<Id>,
}
#[derive(Deserialize)]
struct Id {
    id: String,
}

#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct Skill {
    pub gem: String,
    pub supports: Vec<String>,
}
#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct Stage {
    pub label: String,
    pub from: u32,
    pub to: Option<u32>,
    pub passives: usize,
    pub skills: Vec<Skill>,
}
#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct Guide {
    /// The guide's link (or its file name without one): what settings remember.
    pub key: String,
    pub title: String,
    pub author: String,
    pub link: String,
    /// Newest file change of the guide, ms since 1970: the default guide is the newest one.
    pub modified: u64,
    pub stages: Vec<Stage>,
}

/// "Metadata/Items/Gems/SupportGemMartialTempo" -> its in-game name, or "Martial Tempo" without one.
pub fn gem_name(id: &str, names: &HashMap<String, String>) -> String {
    if let Some(n) = names.get(id) {
        return n.clone();
    }
    let s = id.rsplit('/').next().unwrap_or(id);
    let s = s
        .strip_prefix("SkillGem")
        .or_else(|| s.strip_prefix("SupportGem"))
        .unwrap_or(s);
    let mut out = String::new();
    for c in s.chars() {
        if c.is_uppercase() && !out.is_empty() {
            out.push(' ');
        }
        out.push(c);
    }
    out
}

pub fn guides(dir: &Path, names: &HashMap<String, String>) -> Vec<Guide> {
    let mut by: BTreeMap<String, Guide> = BTreeMap::new();
    for e in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        let p = e.path();
        if p.extension().and_then(|x| x.to_str()) != Some("build") {
            continue;
        }
        let Some(f) = std::fs::read_to_string(&p)
            .ok()
            .and_then(|t| serde_json::from_str::<File>(&t).ok())
        else {
            continue;
        };
        let stem = p
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("")
            .to_string();
        let (label, title) = stem.split_once(" - ").unwrap_or((&stem, &stem));
        let range = RE_RANGE
            .captures(label)
            .map(|c| (c[1].parse().unwrap_or(1), c[2].parse().ok()));
        let modified = e
            .metadata()
            .and_then(|m| m.modified())
            .ok()
            .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
            .map_or(0, |d| d.as_millis() as u64);
        let key = if f.link.is_empty() {
            stem.clone()
        } else {
            f.link.clone()
        };
        let g = by.entry(key.clone()).or_insert_with(|| Guide {
            key,
            title: String::new(),
            author: f.author.clone(),
            link: f.link.clone(),
            modified: 0,
            stages: vec![],
        });
        // File names get cut at different lengths ("...EARTHQUAK"): the longest one is the full title.
        let title = title.trim_end_matches(['.', ' ']);
        if title.len() > g.title.len() {
            g.title = title.to_string();
        }
        g.modified = g.modified.max(modified);
        g.stages.push(Stage {
            label: label.trim().to_string(),
            from: range.map_or(0, |r| r.0),
            to: range.and_then(|r| r.1),
            passives: f.passives.len(),
            skills: f
                .skills
                .iter()
                .map(|s| Skill {
                    gem: gem_name(&s.id, names),
                    supports: s
                        .support_skills
                        .iter()
                        .map(|x| gem_name(&x.id, names))
                        .collect(),
                })
                .collect(),
        });
    }
    let mut out: Vec<Guide> = by.into_values().collect();
    for g in &mut out {
        let last = g.stages.iter().filter_map(|s| s.to).max().unwrap_or(0);
        for s in &mut g.stages {
            if s.to.is_none() {
                s.from = last + 1; // "Endgame + Maps", "Default Setup": after the ranged stages
            }
        }
        g.stages
            .sort_by(|a, b| (a.from, &a.label).cmp(&(b.from, &b.label)));
    }
    out.sort_by_key(|g| std::cmp::Reverse(g.modified));
    out
}

/// A level-up line of Client.txt -> (character, level).
pub fn level_up(line: &str) -> Option<(String, u32)> {
    let c = RE_LEVEL.captures(line)?;
    Some((c[1].to_string(), c[3].parse().ok()?))
}

/// Level-ups in the log, newest first, read backwards in 1 MB chunks (the log grows to 100+ MB, so it is never
/// loaded whole); `f` returns true to stop.
fn scan_back(path: &Path, mut f: impl FnMut((String, u32)) -> bool) {
    const CHUNK: u64 = 1 << 20;
    let Ok(mut file) = std::fs::File::open(path) else {
        return;
    };
    let mut end = file.metadata().map_or(0, |m| m.len());
    let mut tail: Vec<u8> = Vec::new();
    while end > 0 {
        let start = end.saturating_sub(CHUNK);
        let mut buf = vec![0; (end - start) as usize];
        if file.seek(SeekFrom::Start(start)).is_err() || file.read_exact(&mut buf).is_err() {
            return;
        }
        buf.extend_from_slice(&tail);
        // The first line of a chunk may be cut: keep it for the next (earlier) chunk.
        let cut = if start > 0 {
            buf.iter()
                .position(|&b| b == b'\n')
                .map_or(buf.len(), |i| i + 1)
        } else {
            0
        };
        for l in String::from_utf8_lossy(&buf[cut..])
            .lines()
            .rev()
            .filter_map(level_up)
        {
            if f(l) {
                return;
            }
        }
        tail = buf[..cut].to_vec();
        end = start;
    }
}

/// The newest level-up of `who` (or of anyone when empty). Party members' level-ups are in the log too.
pub fn last_level(path: &Path, who: &str) -> Option<(String, u32)> {
    let mut found = None;
    scan_back(path, |l| {
        let hit = who.is_empty() || l.0 == who;
        if hit {
            found = Some(l);
        }
        hit
    });
    found
}

/// Up to 12 characters with level-ups in the log, newest first, with their last level.
pub fn characters(path: &Path) -> Vec<(String, u32)> {
    let mut seen: Vec<(String, u32)> = vec![];
    scan_back(path, |l| {
        if !seen.iter().any(|s| s.0 == l.0) {
            seen.push(l);
        }
        seen.len() >= 12
    });
    seen
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stages_levels_and_names() {
        let dir = std::env::temp_dir().join(format!("exilekit-lvl-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let file = |n: &str, skills: &str| {
            let j = format!(
                r#"{{"author":"Someone","link":"https://example.com/g","passives":[{{"id":"a"}}],"skills":{skills}}}"#
            );
            std::fs::write(dir.join(format!("{n}.build")), j).unwrap();
        };
        file("41-65 (Campaign Finish) - [1.0] Test Guid", "[]");
        file(
            "1-40 - [1.0] Test Guide",
            r#"[{"id":"Metadata/Items/Gems/SkillGemEarthquake","support_skills":[{"id":"Metadata/Items/Gems/SupportGemMartialTempo"}]}]"#,
        );
        file("Endgame + Maps - [1.0] Test Gu", "[]");
        std::fs::write(dir.join("notes.txt"), "x").unwrap();
        let names = HashMap::from([(
            "Metadata/Items/Gems/SupportGemMartialTempo".to_string(),
            "Rapid Attacks I".to_string(),
        )]);
        let g = guides(&dir, &names);
        assert_eq!(g.len(), 1);
        assert_eq!(g[0].title, "[1.0] Test Guide");
        let st: Vec<_> = g[0]
            .stages
            .iter()
            .map(|s| (s.label.as_str(), s.from, s.to))
            .collect();
        assert_eq!(
            st,
            [
                ("1-40", 1, Some(40)),
                ("41-65 (Campaign Finish)", 41, Some(65)),
                ("Endgame + Maps", 66, None)
            ]
        );
        assert_eq!(
            g[0].stages[0].skills[0],
            Skill {
                gem: "Earthquake".into(),
                supports: vec!["Rapid Attacks I".into()]
            }
        );

        let log = dir.join("Client.txt");
        let mut t = String::from(
            "2026/12/13 10:00:00 1 2 [INFO Client 1] : Testchar (Warrior) is now level 25\n",
        );
        t.push_str(&"filler line without a level\n".repeat(80_000)); // > 1 chunk after it
        t.push_str(
            "2026/12/13 11:00:00 1 2 [INFO Client 1] : Testchar (Warrior) is now level 26\n",
        );
        t.push_str(&"filler line\n".repeat(10));
        std::fs::write(&log, &t).unwrap();
        t.push_str("2026/12/13 11:01:00 1 2 [INFO Client 1] : Partymate (Monk) is now level 9\n");
        std::fs::write(&log, &t).unwrap();
        assert_eq!(last_level(&log, "Testchar"), Some(("Testchar".into(), 26)));
        assert_eq!(last_level(&log, ""), Some(("Partymate".into(), 9)));
        assert_eq!(
            characters(&log),
            [("Partymate".to_string(), 9), ("Testchar".to_string(), 26)]
        );
        std::fs::write(&log, &t[..t.find("level 26").unwrap() - 40]).unwrap();
        assert_eq!(last_level(&log, "Testchar"), Some(("Testchar".into(), 25)));
        // Chat can't fake a level-up.
        assert_eq!(
            level_up("2026/12/13 1 2 [INFO Client 1] @From Other: Bob (Monk) is now level 9"),
            None
        );
        assert_eq!(
            level_up("2026/12/13 1 2 [INFO Client 1] Other: Bob (Monk) is now level 9"),
            None
        );
        std::fs::remove_dir_all(dir).unwrap();
    }

    /// Reads the real build files and game log (read only). `cargo test -- --ignored real_build_files --nocapture`
    #[test]
    #[ignore]
    fn real_build_files() {
        let docs = std::env::var("USERPROFILE").unwrap()
            + r"\Documents\My Games\Path of Exile 2\BuildPlanner";
        for g in guides(Path::new(&docs), &HashMap::new()) {
            println!("{} by {}", g.title, g.author);
            for s in &g.stages {
                println!(
                    "  {} [{}..{:?}] {} skills, {} passives",
                    s.label,
                    s.from,
                    s.to,
                    s.skills.len(),
                    s.passives
                );
            }
        }
        let log = crate::whisper::log_path().expect("game log");
        let t = std::time::Instant::now();
        println!(
            "newest level-up: {:?} in {:?}",
            last_level(&log, "").map(|l| l.1),
            t.elapsed()
        );
        let t = std::time::Instant::now();
        println!("{} characters in {:?}", characters(&log).len(), t.elapsed());
    }
}
