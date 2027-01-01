# Changelog

All notable changes to ExileKit. Format: [Keep a Changelog](https://keepachangelog.com/en/1.1.0/); versions follow [SemVer](https://semver.org/).

## [Unreleased]

## [0.3.9] - 2027-01-01

### Added
- Price check: each mod has a type dropdown (Explicit, Implicit, Fractured, Desecrated, Crafted...), so a fractured or
  desecrated roll can be searched as a normal one. Explicit finds all of them.
- Price check: "Only ... items" boxes for corrupted, twice corrupted, sanctified, mirrored, Foreseeing and Cultivated
  Vaal items. "Search as normal item" turns these off and makes every special mod explicit, then searches again.

### Fixed
- Price check: corruption enchantments and instilled passives are searched as enchants, not explicit mods, and a
  corrupted item's enchant starts ticked.
- Price check: "Twice Corrupted" counts as corrupted, and "Fractured Item" is no longer read as a mod.

### Changed
- Price check: each mod has two lines, its text and then its type, roll and minimum, so nothing is squeezed.
- Price check: the minimum of each mod is now your item's exact roll (+3 searches 3 or higher), not 90% of it. The
  maximum stays empty. Settings > Mod filter minimum still lowers it; a saved 90% becomes 100% once.

## [0.3.8] - 2026-12-25

### Changed
- Loot filter: a unique base that can be a valuable unique or a cheap one (Leather Vest: The Wanderer or Bristleboar)
  now has its own orange label on black, so it no longer looks like a sure drop. It keeps its tier's sound, beam and
  map icon, and the Loot Filter page marks it "or cheaper".

## [0.3.7] - 2026-12-25

### Added
- Loot filter: a strictness setting per profile with FilterBlade's levels, Soft to Uber Plus Strict, or "Same as my
  filter". It switches a NeverSink or FilterBlade filter's own rules for gear, rares, uniques, gems, waystones and gold
  to that level, in either direction, and hides currency and other stackables that are cheap at today's prices (in
  maps only; a stack worth enough still shows, and Exalted Orbs always do). The page lists what is hidden. Off by
  default; your own filter file is still never changed.

## [0.3.6] - 2026-12-22

### Fixed
- The app window opens again after it was closed to the tray. Closing it with X left it hidden until ExileKit was quit
  and restarted.

## [0.3.5] - 2026-12-22

### Fixed
- Price check: an unidentified unique no longer fails with a 400 error. The game only gives its base type, so the search
  now lists unidentified uniques on that base (more than one unique can share it).
- Price check: a jewel's help text ("Place into an allocated Jewel Socket...") is no longer listed as a modifier.

## [0.3.4] - 2026-12-19

### Changed
- Price check: an item's granted skill ("Grants Skill: Level 20 Frostflame") is now ticked by default and searches that level or higher, since the level sets the price.

## [0.3.3] - 2026-12-17

### Added
- Price check: the trade search now offers the item's socket count and the level of a skill the item grants
  (e.g. "Grants Skill: Level 11 Anchor Drop") as filters. Both start unticked.

### Fixed
- Loot filter: the ExileKit copy now also leaves out base types a game patch renamed that your source filter still
  lists (e.g. Crimson Copper in a FilterBlade filter downloaded before the 17 Dec patch), so the game loads it
  without a fresh download. Your own filter file is still never changed.

## [0.3.2] - 2026-12-17

### Fixed
- Loot filter: after the 17 Dec game patch renamed some item bases (e.g. Crimson Copper), the ExileKit copy still
  listed the old names from the price data, so the game rejected the whole filter and showed loot unfiltered, even
  with a freshly downloaded source filter. ExileKit now leaves out any base the trade site no longer knows.

### Added
- Loot filter: a warning when Path of Exile 2 could not load your ExileKit filter (the game then shows loot
  unfiltered). This usually follows a game patch that renamed item bases your source filter still uses: update the
  source filter (e.g. re-download it from FilterBlade), then Build all now and reload it in game. ExileKit only reads
  the game's settings file to tell.

## [0.3.1] - 2026-12-17

### Fixed
- Loot filter: the filter folder is now found when Windows' Documents folder was moved (another drive, a work OneDrive,
  a renamed folder). If it still isn't found, "Pick the filter folder…" lets you choose it; "Change…" next to the
  folder path switches it any time, and "Automatic" goes back to finding it.

## [0.3.0] - 2026-12-15

### Added
- Click trade listings to pin them in a side panel next to the price check (the popup widens for it), several at once,
  each with its own ✕; hover still shows a quick look. "Show 10 more" loads further listings, and the list scrolls
  instead of growing.
