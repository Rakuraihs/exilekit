// Windows GUI subsystem in every build: no console window ever opens next to the game.
#![windows_subsystem = "windows"]

mod econ;
mod filter;
mod gamesound;
mod input;
mod item;
mod leveling;
mod settings;
mod trade;
mod whisper;

use econ::{Econ, EconItem, Rates, Snapshot};
use item::Item;
use serde::Serialize;
use settings::{Settings, ACTIONS};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use tauri::menu::{Menu, MenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{
    AppHandle, Emitter, Manager, PhysicalPosition, State, WebviewUrl, WebviewWindowBuilder,
    WindowEvent,
};
use tauri_plugin_global_shortcut::{GlobalShortcutExt, Shortcut, ShortcutState};
use tauri_plugin_notification::NotificationExt;
use tauri_plugin_opener::OpenerExt;
use trade::{SearchSpec, Trade, TradeResult};

const UA: &str = concat!(
    "ExileKit/",
    env!("CARGO_PKG_VERSION"),
    " (+https://github.com/Rakuraihs/exilekit)"
);
const REPO_API: &str = "https://api.github.com/repos/Rakuraihs/exilekit/releases/latest";

struct AppState {
    settings: Mutex<Settings>,
    settings_path: PathBuf,
    econ: Econ,
    trade: Trade,
    shortcuts: Mutex<Vec<(Shortcut, String)>>,
    hotkey_errors: Mutex<HashMap<String, String>>,
    hotkeys_on: AtomicBool,
    hotkeys_disabled: bool,
    recent: Mutex<Vec<PriceResult>>,
    popup_shown_at: Mutex<Option<Instant>>,
    /// Pinned popup windows ("pin-N") and the price result each one shows.
    pins: Mutex<HashMap<String, serde_json::Value>>,
    /// Newest (character, level) seen in the game's log.
    level: Mutex<Option<(String, u32)>>,
    /// The character whose level was last searched for in the log (also when none was found: no rescans).
    level_scanned: Mutex<Option<String>>,
    pin_seq: std::sync::atomic::AtomicU32,
    filter_status: Mutex<Option<FilterStatus>>,
}

#[derive(Serialize, Clone)]
struct FilterStatus {
    at: i64,
    /// Written ExileKit copies.
    written: Vec<String>,
    /// One line per filter that could not be built.
    errors: Vec<String>,
}

#[derive(Serialize, Clone)]
struct NinjaHit {
    key: String,
    category: String,
    item: EconItem,
    change24: Option<f64>,
}

#[derive(Serialize, Clone)]
struct PriceResult {
    item: Item,
    rates: Rates,
    ninja: Vec<NinjaHit>,
    spec: Option<SearchSpec>,
    trade: Option<TradeResult>,
    trade_error: Option<String>,
    checked_at: i64,
}

#[derive(Serialize)]
struct EconView {
    snapshot: Arc<Snapshot>,
    change24: HashMap<String, f64>,
    leagues: Vec<econ::League>,
}

#[derive(Serialize)]
struct ActionInfo {
    id: &'static str,
    label: &'static str,
    screen: &'static str,
    default: &'static str,
    current: String,
    error: Option<String>,
}

#[derive(Serialize)]
struct UpdateInfo {
    current: String,
    latest: String,
    newer: bool,
    url: String,
    notes: String,
}

fn now() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

/// Show a window without taking focus from the game (a fullscreen game would minimise otherwise).
fn show_no_activate(w: &tauri::WebviewWindow) {
    #[cfg(windows)]
    if let Ok(h) = w.hwnd() {
        use windows_sys::Win32::UI::WindowsAndMessaging::{ShowWindow, SW_SHOWNOACTIVATE};
        unsafe { ShowWindow(h.0 as _, SW_SHOWNOACTIVATE) };
        return;
    }
    let _ = w.show();
}

/// The whisper sound: the game's own alert sound 2, decoded once from the install.
fn whisper_sound() {
    #[cfg(windows)]
    {
        use windows_sys::Win32::Media::Audio::{PlaySoundW, SND_ASYNC, SND_MEMORY, SND_NODEFAULT};
        static WAV: std::sync::OnceLock<Option<Vec<u8>>> = std::sync::OnceLock::new();
        let wav = WAV.get_or_init(|| {
            let bank = std::fs::read(gamesound::bank_path()?).ok()?;
            gamesound::alert_wav(&bank, 2).ok()
        });
        // SND_MEMORY plays from the static buffer, which lives for the whole run. No game install = no sound.
        if let Some(b) = wav {
            unsafe {
                PlaySoundW(
                    b.as_ptr() as _,
                    std::ptr::null_mut(),
                    SND_MEMORY | SND_ASYNC | SND_NODEFAULT,
                );
            }
        }
    }
}

/// Shows an overlay window (whisper, leveling) where it was last moved to, else top centre of the main screen,
/// without taking focus from the game.
fn show_overlay(
    app: &AppHandle,
    label: &str,
    pos: Option<(i32, i32)>,
    y: i32,
) -> Option<tauri::WebviewWindow> {
    let w = app.get_webview_window(label)?;
    if !w.is_visible().unwrap_or(false) {
        let pos = pos.or_else(|| {
            let m = w.primary_monitor().ok()??;
            let size = w.outer_size().ok()?;
            Some((
                m.position().x + (m.size().width as i32 - size.width as i32) / 2,
                m.position().y + y,
            ))
        });
        if let Some((x, y)) = pos {
            let _ = w.set_position(PhysicalPosition::new(x, y));
        }
        show_no_activate(&w);
    }
    Some(w)
}

fn on_whisper(app: &AppHandle, wh: whisper::Whisper) {
    if let Some(w) = show_overlay(app, "whisper", settings(app).whisper_pos, 80) {
        let _ = w.emit_to("whisper", "whisper", wh);
        whisper_sound();
    }
}

/// A level-up in the game's log: remember it and, if on, pop the leveling helper up for a few seconds.
fn on_level(app: &AppHandle, lv: (String, u32)) {
    let s = settings(app);
    if s.level_char.is_empty() {
        follow(app, &lv.0); // the first character seen levelling; the Leveling page can change it
    } else if s.level_char != lv.0 {
        return; // a party member
    }
    *app.state::<AppState>().level.lock().unwrap() = Some(lv);
    if s.level_overlay {
        let open = app
            .get_webview_window("level")
            .is_some_and(|w| w.is_visible().unwrap_or(false));
        if let Some(w) = show_overlay(app, "level", s.level_pos, 240) {
            // Already open (e.g. by the hotkey): refresh only; else show it for a few seconds.
            let _ = w.emit_to("level", "level-show", (!open).then_some(true));
        }
    }
}

/// Remember which character the leveling helper follows (party members level up in the same log).
fn follow(app: &AppHandle, name: &str) {
    app.state::<AppState>().settings.lock().unwrap().level_char = name.to_string();
    persist(app);
}

#[derive(Serialize)]
struct LevelInfo {
    level: Option<(String, u32)>,
    guides: Vec<leveling::Guide>,
    dir: String,
}

/// The build-planner guides with in-game gem names, and the character's level from the game's log.
#[tauri::command]
async fn leveling(app: AppHandle) -> LevelInfo {
    let names = app.state::<AppState>().econ.gem_names().await;
    let dir = app
        .path()
        .document_dir()
        .map(|d| {
            d.join("My Games")
                .join("Path of Exile 2")
                .join("BuildPlanner")
        })
        .unwrap_or_default();
    let who = settings(&app).level_char;
    let mut level = app.state::<AppState>().level.lock().unwrap().clone();
    let scanned = app
        .state::<AppState>()
        .level_scanned
        .lock()
        .unwrap()
        .clone();
    let stale = level.as_ref().is_none_or(|l| !who.is_empty() && l.0 != who);
    if stale && scanned.as_deref() != Some(who.as_str()) {
        let w = who.clone();
        level = tauri::async_runtime::spawn_blocking(move || {
            whisper::log_path().and_then(|p| leveling::last_level(&p, &w))
        })
        .await
        .ok()
        .flatten();
        *app.state::<AppState>().level_scanned.lock().unwrap() = Some(who.clone());
        *app.state::<AppState>().level.lock().unwrap() = level.clone();
        if let (true, Some(l)) = (who.is_empty(), &level) {
            follow(&app, &l.0);
        }
    }
    let d = dir.clone();
    let guides = tauri::async_runtime::spawn_blocking(move || leveling::guides(&d, &names))
        .await
        .unwrap_or_default();
    LevelInfo {
        level,
        guides,
        dir: dir.display().to_string(),
    }
}

/// Characters with level-ups in the game's log, newest first (to pick which one is you).
#[tauri::command]
async fn level_chars() -> Vec<(String, u32)> {
    tauri::async_runtime::spawn_blocking(|| {
        whisper::log_path()
            .map(|p| leveling::characters(&p))
            .unwrap_or_default()
    })
    .await
    .unwrap_or_default()
}

#[tauri::command]
fn hide_level(app: AppHandle) {
    if let Some(w) = app.get_webview_window("level") {
        let _ = w.hide();
    }
}

/// "Start with Windows": the state lives in Windows itself (the user's Run entry), not in settings.json.
#[tauri::command]
fn autostart(app: AppHandle) -> bool {
    use tauri_plugin_autostart::ManagerExt;
    app.autolaunch().is_enabled().unwrap_or(false)
}

#[tauri::command]
fn set_autostart(app: AppHandle, on: bool) -> Result<(), String> {
    use tauri_plugin_autostart::ManagerExt;
    let m = app.autolaunch();
    if on { m.enable() } else { m.disable() }.map_err(|e| e.to_string())
}

#[tauri::command]
fn hide_whisper(app: AppHandle) {
    if let Some(w) = app.get_webview_window("whisper") {
        let _ = w.hide();
    }
}

/// Where the game's log is, for the Settings page ("" when the game folder isn't found).
#[tauri::command]
fn whisper_log() -> String {
    whisper::log_path()
        .map(|p| p.display().to_string())
        .unwrap_or_default()
}

fn settings(app: &AppHandle) -> Settings {
    app.state::<AppState>().settings.lock().unwrap().clone()
}

fn persist(app: &AppHandle) {
    let st = app.state::<AppState>();
    let s = st.settings.lock().unwrap().clone();
    if let Err(e) = s.save(&st.settings_path) {
        eprintln!("settings save failed: {e}");
    }
    // Each window keeps its own copy; without this a stale copy overwrites newer changes on its next save.
    let _ = app.emit("settings-changed", &s);
}

// ---------- hotkeys ----------

fn rebuild_shortcuts(app: &AppHandle) {
    let st = app.state::<AppState>();
    let s = settings(app);
    let mut list = Vec::new();
    let mut errors = HashMap::new();
    for (id, _, _, _) in ACTIONS {
        let acc = s.hotkeys.get(*id).cloned().unwrap_or_default();
        if acc.trim().is_empty() {
            continue;
        }
        match acc.parse::<Shortcut>() {
            Ok(sc) if list.iter().any(|(o, _): &(Shortcut, String)| *o == sc) => {
                errors.insert(id.to_string(), "Already used by another action".into());
            }
            Ok(sc) => list.push((sc, id.to_string())),
            Err(e) => {
                errors.insert(id.to_string(), format!("Not a valid shortcut: {e}"));
            }
        }
    }
    *st.shortcuts.lock().unwrap() = list;
    *st.hotkey_errors.lock().unwrap() = errors;
    let was_on = st.hotkeys_on.swap(false, Ordering::SeqCst);
    let _ = app.global_shortcut().unregister_all();
    if was_on {
        set_hotkeys(app, true);
    }
}

fn set_hotkeys(app: &AppHandle, on: bool) {
    let st = app.state::<AppState>();
    if st.hotkeys_disabled || st.hotkeys_on.swap(on, Ordering::SeqCst) == on {
        return;
    }
    let gs = app.global_shortcut();
    if on {
        let list = st.shortcuts.lock().unwrap().clone();
        for (sc, id) in list {
            if let Err(e) = gs.register(sc) {
                st.hotkey_errors.lock().unwrap().insert(
                    id,
                    format!("Windows refused it (another app owns it?): {e}"),
                );
            }
        }
    } else {
        let _ = gs.unregister_all();
    }
}

/// Hotkeys exist only while the game (or ExileKit) is focused, so Ctrl+E etc. still work in other apps.
fn watch_focus(app: AppHandle) {
    std::thread::spawn(move || loop {
        let (title, ours) = input::foreground();
        let only_game = app
            .state::<AppState>()
            .settings
            .lock()
            .unwrap()
            .hotkeys_only_in_game;
        set_hotkeys(&app, !only_game || ours || input::game_focused(&title));
        std::thread::sleep(Duration::from_millis(300));
    });
}

fn on_hotkey(app: &AppHandle, sc: &Shortcut) {
    let action = {
        let st = app.state::<AppState>();
        let list = st.shortcuts.lock().unwrap();
        list.iter().find(|(s, _)| s == sc).map(|(_, a)| a.clone())
    };
    let Some(action) = action else { return };
    let app = app.clone();
    match action.as_str() {
        "price_check" => {
            tauri::async_runtime::spawn(async move {
                if let Some(text) = copy_hovered(&app).await {
                    show_popup(&app);
                    let _ = app.emit_to("popup", "price-start", ());
                    let r = price(&app, &text).await;
                    let _ = app.emit_to("popup", "price-result", &r);
                }
            });
        }
        "trade_link" => {
            tauri::async_runtime::spawn(async move {
                let Some(text) = copy_hovered(&app).await else {
                    return;
                };
                // Always search, also for currency and uniques that the price check prices from poe.ninja.
                // Errors go to the popup: Windows hides notifications while a game is fullscreen.
                let r = trade_url(&app, &text).await;
                match r {
                    Ok(url) => {
                        let _ = app.opener().open_url(&url, None::<&str>);
                    }
                    Err(e) => {
                        show_popup(&app);
                        let _ = app.emit_to(
                            "popup",
                            "price-result",
                            Err::<(), _>(format!("Trade link: {e}")),
                        );
                    }
                }
            });
        }
        "economy" | "movers" => show_main(&app, Some(&action)),
        "leveling" => match app.get_webview_window("level") {
            Some(w) if w.is_visible().unwrap_or(false) => {
                let _ = w.hide();
            }
            _ => {
                if let Some(w) = show_overlay(&app, "level", settings(&app).level_pos, 240) {
                    let _ = w.emit_to("level", "level-show", false);
                }
            }
        },
        "show_app" => {
            if let Some(w) = app.get_webview_window("main") {
                if w.is_visible().unwrap_or(false) && w.is_focused().unwrap_or(false) {
                    let _ = w.hide();
                } else {
                    show_main(&app, None);
                }
            }
        }
        _ => {}
    }
}

/// Send the game's advanced-copy keystroke and read the item text, restoring the user's clipboard.
async fn copy_hovered(app: &AppHandle) -> Option<String> {
    let restore = settings(app).restore_clipboard;
    tauri::async_runtime::spawn_blocking(move || {
        let mut cb = arboard::Clipboard::new().ok()?;
        let previous = cb.get_text().ok();
        let _ = cb.clear();
        // Let the user's own modifier keys settle so the game sees exactly Ctrl+Alt+C.
        std::thread::sleep(Duration::from_millis(40));
        input::send_copy();
        let mut found = None;
        for _ in 0..30 {
            std::thread::sleep(Duration::from_millis(20));
            if let Ok(t) = cb.get_text() {
                if t.contains("Rarity:") {
                    found = Some(t);
                    break;
                }
            }
        }
        if restore {
            match previous {
                Some(p) => {
                    let _ = cb.set_text(p);
                }
                None => {
                    let _ = cb.clear();
                }
            }
        }
        found
    })
    .await
    .ok()
    .flatten()
}

fn notify(app: &AppHandle, title: &str, body: &str) {
    let _ = app.notification().builder().title(title).body(body).show();
}

// ---------- windows ----------

fn show_main(app: &AppHandle, page: Option<&str>) {
    if let Some(w) = app.get_webview_window("main") {
        let _ = w.show();
        let _ = w.unminimize();
        let _ = w.set_focus();
        if let Some(p) = page {
            let _ = app.emit_to("main", "navigate", p);
        }
    }
}

fn show_popup(app: &AppHandle) {
    let Some(w) = app.get_webview_window("popup") else {
        return;
    };
    let s = settings(app);
    let size = w.outer_size().unwrap_or(tauri::PhysicalSize::new(440, 600));
    let (x, y) = match (s.popup_mode.as_str(), s.popup_pos) {
        ("fixed", Some(p)) => p,
        _ => {
            let (cx, cy) = input::cursor();
            let mut x = cx + 28;
            let mut y = cy - 60;
            if let Ok(mons) = w.available_monitors() {
                if let Some(m) = mons.iter().find(|m| {
                    let (p, z) = (m.position(), m.size());
                    cx >= p.x
                        && cx < p.x + z.width as i32
                        && cy >= p.y
                        && cy < p.y + z.height as i32
                }) {
                    let (p, z) = (m.position(), m.size());
                    if x + size.width as i32 > p.x + z.width as i32 {
                        x = cx - 28 - size.width as i32;
                    }
                    y = y.clamp(p.y, (p.y + z.height as i32 - size.height as i32).max(p.y));
                    x = x.max(p.x);
                }
            }
            (x, y)
        }
    };
    let _ = w.set_position(PhysicalPosition::new(x, y));
    *app.state::<AppState>().popup_shown_at.lock().unwrap() = Some(Instant::now());
    let _ = w.show();
    let _ = w.set_focus();
}

// ---------- pricing ----------

async fn trade_url(app: &AppHandle, text: &str) -> Result<String, String> {
    let it = item::parse(text).ok_or("That isn't a Path of Exile 2 item.")?;
    let s = settings(app);
    let st = app.state::<AppState>();
    let spec = st
        .trade
        .spec_for(&it, &s.league, &s.trade_status, s.stat_min_pct)
        .await?;
    Ok(st.trade.search(&spec).await?.url)
}

async fn price(app: &AppHandle, text: &str) -> Result<PriceResult, String> {
    let it = item::parse(text)
        .ok_or("That isn't a Path of Exile 2 item. Hover an item in game and press the hotkey.")?;
    let st = app.state::<AppState>();
    let s = settings(app);
    let snap = st.econ.ensure(&s.league, false).await.ok();
    let hist = st.econ.history();
    let ninja: Vec<NinjaHit> = snap
        .as_ref()
        .map(|snap| {
            econ::find(snap, &it)
                .into_iter()
                .map(|(t, e)| {
                    let key = format!("{t}/{}", e.id);
                    NinjaHit {
                        change24: hist.as_ref().and_then(|h| h.change(&key, 24)),
                        key,
                        category: t.to_string(),
                        item: e.clone(),
                    }
                })
                .collect()
        })
        .unwrap_or_default();
    let mut r = PriceResult {
        rates: snap.map(|s| s.rates.clone()).unwrap_or_default(),
        item: it,
        ninja,
        spec: None,
        trade: None,
        trade_error: None,
        checked_at: now(),
    };
    // Stackables are priced from poe.ninja. Equipment also goes to the trade site: a unique's poe.ninja price is its
    // typical copy, and the search with this copy's rolls (and corruption) shows what these rolls go for.
    let needs_trade = r.ninja.is_empty() || r.item.is_equipment();
    if needs_trade {
        match st
            .trade
            .spec_for(&r.item, &s.league, &s.trade_status, s.stat_min_pct)
            .await
        {
            Ok(spec) => {
                match st.trade.search(&spec).await {
                    Ok(t) => r.trade = Some(t),
                    Err(e) => r.trade_error = Some(e),
                }
                r.spec = Some(spec);
            }
            Err(e) => r.trade_error = Some(e),
        }
    }
    let mut recent = st.recent.lock().unwrap();
    recent.insert(0, r.clone());
    recent.truncate(30);
    Ok(r)
}

// ---------- alerts ----------

fn check_alerts(app: &AppHandle) {
    let st = app.state::<AppState>();
    let (Some(snap), hist) = (st.econ.snapshot(), st.econ.history()) else {
        return;
    };
    let mut fired = Vec::new();
    {
        let mut s = st.settings.lock().unwrap();
        for a in s.alerts.iter_mut().filter(|a| a.enabled) {
            if a.last_fired.is_some_and(|t| now() - t < 6 * 3600) {
                continue;
            }
            let Some((t, id)) = a.key.split_once('/') else {
                continue;
            };
            let Some(e) = snap
                .categories
                .iter()
                .find(|c| c.kind_type == t)
                .and_then(|c| c.items.iter().find(|i| i.id == id))
            else {
                continue;
            };
            let ex = e.value * snap.rates.exalted;
            let ch = hist.as_ref().and_then(|h| h.change(&a.key, 24));
            let hit = match a.rule.as_str() {
                "above" => ex >= a.value,
                "below" => ex <= a.value,
                "rise" => ch.is_some_and(|c| c >= a.value),
                "drop" => ch.is_some_and(|c| c <= -a.value),
                _ => false,
            };
            if hit {
                a.last_fired = Some(now());
                let change = ch.map(|c| format!(", {c:+.1}% in 24h")).unwrap_or_default();
                fired.push((a.name.clone(), format!("Now {ex:.1} exalted{change}")));
            }
        }
    }
    if !fired.is_empty() {
        persist(app);
        for (n, b) in fired {
            notify(app, &format!("Price alert: {n}"), &b);
        }
    }
}

fn refresh_loop(app: AppHandle) {
    tauri::async_runtime::spawn(async move {
        loop {
            let league = settings(&app).league;
            if app
                .state::<AppState>()
                .econ
                .ensure(&league, false)
                .await
                .is_ok()
            {
                check_alerts(&app);
                if settings(&app).filter_auto {
                    let _ = build_filter(&app);
                }
                let _ = app.emit("econ-updated", ());
            }
            tokio::time::sleep(Duration::from_secs(10 * 60)).await;
        }
    });
}

// ---------- price filter ----------

/// Rebuilds the ExileKit copy of every filter in every profile from the current prices; records the outcome for the UI.
fn build_filter(app: &AppHandle) -> Result<Vec<String>, String> {
    let s = settings(app);
    let st = app.state::<AppState>();
    let r = (|| {
        if s.filter_profiles.iter().all(|p| p.sources.is_empty()) {
            return Err("Tick at least one of your loot filters first".to_string());
        }
        let snap = st.econ.snapshot().ok_or("Prices are not loaded yet")?;
        let dir = filter::game_dir().ok_or("Path of Exile 2's filter folder was not found")?;
        let (mut written, mut errors) = (Vec::new(), Vec::new());
        let mut done = std::collections::HashSet::new();
        for p in &s.filter_profiles {
            for name in &p.sources {
                // Names come from the settings file: a bare file name only, never a path.
                if name.contains(['/', '\\']) {
                    errors.push(format!("{name}: not a file name"));
                    continue;
                }
                // One ExileKit copy per filter: the first profile that has it wins.
                if !done.insert(name.clone()) {
                    errors.push(format!(
                        "{name} is in more than one profile; built with the first one only"
                    ));
                    continue;
                }
                match filter::write(&snap, &dir.join(name), &p.tiers, &p.skip, &p.shapes) {
                    Ok(o) => written.push(
                        o.file_name()
                            .unwrap_or_default()
                            .to_string_lossy()
                            .into_owned(),
                    ),
                    Err(e) => errors.push(format!("{name}: {e}")),
                }
            }
        }
        Ok((written, errors))
    })();
    let (written, errors) = match &r {
        Ok((w, e)) => (w.clone(), e.clone()),
        Err(e) => (Vec::new(), vec![e.clone()]),
    };
    *st.filter_status.lock().unwrap() = Some(FilterStatus {
        at: now(),
        written: written.clone(),
        errors: errors.clone(),
    });
    if errors.is_empty() {
        Ok(written)
    } else {
        Err(errors.join("\n"))
    }
}

/// Creates "<name>.filter" in the game's filter folder: empty (game look + price tiers) or a copy of one of the
/// user's filters. Never overwrites a file.
#[tauri::command]
fn create_filter(name: String, copy_from: Option<String>) -> Result<String, String> {
    let name = filter::new_filter_name(&name)?;
    let name = name.as_str();
    let dir = filter::game_dir().ok_or("Path of Exile 2's filter folder was not found")?;
    let file = format!("{name}.filter");
    let path = dir.join(&file);
    if path.exists() {
        return Err(format!("{file} already exists"));
    }
    let body = match copy_from.filter(|c| !c.is_empty()) {
        Some(c) if !c.contains(['/', '\\']) => std::fs::read_to_string(dir.join(&c)).map_err(|e| format!("Could not read {c}: {e}"))?,
        Some(_) => return Err("Not a filter in the filter folder".into()),
        None => format!(
            "# {name}: created by ExileKit. Add your own rules here; ExileKit writes them with price tiers on top to \"{name}{}.filter\".\n",
            filter::SUFFIX
        ),
    };
    std::fs::write(&path, body).map_err(|e| format!("Could not create {file}: {e}"))?;
    Ok(file)
}

#[derive(Serialize)]
struct FilterInfo {
    dir: Option<String>,
    files: Vec<String>,
    status: Option<FilterStatus>,
    colors: &'static [&'static str],
    shapes: &'static [&'static str],
    /// Audio files in the filter folder, usable as a tier's custom sound.
    sounds: Vec<String>,
}

