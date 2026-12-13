//! Trade whispers from the game's own log (logs/Client.txt). Read only: ExileKit never types or sends anything.
use regex::Regex;
use serde::Serialize;
use std::io::{Read, Seek, SeekFrom};
use std::path::PathBuf;
use std::sync::LazyLock;
use std::time::Duration;

#[derive(Serialize, Clone, Debug, Default, PartialEq)]
pub struct Whisper {
    pub from: String,
    pub item: String,
    /// "3 divine", or for a bulk trade what the buyer offers ("1 Divine Orb").
    pub price: String,
    pub league: String,
    pub tab: Option<String>,
    /// Stash position as the whisper gives it (1-based, like the game's grid).
    pub left: Option<u32>,
    pub top: Option<u32>,
    /// Anything the buyer wrote after the standard text.
    pub note: String,
}

static RE_ITEM: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^Hi, I would like to buy your (.+) listed for ([\d.]+ \S+) in (.+)$").unwrap()
});
static RE_TAB: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"^\(stash tab "([^"]*)"; position: left (\d+), top (\d+)\)\s*(.*)$"#).unwrap()
});
static RE_BULK: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^Hi, I'd like to buy your (.+) for my (.+) in (.+)$").unwrap());

/// A buy whisper from a log line ("... @From <GUILD> Name: Hi, I would like to buy your ..."); None for anything else.
pub fn parse(line: &str) -> Option<Whisper> {
    let rest = &line[line.find("@From ")? + 6..];
    let (who, msg) = rest.split_once(": ")?;
    let from = match who.strip_prefix('<') {
        Some(g) => g.split_once("> ").map_or(who, |(_, n)| n),
        None => who,
    }
    .trim()
    .to_string();
    let msg = msg.trim();
    if let Some(c) = RE_ITEM.captures(msg) {
        let mut w = Whisper {
            from,
            item: c[1].to_string(),
            price: c[2].to_string(),
            ..Default::default()
        };
        let tail = &c[3];
        match tail.find(" (stash tab \"") {
            Some(i) => {
                w.league = tail[..i].to_string();
                if let Some(t) = RE_TAB.captures(&tail[i + 1..]) {
                    w.tab = Some(t[1].to_string());
                    w.left = t[2].parse().ok();
                    w.top = t[3].parse().ok();
                    w.note = t[4].to_string();
                }
            }
            None => w.league = tail.trim_end_matches('.').to_string(),
        }
        return Some(w);
    }
    let c = RE_BULK.captures(msg)?;
    Some(Whisper {
        from,
        item: c[1].to_string(),
        price: c[2].to_string(),
        league: c[3].trim_end_matches('.').to_string(),
        ..Default::default()
    })
}

/// The game's log in the install folder (Steam library or the standalone client's usual place).
pub fn log_path() -> Option<PathBuf> {
    crate::gamesound::game_install()
        .map(|d| d.join("logs/Client.txt"))
        .filter(|p| p.is_file())
}

/// Follow the log from its current end and call `on` for each new buy whisper, while `enabled()` is true.
/// Survives the file being missing, recreated or truncated. Never returns.
/// Follows the game's log from its end and hands each new line to `on` (whispers, level-ups).
pub fn watch(on: impl Fn(&str), enabled: impl Fn() -> bool) {
    let mut cur: Option<(PathBuf, std::fs::File, u64)> = None;
    let mut partial = String::new();
    loop {
        std::thread::sleep(Duration::from_millis(500));
        if !enabled() {
            cur = None; // start again from the end when turned back on
            continue;
        }
        if cur.is_none() {
            cur = log_path().and_then(|p| {
                let mut f = std::fs::File::open(&p).ok()?;
                let end = f.seek(SeekFrom::End(0)).ok()?;
                Some((p, f, end))
            });
            partial.clear();
            if cur.is_none() {
                std::thread::sleep(Duration::from_secs(5));
                continue;
            }
        }
        let (path, f, pos) = cur.as_mut().unwrap();
        let len = std::fs::metadata(path.as_path())
            .map(|m| m.len())
            .unwrap_or(0);
        if len < *pos {
            cur = None; // truncated or replaced
            continue;
        }
        if len == *pos {
            continue;
        }
        let mut buf = Vec::new();
        if f.seek(SeekFrom::Start(*pos)).is_err() || f.read_to_end(&mut buf).is_err() {
            cur = None;
            continue;
        }
        *pos += buf.len() as u64;
        partial.push_str(&String::from_utf8_lossy(&buf));
        while let Some(i) = partial.find('\n') {
            let line: String = partial.drain(..=i).collect();
            on(line.trim_end());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_trade_site_whispers() {
        let w = parse("2026/12/13 12:00:00 1 abc [INFO Client 1] @From <GUILD> Buyer_1: Hi, I would like to buy your Surefooted Sigil Jade Amulet listed for 3 divine in Conquerors of Wraeclast (stash tab \"SALE\"; position: left 2, top 12) still there?").unwrap();
        assert_eq!(w.from, "Buyer_1");
        assert_eq!(w.item, "Surefooted Sigil Jade Amulet");
        assert_eq!(w.price, "3 divine");
        assert_eq!(w.league, "Conquerors of Wraeclast");
        assert_eq!(
            (w.tab.as_deref(), w.left, w.top),
            (Some("SALE"), Some(2), Some(12))
        );
        assert_eq!(w.note, "still there?");

        let b = parse("x [INFO Client 1] @From Seller: Hi, I'd like to buy your 10 Exalted Orb for my 1 Divine Orb in Conquerors of Wraeclast.").unwrap();
        assert_eq!(
            (b.item.as_str(), b.price.as_str(), b.league.as_str()),
            ("10 Exalted Orb", "1 Divine Orb", "Conquerors of Wraeclast")
        );

        assert!(parse("x [INFO Client 1] @From Friend: hello").is_none());
        assert!(parse(
            "x [INFO Client 1] @To Seller: Hi, I would like to buy your X listed for 1 divine in L"
        )
        .is_none());
    }
}