- Pinned listings: "Travel on trade site" for instant-buyout listings opens the search on pathofexile.com, where its own
  Travel to hideout button takes you there; "Copy whisper" copies the seller message for in-person listings.
- Price check trade listings: hover (or focus) a listing to see its mods next to the item you checked, each with
  ▲/▼ against your roll, plus the mods only one of them has.
- Price check trade search: a max box next to every min, a "Most expensive first" order, and the currency picker in
  the listings box (also in the hotkey price window).
- Loot filter marks white crafting bases: the top base of each gear slot (from game data) at item level 82+, and more
  quietly at 75-81. poe.ninja has no base prices for PoE2, so they're highlighted, not priced. Toggle "Crafting bases"
  in the General groups.
- Loot filter: every profile now covers every item out of the box. A tier from 0 ("Everything else") gives every
  currency, unique and gem an ExileKit look, including cheap ones and those poe.ninja has no reliable price for. Existing
  profiles get it once; delete it to let cheap items keep your own filter's look ("+ Cover every item" adds it back).
- Loot filter: General lists every group (each category, gold piles, chance bases) with a tick to turn it on or off.
- Loot filter: gold piles are highlighted by size (5000+ and 2000+, plus every pile with a tier from 0).
- Loot filter: white (normal) bases of a unique worth 1 Divine or more get a green chance-base label.
- Choose the currency prices are shown in: Divine, Exalted, Chaos, Annulment, Chance or Alchemy (or adaptive ex / div).
  The picker is on Price Checker, Economy, Market Movers and Settings, and one choice applies everywhere.
- Every price also shows its cost in div, ex and chaos underneath (on hover in Market Movers and the Dashboard
  watchlist).

### Changed
- "Adaptive" prices now use chaos too: ex under 1 chaos, chaos under 1 div, div above.
- Price Checker, Economy, Market Movers, Trade Links and the title bar fit narrow windows and large text sizes: the
  price check stacks into one column, Economy hides the trend and volume columns, the Movers lists stack, and page
  titles no longer get squeezed by the text beside them.
- The price check copies the item with Ctrl+C, so the game no longer pins the item's tooltip open. Settings →
  "Advanced copy" brings back Ctrl+Alt+C, with roll ranges and mod tiers, for those who want them.

### Fixed
- The price popup no longer jumps back to an old spot when a listing is unpinned after the popup was moved or
  shown again.
- A title next to controls (like a category name beside "Price tiers on") no longer gets squeezed into them, and a loot
  filter tier's map icon pickers wrap inside the card instead of running past its edge.
- The Economy table fits narrow windows (like a portrait screen): item names wrap and the trend column hides below
  640 px, so nothing is cut off at the right.
- Number boxes in the trade search grow to fit their number instead of cutting it off.


## [0.2.5] - 2026-12-14

### Fixed
- Hovering an item's icon shows its name, also where a narrow panel leaves no room for the name (Market Movers).

## [0.2.4] - 2026-12-14

### Changed
- A name cut short with "…" (item names in narrow lists, such as Dashboard and Market Movers in a small window) shows
  in full when you hover it.

## [0.2.3] - 2026-12-13

### Fixed
- Ctrl+E: the price window no longer takes focus from the game. Before, on some PCs the window closed at once and the
  game lost focus.
- The price, pinned and whisper windows now stay above other overlays, such as Discord's.
- The price window stays open until you close it with ✕ (or Esc after clicking into it); a click in the game no
  longer closes it. The next Ctrl+E reuses it for the new item.

## [0.2.2] - 2026-12-13

### Fixed
- Settings: clicking next to a setting no longer changes it. Before, a click on a setting's name, its grey help text or
  the empty space to the right of a checkbox opened that dropdown or ticked that box (checkboxes on the Loot Filter
  page too).
- Settings, General: the form now uses the full width of the window instead of stopping at a fixed width.

## [0.2.1] - 2026-12-13

### Added
- Upgrade compare: Ctrl+E an item you wear and press "This is mine". From then on every item for that slot shows,
  below its price, what it has more or less than yours: life, resistances, attributes, weapon DPS, armour, evasion,
  energy shield and every other stat. One item per slot, two rings (switch Ring 1 / Ring 2). Forget it any time.

## [0.2.0] - 2026-12-13

### Added
- One-click updates: when a newer version is out, the title bar shows "Update to x.y.z" (also Settings, About:
  Update now). ExileKit downloads the installer, checks it is signed by this project and installs it. From this
  version on there's no need to download and reinstall by hand. (Updating from the portable zip installs the normal
  version; to stay portable, download the new zip instead.)