#[tauri::command]
fn filter_info(st: State<'_, AppState>) -> FilterInfo {
    let dir = filter::game_dir();
    FilterInfo {
        files: dir.as_deref().map(filter::list).unwrap_or_default(),
        sounds: dir.as_deref().map(filter::sounds).unwrap_or_default(),
        dir: dir.map(|d| d.display().to_string()),
        status: st.filter_status.lock().unwrap().clone(),
        colors: &filter::COLORS,
        shapes: &filter::SHAPES,
    }
}

/// Which items land in each tier of a profile at today's prices (same order as its tiers).
#[tauri::command]
fn filter_preview(app: AppHandle, profile: usize) -> Vec<Vec<filter::Entry>> {
    let s = settings(&app);
    let (Some(p), Some(snap)) = (
        s.filter_profiles.get(profile),
        app.state::<AppState>().econ.snapshot(),
    ) else {
        return Vec::new();
    };
    filter::groups(&snap, &p.tiers, &p.skip)
}

/// The filter-folder path of a custom sound; anything but a bare audio file name is refused.
fn sound_path(name: &str) -> Result<std::path::PathBuf, String> {
    if !filter::is_sound_file(name) {
        return Err("Use an .mp3, .wav or .ogg file".into());
    }
    Ok(filter::game_dir()
        .ok_or("Path of Exile 2's filter folder was not found")?
        .join(name))
}

