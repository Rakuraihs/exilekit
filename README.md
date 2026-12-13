# ExileKit

A free, open-source price checker and economy toolkit for **Path of Exile 2**, built as a small, fast Windows desktop
app (Rust + Tauri).

- **Price check**: hover an item in game, press <kbd>Ctrl</kbd>+<kbd>E</kbd>. Currency, fragments, runes, gems,
  uniques and everything else poe.ninja tracks are priced instantly. Rares, magic and normal items are searched on the
  official trade site using their mods, pDPS and item level, and you can edit every filter and search again. Uniques
  are searched there too with their own rolls, and every mod shows how good its roll is (corrupted rolls included).
- **Trend and forecast**: 24-hour and 7-day change, sparkline and a simple trend projection for the next 24 hours.
- **Economy** (<kbd>Ctrl</kbd>+<kbd>CapsLock</kbd>): every category, search, sort, watchlist and an hourly price chart.
- **Market movers**: biggest risers and fallers with a minimum-volume filter, so thin markets don't fool you.
- **Trade links**: open the hovered item on the trade site (<kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>E</kbd>) and keep your
  own saved searches.
- **Price loot filter**: a copy of your own loot filter with price tiers on top (currency, omens, fragments, gems,
  unique bases), rebuilt automatically when prices update. Your filter file is never changed.
- **Price alerts**: a Windows notification when an item goes above/below your price or moves by a %.
- **Upgrade compare**: mark the gear you wear; any item you price-check for that slot shows what it has more or less.
- **Leveling helper**: your exported guide's gems and supports per stage, and what changes at the next one; pops up
  on level-up.
- **Waystone check**: mark the waystone mods that are bad for your build once; every waystone you Ctrl+E is flagged.
- **Trade whisper alerts**: a small window and a sound when someone whispers to buy from you (read from the game's own
  log file; ExileKit never types in game). On/off in Settings.
- **One-click updates** and an optional **Start with Windows**.
- **Shortcuts page**: every hotkey per screen, editable, with conflict warnings. Hotkeys are only active while the
  game is focused, so they never steal keys from other apps.

## Install

Download the latest `ExileKit_x.y.z_x64-setup.exe` (installer) or `ExileKit_x.y.z_portable.zip` from
[Releases](https://github.com/Rakuraihs/exilekit/releases). Windows 10/11 (uses the built-in WebView2).

## How it works, and what it does not do

- It never reads game memory and never automates gameplay. One hotkey press sends one keystroke to the game
  (<kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>C</kbd>, the game's own advanced item copy) and reads the clipboard, which it then
  restores.
- Economy prices come from [poe.ninja](https://poe.ninja)'s documented economy API, fetched **once an hour by this
  repo's GitHub Action** and served from GitHub Pages, as poe.ninja asks desktop apps to do. The app never calls
  poe.ninja directly.
- Rare-item searches go to the official trade site from your PC, with an identifiable User-Agent, and follow the
  site's rate limits (the app refuses a search before it would hit the limit).
- The Loot Filter page can play the game's alert sounds 1-16 so you can pick one by ear. It reads them from your own
  game install when you press play; no game sound is copied, stored or shipped with ExileKit.
- Gem names for the leveling helper come from [RePoE](https://github.com/repoe-fork/repoe)'s export of the game data
  (MIT), turned into a small file by the same GitHub Action. Your build files and the game's log are only read.
- Forecasts are a trend line through recent prices extended one day. They are not financial advice.

## Build from source

```powershell
npm ci
npm run tauri dev     # run the app
npm run check         # type-check + UI tests
cargo test --manifest-path src-tauri/Cargo.toml
npm run tauri build   # installer in src-tauri/target/release/bundle/nsis
```

Requires Node 22+, Rust stable and the Visual Studio C++ build tools.

## Releases

Download the latest version from [Releases](https://github.com/Rakuraihs/exilekit/releases/latest):

- `ExileKit_<version>_portable.zip`: extract it anywhere and double-click `ExileKit.exe`. Nothing is installed.
- `ExileKit_<version>_x64-setup.exe`: a normal installer with a Start menu entry and an uninstaller.

Windows may warn that the app is from an unknown publisher (it isn't code-signed yet): choose "More info" and then
"Run anyway". From v0.2.0 on, ExileKit shows "Update to x.y.z" in its title bar when a newer version is out: one
click downloads it, checks its signature and installs it.

Every version stays on the [Releases](https://github.com/Rakuraihs/exilekit/releases) page with its own downloads and
its list of changes (the same list is in [CHANGELOG.md](CHANGELOG.md) and in the app under Settings, About). If a new
version gives you trouble, download the previous one's zip and run it: your settings carry over, except options that
only the newer version has.

A release is published automatically when a change that raises the version (with its section in
[CHANGELOG.md](CHANGELOG.md)) is merged into `main`; the release notes are that section.

## License

MIT. ExileKit is a fan-made tool and is not affiliated with or endorsed by Grinding Gear Games. Path of Exile is a
trademark of Grinding Gear Games.

Game alert sounds are decoded with [lewton](https://github.com/RustAudio/lewton) (MIT/Apache-2.0) and two Vorbis
setup packets from [vgmstream](https://github.com/vgmstream/vgmstream) (ISC-style licence, see
`src-tauri/src/vorbis/NOTICE`).