- Waystone check: Ctrl+E on a waystone lists its mods with a Bad/OK switch. Mods you mark bad are remembered (at any
  value) and flagged on every later waystone, with "No bad mods" or "N bad mods: skip or reroll" on top.
- Trade whisper alerts: when someone whispers to buy an item you listed, a small window shows the buyer, item, price,
  stash tab and position, and the game's alert sound plays. It reads the game's own log (Client.txt) and never types
  anything in game. The window stays out of the game's way (it doesn't take focus), can be dragged and remembers where.
  On/off in Settings, General.
- Start ExileKit with Windows (Settings, General): it starts in the tray, with no window.

### Changed
- Price data has a second hourly update slot in case GitHub skips one; poe.ninja is still asked at most once an hour.

## [0.1.1] - 2026-12-13

### Added
- Roll check: every mod with a range shows where its roll sits (a bar and %), and corrupted values outside their
  normal range are marked ▲ max+ or ▼ min−. Hover for the exact roll and range.
- Uniques are also searched on the trade site with this copy's rolls and corruption, so the popup shows the poe.ninja
  price of a typical copy next to what copies like yours are listed for. Only mods whose roll can differ are ticked.

### Fixed
- Trade search minimums keep decimals (+1.1 metres searched as 0 before). A corrupted roll above its normal range now
  searches above that range.

## [0.1.0] - 2026-12-13

### Added
- Two downloads per release: a portable zip (extract anywhere, double-click ExileKit.exe) and an installer.
- Price check (Ctrl+E): hover an item in game and press the hotkey. Currency, fragments, runes, gems, uniques and other
  listed items are priced from hourly poe.ninja data; rares, magic and normal items are searched on the official trade
  site with their mods, pDPS and item level. Edit any filter in the popup and search again.
- Pin a price popup (📌) to keep it open in its own window; pin as many as you like to compare items.
- Currency is also shown in the next pricier and next cheaper traded currency (e.g. Exalted in Chaos and Regal), with
  how that rate moved over 24 hours and 7 days.
- 24-hour change, 7-day trend and a simple trend forecast for every priced item.
- Economy browser (Ctrl+CapsLock): every poe.ninja category, search, sort, watchlist, price chart per item.
- Market movers: biggest risers and fallers over 24 hours and 7 days, with a minimum-volume filter.
- Trade links: open the hovered item on the trade site (Ctrl+Alt+E), for any item, and keep your own saved searches.
- Price alerts: get a Windows notification when an item goes above/below a price or moves by a % (no need to watch it).
- Text size setting (Auto by screen width, 90-175%) and Ctrl + / Ctrl - / Ctrl 0; the side menu folds to icons on
  narrow windows, with a toggle that is remembered.
- Every icon button shows its name on hover straight away.
- One spacing scale and two control heights across every page, so panels, rows and fields line up.
- Settings explain the league choice: one league sets prices everywhere (price check, economy, alerts, filters, trade).
- Loot Filter page: builds a copy of your own filters with price tiers on top, regrouped automatically when prices
  update. Profiles (e.g. one per build) each tick their own filters, with search, and have their own tiers. A General
  ladder (50+ div, 10-50 div, 5-10 div, 1-5 div, 30 ex-1 div, 10-30 ex, 3-10 ex) applies to every category, and any
  category (Currency, Omens, Runes, unique weapons...) can get its own. Style each tier (font size, colours, sound or
  your own sound file with a play button, beam, minimap icon) with a live preview and today's items in each tier.
  Seven ready themes (Summit Pastel, the default, plus Aurora, Night, Light, Zen, Ember Gold, Pale Depths) restyle
  every tier in one click.
  Minimap icons: the tier sets colour and size (colour = price), each category sets the shape (uniques star, gems
  triangle, runes and soul cores diamond, Breach hexagon, Abyss moon, ...), changeable per category. ExileKit's own
  alert sounds (chime, coin, sparkle, ping, gong, toll, alarm) install in one click and play on the page with ▶.
  ▶ also plays the game's own sounds 1-16, read from your game install (nothing copied), at the tier's volume.
  Create a new filter by name right in the game's filter folder. Your filter files are never changed.
- Shortcuts page: every screen's hotkeys in one place, editable, with conflict warnings.
- Tray icon, single instance, hotkeys active only while the game is focused (switchable).
- Update check against GitHub releases, patch notes in the About page.

### Fixed
- The 1 div = N ex chip in the title bar no longer wraps onto several lines on a narrow window or large text.
- 📌 in a pinned popup now unpins it (closes that pinned copy).