/// Copies a sound the user picked into the filter folder, where the game's CustomAlertSound looks for it.
#[tauri::command]
fn add_sound(name: String, data: Vec<u8>) -> Result<String, String> {
    const MAX: usize = 5 * 1024 * 1024;
    if data.len() > MAX {
        return Err("Sound files up to 5 MB, please".into());
    }
    let p = sound_path(&name)?;
    if p.exists() {
        return Err(format!("{name} is already in the filter folder"));
    }
    std::fs::write(&p, data).map_err(|e| format!("Could not save {name}: {e}"))?;
    Ok(name)
}

/// A custom sound's bytes, for the ▶ preview.
/// The game's own `PlayAlertSound n` as WAV, read from the user's install (never copied anywhere).
#[tauri::command]
async fn game_sound(n: u8) -> Result<tauri::ipc::Response, String> {
    if !(1..=16).contains(&n) {
        return Err("Game sounds are numbered 1 to 16".into());
    }
    let p = gamesound::bank_path()
        .ok_or("Couldn't find Path of Exile 2's sound files (Steam or standalone install)")?;
    let bank = std::fs::read(&p).map_err(|e| format!("Could not read the game's sounds: {e}"))?;
    gamesound::alert_wav(&bank, n).map(tauri::ipc::Response::new)
}

#[tauri::command]
fn sound_file(name: String) -> Result<tauri::ipc::Response, String> {
    let p = sound_path(&name)?;
    std::fs::read(&p)
        .map(tauri::ipc::Response::new)
        .map_err(|e| format!("Could not read {name}: {e}"))
}

#[tauri::command]
fn write_filter(app: AppHandle) -> Result<Vec<String>, String> {
    build_filter(&app)
}

// ---------- commands ----------

#[tauri::command]
fn get_settings(st: State<'_, AppState>) -> Settings {
    st.settings.lock().unwrap().clone()
}

#[tauri::command]
fn save_settings(app: AppHandle, settings: Settings) -> Result<(), String> {
    let st = app.state::<AppState>();
    let league_changed = st.settings.lock().unwrap().league != settings.league;
    settings
        .save(&st.settings_path)
        .map_err(|e| format!("Could not save settings: {e}"))?;
    *st.settings.lock().unwrap() = settings.clone();
    let _ = app.emit("settings-changed", &settings);
    rebuild_shortcuts(&app);
    if league_changed {
        let app2 = app.clone();
        tauri::async_runtime::spawn(async move {
            let league = crate::settings(&app2).league;
            if app2
                .state::<AppState>()
                .econ
                .ensure(&league, true)
                .await
                .is_ok()
            {
                // Filters follow the league's prices right away, not at the next hourly refresh.
                if crate::settings(&app2).filter_auto {
                    let _ = build_filter(&app2);
                }
                let _ = app2.emit("econ-updated", ());
            }
        });
    }
    Ok(())
}

#[tauri::command]
fn get_actions(st: State<'_, AppState>) -> Vec<ActionInfo> {
    let s = st.settings.lock().unwrap();
    let errs = st.hotkey_errors.lock().unwrap();
    ACTIONS
        .iter()
        .map(|(id, label, screen, default)| ActionInfo {
            id,
            label,
            screen,
            default,
            current: s.hotkeys.get(*id).cloned().unwrap_or_default(),
            error: errs.get(*id).cloned(),
        })
        .collect()
}

#[tauri::command]
async fn economy(app: AppHandle, force: bool) -> Result<EconView, String> {
    let st = app.state::<AppState>();
    let league = settings(&app).league;
    let snapshot = st.econ.ensure(&league, force).await?;
    let mut change24 = HashMap::new();
    if let Some(h) = st.econ.history() {
        for c in &snapshot.categories {
            for i in &c.items {
                let key = format!("{}/{}", c.kind_type, i.id);
                if let Some(ch) = h.change(&key, 24) {
                    change24.insert(key, ch);
                }
            }
        }
    }
    Ok(EconView {
        snapshot,
        change24,
        leagues: st.econ.leagues(),
    })
}

#[derive(Serialize)]
struct Series {
    times: Vec<i64>,
    values: Vec<Option<f64>>,
}

#[tauri::command]
fn series(st: State<'_, AppState>, key: String) -> Option<Series> {
    let h = st.econ.history()?;
    Some(Series {
        times: h.times.clone(),
        values: h.series.get(&key)?.clone(),
    })
}

#[tauri::command]
async fn price_text(app: AppHandle, text: String) -> Result<PriceResult, String> {
    price(&app, &text).await
}

#[tauri::command]
async fn trade_search(st: State<'_, AppState>, spec: SearchSpec) -> Result<TradeResult, String> {
    st.trade.search(&spec).await
}

#[tauri::command]
fn recent_checks(st: State<'_, AppState>) -> Vec<PriceResult> {
    st.recent.lock().unwrap().clone()
}

#[tauri::command]
fn open_url(app: AppHandle, url: String) -> Result<(), String> {
    // Saved searches are user-typed: only ever hand http(s) links to the browser.
    if !(url.starts_with("https://") || url.starts_with("http://")) {
        return Err("Only web links can be opened".into());
    }
    app.opener()
        .open_url(url, None::<&str>)
        .map_err(|e| e.to_string())
}

/// Moves the live popup's result into its own window that stays open, so the next price check opens a fresh popup.
/// Async: creating a window from a sync command deadlocks on Windows.
#[tauri::command]
async fn pin_popup(app: AppHandle, result: serde_json::Value) -> Result<(), String> {
    let live = app.get_webview_window("popup").ok_or("No popup")?;
    let pos = live.outer_position().map_err(|e| e.to_string())?;
    let size = live.inner_size().map_err(|e| e.to_string())?;
    let st = app.state::<AppState>();
    let label = format!("pin-{}", st.pin_seq.fetch_add(1, Ordering::Relaxed));
    let shift = {
        let mut pins = st.pins.lock().unwrap();
        pins.insert(label.clone(), result);
        28 * (pins.len() as i32 - 1)
    };
    let w = WebviewWindowBuilder::new(
        &app,
        &label,
        WebviewUrl::App("index.html#/popup/pin".into()),
    )
    .title("ExileKit pinned price")
    .decorations(false)
    .always_on_top(true)
    .skip_taskbar(true)
    .resizable(true)
    .visible(false)
    .build()
    .map_err(|e| e.to_string())?;
    let _ = w.set_size(size);
    let _ = w.set_position(PhysicalPosition::new(pos.x + shift, pos.y + shift));
    let h = app.clone();
    let l = label.clone();
    w.on_window_event(move |e| {
        if let WindowEvent::Destroyed = e {
            h.state::<AppState>().pins.lock().unwrap().remove(&l);
        }
    });
    let _ = w.show();
    let _ = live.hide();
    Ok(())
}

#[tauri::command]
fn pinned_result(
    window: tauri::WebviewWindow,
    st: State<'_, AppState>,
) -> Option<serde_json::Value> {
    st.pins.lock().unwrap().get(window.label()).cloned()
}

#[tauri::command]
fn hide_popup(app: AppHandle) {
    if let Some(w) = app.get_webview_window("popup") {
        let _ = w.hide();
    }
}

/// Download the latest release's installer, check its signature against the key in tauri.conf.json, install it
/// (passive: a small progress window) and restart. On Windows the installer closes ExileKit itself.
#[tauri::command]
async fn install_update(app: AppHandle) -> Result<(), String> {
    use tauri_plugin_updater::UpdaterExt;
    let update = app
        .updater()
        .map_err(|e| e.to_string())?
        .check()
        .await
        .map_err(|e| e.to_string())?
        .ok_or("You already have the latest version.")?;
    update
        .download_and_install(|_, _| {}, || {})
        .await
        .map_err(|e| e.to_string())?;
    app.restart();
}

#[tauri::command]
fn hotkeys_state(st: State<'_, AppState>) -> bool {
    st.hotkeys_on.load(Ordering::SeqCst)
}

#[tauri::command]
async fn check_update() -> Result<UpdateInfo, String> {
    let client = reqwest::Client::builder()
        .user_agent(UA)
        .timeout(Duration::from_secs(10))
        .build()
        .map_err(|e| e.to_string())?;
    let r = client
        .get(REPO_API)
        .send()
        .await
        .map_err(|e| e.to_string())?;
    let current = env!("CARGO_PKG_VERSION").to_string();
    if r.status().as_u16() == 404 {
        return Ok(UpdateInfo {
            latest: current.clone(),
            current,
            newer: false,
            url: String::new(),
            notes: String::new(),
        });
    }
    let v: serde_json::Value = r.json().await.map_err(|e| e.to_string())?;
    let latest = v["tag_name"]
        .as_str()
        .unwrap_or("")
        .trim_start_matches('v')
        .to_string();
    let parse = |s: &str| {
        s.split('.')
            .map(|p| p.parse::<u64>().unwrap_or(0))
            .collect::<Vec<_>>()
    };
    Ok(UpdateInfo {
        newer: parse(&latest) > parse(&current),
        url: v["html_url"].as_str().unwrap_or("").to_string(),
        notes: v["body"].as_str().unwrap_or("").to_string(),
        latest,
        current,
    })
}

#[tauri::command]
fn app_info() -> serde_json::Value {
    serde_json::json!({ "version": env!("CARGO_PKG_VERSION"), "changelog": include_str!("../../CHANGELOG.md") })
}

// ---------- setup ----------

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _, _| {
            show_main(app, None)
        }))
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(tauri_plugin_autostart::init(
            tauri_plugin_autostart::MacosLauncher::LaunchAgent,
            Some(vec!["--minimized"]),
        ))
        .plugin(tauri_plugin_notification::init())
        .plugin(
            tauri_plugin_global_shortcut::Builder::new()
                .with_handler(|app, sc, ev| {
                    if ev.state() == ShortcutState::Pressed {
                        on_hotkey(app, sc);
                    }
                })
                .build(),
        )
        .setup(|app| {
            let handle = app.handle().clone();
            let config_dir = std::env::var("EXILEKIT_CONFIG_DIR")
                .map(PathBuf::from)
                .unwrap_or(app.path().app_config_dir()?);
            let cache_dir = config_dir.join("cache");
            let settings_path = config_dir.join("settings.json");
            let client = reqwest::Client::builder()
                .user_agent(UA)
                .gzip(true)
                .timeout(Duration::from_secs(15))
                .build()?;
            app.manage(AppState {
                settings: Mutex::new(Settings::load(&settings_path)),
                settings_path,
                econ: Econ::new(client.clone(), cache_dir),
                trade: Trade::new(client),
                shortcuts: Mutex::new(Vec::new()),
                hotkey_errors: Mutex::new(HashMap::new()),
                hotkeys_on: AtomicBool::new(false),
                hotkeys_disabled: std::env::var("EXILEKIT_NO_HOTKEYS").is_ok(),
                recent: Mutex::new(Vec::new()),
                popup_shown_at: Mutex::new(None),
                pins: Mutex::new(HashMap::new()),
                level: Mutex::new(None),
                level_scanned: Mutex::new(None),
                pin_seq: std::sync::atomic::AtomicU32::new(1),
                filter_status: Mutex::new(None),
            });

            let main = app.get_webview_window("main").expect("main window");
            // Test runs place the window explicitly (the owner's game is on the main screen).
            if let Ok(at) = std::env::var("EXILEKIT_AT") {
                let v: Vec<i32> = at
                    .split(',')
                    .filter_map(|p| p.trim().parse().ok())
                    .collect();
                if let [x, y, w, h] = v[..] {
                    let _ = main.set_position(PhysicalPosition::new(x, y));
                    let _ = main.set_size(tauri::PhysicalSize::new(w as u32, h as u32));
                }
            }
            if !std::env::args().any(|a| a == "--minimized") {
                let _ = main.show();
            }
            let h2 = handle.clone();
            main.on_window_event(move |e| {
                if let WindowEvent::CloseRequested { api, .. } = e {
                    if settings(&h2).close_to_tray {
                        api.prevent_close();
                        if let Some(w) = h2.get_webview_window("main") {
                            let _ = w.hide();
                        }
                    }
                }
            });

            let popup = WebviewWindowBuilder::new(
                app,
                "popup",
                WebviewUrl::App("index.html#/popup".into()),
            )
            .title("ExileKit price check")
            .decorations(false)
            .always_on_top(true)
            .skip_taskbar(true)
            .resizable(true)
            .inner_size(440.0, 620.0)
            .visible(false)
            .focused(false)
            .build()?;
            let h3 = handle.clone();
            popup.on_window_event(move |e| match e {
                WindowEvent::Focused(false) => {
                    let st = h3.state::<AppState>();
                    let recent = st
                        .popup_shown_at
                        .lock()
                        .unwrap()
                        .is_some_and(|t| t.elapsed() < Duration::from_millis(400));
                    if !recent {
                        if let Some(w) = h3.get_webview_window("popup") {
                            let _ = w.hide();
                        }
                    }
                }
                WindowEvent::Moved(p) => {
                    let changed = {
                        let st = h3.state::<AppState>();
                        let mut s = st.settings.lock().unwrap();
                        let c = s.popup_mode == "fixed" && s.popup_pos != Some((p.x, p.y));
                        if c {
                            s.popup_pos = Some((p.x, p.y));
                        }
                        c
                    };
                    if changed {
                        persist(&h3);
                    }
                }
                _ => {}
            });

            let whisper_w = WebviewWindowBuilder::new(
                app,
                "whisper",
                WebviewUrl::App("index.html#/whisper".into()),
            )
            .title("ExileKit trade whispers")
            .decorations(false)
            .always_on_top(true)
            .skip_taskbar(true)
            .resizable(false)
            .inner_size(380.0, 150.0)
            .visible(false)
            .focused(false)
            .build()?;
            let h4 = handle.clone();
            whisper_w.on_window_event(move |e| {
                if let WindowEvent::Moved(p) = e {
                    let changed = {
                        let st = h4.state::<AppState>();
                        let mut s = st.settings.lock().unwrap();
                        let c = s.whisper_pos != Some((p.x, p.y));
                        if c {
                            s.whisper_pos = Some((p.x, p.y));
                        }
                        c
                    };
                    if changed {
                        persist(&h4);
                    }
                }
            });
            let level_w = WebviewWindowBuilder::new(
                app,
                "level",
                WebviewUrl::App("index.html#/level".into()),
            )
            .title("ExileKit leveling")
            .decorations(false)
            .always_on_top(true)
            .skip_taskbar(true)
            .resizable(false)
            .inner_size(360.0, 200.0)
            .visible(false)
            .focused(false)
            .build()?;
            let h7 = handle.clone();
            level_w.on_window_event(move |e| {
                if let WindowEvent::Moved(p) = e {
                    let changed = {
                        let st = h7.state::<AppState>();
                        let mut s = st.settings.lock().unwrap();
                        let c = s.level_pos != Some((p.x, p.y));
                        if c {
                            s.level_pos = Some((p.x, p.y));
                        }
                        c
                    };
                    if changed {
                        persist(&h7);
                    }
                }
            });
            let h6 = handle.clone();
            std::thread::spawn(move || {
                whisper::watch(
                    move |line| {
                        if let Some(lv) = leveling::level_up(line) {
                            on_level(&h6, lv);
                        } else if let Some(w) = whisper::parse(line) {
                            if settings(&h6).whisper_alerts {
                                on_whisper(&h6, w);
                            }
                        }
                    },
                    // Level-ups are always followed (the helper's level); whispers only when turned on.
                    || true,
                )
            });

            let show = MenuItem::with_id(app, "show", "Show ExileKit", true, None::<&str>)?;
            let quit = MenuItem::with_id(app, "quit", "Quit", true, None::<&str>)?;
            let menu = Menu::with_items(app, &[&show, &quit])?;
            TrayIconBuilder::new()
                .icon(app.default_window_icon().cloned().expect("app icon"))
                .tooltip("ExileKit")
                .menu(&menu)
                .show_menu_on_left_click(false)
                .on_menu_event(|app, e| match e.id.as_ref() {
                    "show" => show_main(app, None),
                    "quit" => app.exit(0),
                    _ => {}
                })
                .on_tray_icon_event(|tray, e| {
                    if let TrayIconEvent::Click {
                        button: MouseButton::Left,
                        button_state: MouseButtonState::Up,
                        ..
                    } = e
                    {
                        show_main(tray.app_handle(), None);
                    }
                })
                .build(app)?;

            rebuild_shortcuts(&handle);
            watch_focus(handle.clone());
            refresh_loop(handle);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            get_settings,
            save_settings,
            get_actions,
            economy,
            series,
            price_text,
            trade_search,
            recent_checks,
            open_url,
            hide_popup,
            pin_popup,
            pinned_result,
            filter_info,
            filter_preview,
            write_filter,
            add_sound,
            sound_file,
            game_sound,
            create_filter,
            hotkeys_state,
            check_update,
            install_update,
            hide_whisper,
            whisper_log,
            leveling,
            level_chars,
            hide_level,
            autostart,
            set_autostart,
            app_info
        ])
        .run(tauri::generate_context!())
        .expect("error while running ExileKit");
}
