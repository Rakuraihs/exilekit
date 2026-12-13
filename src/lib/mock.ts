// Sample data for previewing the UI in a plain browser (`npm run dev`). Never used inside the app.
import type { ActionInfo, EconView, PriceResult, Settings } from './types';

const rates = { exalted: 78.7, chaos: 18.2 };
const now = Math.floor(Date.now() / 1000);

const view: EconView = {
  leagues: [
    { id: 'Conquerors of Wraeclast', name: 'Conquerors of Wraeclast', slug: 'conquerors-of-wraeclast' },
    { id: 'HC Conquerors of Wraeclast', name: 'HC Conquerors of Wraeclast', slug: 'hc-conquerors-of-wraeclast' },
  ],
  change24: { 'Currency/chaos': 4.2, 'Currency/alch': -6.1, 'Runes/aldurs-legacy': 11.3, 'UniqueArmours/constricting-command-viper-cap': -2.5 },
  snapshot: {
    updatedAt: new Date().toISOString(),
    league: 'Conquerors of Wraeclast',
    rates,
    categories: [
      {
        type: 'Currency', kind: 'exchange', label: 'Currency', group: 'Currency',
        items: [
          { id: 'divine', name: 'Divine Orb', value: 1, volume: 9000, change: 0, spark: [0, 0, 0, 0, 0, 0, 0] },
          { id: 'exalted', name: 'Exalted Orb', value: 0.0127, volume: 8243, change: -5.2, spark: [0, -1, -2, -2, -3, -4, -5.2] },
          { id: 'chaos', name: 'Chaos Orb', value: 0.0549, volume: 3100, change: 8.4, spark: [0, 1, 3, 2, 5, 7, 8.4] },
          { id: 'alch', name: 'Orb of Alchemy', value: 0.0103, volume: 141, change: 87.8, spark: [null, null, null, null, null, 0, 87.8] },
          { id: 'regal', name: 'Regal Orb', value: 0.0042, volume: 77, change: -12, spark: [0, -2, -5, -7, -9, -10, -12] },
        ],
      },
      {
        type: 'Runes', kind: 'exchange', label: 'Runes', group: 'Currency',
        items: [{ id: 'aldurs-legacy', name: "Aldur's Legacy", value: 12.68, volume: 198.7, change: 11.3, spark: [null, null, null, null, null, null, 11.3] }],
      },
      {
        type: 'UniqueArmours', kind: 'stash', label: 'Armours', group: 'Uniques',
        items: [
          { id: 'constricting-command-viper-cap', name: 'Constricting Command', base: 'Viper Cap', value: 0.43, listings: 212, change: -2.5, spark: [0, 1, 0, -1, -2, -2, -2.5] },
          { id: 'kaoms-madness', name: "Kaom's Madness", base: 'Grand Regalia', value: 3.7, listings: 31, change: 14, spark: [0, 2, 4, 6, 9, 12, 14] },
        ],
      },
    ],
  },
};

const settings: Settings = {
  league: 'Conquerors of Wraeclast',
  hotkeys: { price_check: 'Ctrl+E', economy: 'Ctrl+CapsLock', trade_link: 'Ctrl+Alt+E', movers: '', show_app: 'Ctrl+Shift+Space' },
  trade_status: 'available', stat_min_pct: 90, popup_mode: 'cursor', popup_pos: null, restore_clipboard: true,
  hotkeys_only_in_game: true, close_to_tray: true, watch: ['Currency/chaos'], alerts: [], saved_searches: [], currency_display: 'adaptive', ui_scale: 0, waystone_bad: ['monsters deal #% extra damage as fire'], my_items: {}, whisper_alerts: true, whisper_pos: null, level_overlay: true, level_guide: '', level_char: '', level_pos: null,
  filter_auto: false,
  filter_profiles: [{ name: 'Melee', sources: ['Sunder Titan - Maps.filter'], skip: [], shapes: { Currency: 'Circle', Runes: 'Diamond', UniqueArmours: 'Star' }, tiers: [
    { name: 'Mirror tier', min: 50, unit: 'div', cat: '', font: 45, text: [255, 0, 0, 255], border: [255, 0, 0, 255], bg: [255, 255, 255, 255], sound: 6, volume: 300, custom_sound: '', beam: 'Red', beam_temp: false, icon_size: 0, icon_color: 'Red', icon_shape: 'Star' },
    { name: 'Divine+', min: 1, unit: 'div', cat: '', font: 45, text: [0, 0, 0, 255], border: [0, 0, 0, 255], bg: [240, 140, 30, 255], sound: 1, volume: 300, custom_sound: '', beam: 'Orange', beam_temp: false, icon_size: 1, icon_color: 'Orange', icon_shape: 'Star' },
    { name: 'Decent', min: 10, unit: 'ex', cat: '', font: 40, text: [255, 210, 80, 255], border: [255, 210, 80, 255], bg: [40, 25, 0, 240], sound: 2, volume: 200, custom_sound: '', beam: 'Yellow', beam_temp: true, icon_size: 2, icon_color: 'Yellow', icon_shape: 'Circle' },
  ] }],
};

const actions: ActionInfo[] = [
  { id: 'price_check', label: 'Price check hovered item', screen: 'Price Checker', default: 'Ctrl+E', current: 'Ctrl+E', error: null },
  { id: 'economy', label: 'Open Economy', screen: 'Economy', default: 'Ctrl+CapsLock', current: 'Ctrl+CapsLock', error: null },
  { id: 'trade_link', label: 'Open hovered item on the trade site', screen: 'Trade Links', default: 'Ctrl+Alt+E', current: 'Ctrl+Alt+E', error: null },
  { id: 'movers', label: 'Open Market Movers', screen: 'Market Movers', default: '', current: '', error: null },
  { id: 'show_app', label: 'Show / hide ExileKit', screen: 'General', default: 'Ctrl+Shift+Space', current: 'Ctrl+Shift+Space', error: null },
];

const rare: PriceResult = {
  item: {
    class: 'Two Hand Maces', rarity: 'Rare', name: 'Doom Crusher', base: 'Temple Maul', stack: null, ilvl: 72, level: null, quality: 20,
    waystone_tier: null, corrupted: false, unidentified: false,
    props: { phys: [88, 172], ele: [[12, 22]], chaos: null, aps: 1.2, crit: 5, armour: null, evasion: null, es: null, block: null, spirit: null },
    mods: [
      { text: '+18 to Strength', kind: 'implicit', values: [18], tier: null, affix: null },
      { text: '132% increased Physical Damage', kind: 'explicit', values: [132], tier: 2, affix: 'prefix' },
      { text: 'Adds 12 to 22 Fire Damage', kind: 'explicit', values: [12, 22], tier: 5, affix: 'prefix' },
      { text: '+3 to Level of all Melee Skills', kind: 'explicit', values: [3], tier: 1, affix: 'suffix' },
    ],
  },
  rates, ninja: [],
  spec: {
    league: 'Conquerors of Wraeclast', status: 'available', category: 'weapon.twomace', base: 'Temple Maul', use_base: false, name: null,
    rarity: 'nonunique', ilvl_min: 72, use_ilvl: false, gem_level: null, waystone_tier: null, pdps_min: 140, use_pdps: true, edps_min: 18,
    use_edps: false, corrupted: null, unmatched: [],
    stats: [
      { id: 'implicit.stat_4080418644', text: '+18 to Strength', kind: 'implicit', value: 18, min: 16, enabled: false },
      { id: 'explicit.stat_1509134228', text: '132% increased Physical Damage', kind: 'explicit', value: 132, min: 118, enabled: false },
      { id: 'explicit.stat_709508406', text: 'Adds 12 to 22 Fire Damage', kind: 'explicit', value: 17, min: 15, enabled: true },
      { id: 'explicit.stat_9187492', text: '+3 to Level of all Melee Skills', kind: 'explicit', value: 3, min: 2, enabled: true },
    ],
  },
  trade: {
    total: 37, url: 'https://www.pathofexile.com/trade2/search/poe2/Conquerors%20of%20Wraeclast',
    listings: [
      { amount: 45, currency: 'exalted', indexed: new Date(Date.now() - 3600e3).toISOString(), account: 'Seller#1234' },
      { amount: 50, currency: 'exalted', indexed: new Date(Date.now() - 7200e3).toISOString(), account: 'Trader#99' },
      { amount: 1, currency: 'divine', indexed: new Date(Date.now() - 86400e3).toISOString(), account: 'Exile#7' },
    ],
  },
  trade_error: null, checked_at: now,
};

// The owner's corrupted Surefooted Sigil (2026-12-13): rolls above and below their ranges.
const sigil: PriceResult = {
  item: {
    class: 'Amulets', rarity: 'Unique', name: 'Surefooted Sigil', base: 'Jade Amulet', stack: null, ilvl: 68, level: null, quality: null,
    waystone_tier: null, corrupted: true, unidentified: false,
    props: { phys: null, ele: [], chaos: null, aps: null, crit: null, armour: null, evasion: null, es: null, block: null, spirit: null },
    mods: [
      { text: '+15 to Dexterity', kind: 'implicit', values: [15], ranges: [[10, 15]], tier: null, affix: null },
      { text: '+64 to maximum Life', kind: 'explicit', values: [64], ranges: [[40, 60]], tier: null, affix: null },
      { text: '+9 to Dexterity', kind: 'explicit', values: [9], ranges: [[10, 15]], tier: null, affix: null },
      { text: '+1.1 metres to Dodge Roll distance', kind: 'explicit', values: [1.1], ranges: [[1, 1]], tier: null, affix: null },
      { text: "42% increased Evasion Rating if you've Dodge Rolled Recently", kind: 'explicit', values: [42], ranges: [[50, 50]], tier: null, affix: null },
      { text: 'Skills which leap into the air grant Agility when you land', kind: 'explicit', values: [], ranges: [], tier: null, affix: null },
    ],
  },
  rates,
  ninja: [{ key: 'UniqueAccessories/surefooted-sigil-jade-amulet', category: 'UniqueAccessories', change24: -31.5,
    item: { id: 'surefooted-sigil-jade-amulet', name: 'Surefooted Sigil', base: 'Jade Amulet', variant: null, icon: null, value: 0.036, volume: null, listings: 2057, change: -31.5, spark: [] } }],
  spec: {
    league: 'Conquerors of Wraeclast', status: 'available', category: 'accessory.amulet', base: 'Jade Amulet', use_base: true, name: 'Surefooted Sigil',
    rarity: 'unique', ilvl_min: 68, use_ilvl: false, gem_level: null, waystone_tier: null, pdps_min: null, use_pdps: false, edps_min: null,
    use_edps: false, corrupted: true, unmatched: ['Skills which leap into the air grant Agility when you land'],
    stats: [
      { id: 'implicit.stat_3261801346', text: '+15 to Dexterity', kind: 'implicit', value: 15, min: 13, enabled: false },
      { id: 'explicit.stat_3299347043', text: '+64 to maximum Life', kind: 'explicit', value: 64, min: 61, enabled: true },
      { id: 'explicit.stat_3261801346', text: '+9 to Dexterity', kind: 'explicit', value: 9, min: 8, enabled: false },
      { id: 'explicit.stat_dodge', text: '+1.1 metres to Dodge Roll distance', kind: 'explicit', value: 1.1, min: 1.1, enabled: true },
      { id: 'explicit.stat_evasion_dodge', text: "42% increased Evasion Rating if you've Dodge Rolled Recently", kind: 'explicit', value: 42, min: 37, enabled: false },
    ],
  },
  trade: {
    total: 6, url: 'https://www.pathofexile.com/trade2/search/poe2/Conquerors%20of%20Wraeclast',
    listings: [
      { amount: 1, currency: 'divine', indexed: new Date(Date.now() - 3600e3).toISOString(), account: 'Seller#1234' },
      { amount: 2, currency: 'divine', indexed: new Date(Date.now() - 7200e3).toISOString(), account: 'Trader#99' },
    ],
  },
  trade_error: null, checked_at: now,
};

// Preview only: a waystone (open #/popup/pin?waystone).
const waystone: PriceResult = {
  item: {
    class: 'Waystones', rarity: 'Rare', name: 'Dread Expanse', base: 'Waystone (Tier 12)', stack: null, ilvl: 78, level: null, quality: null,
    waystone_tier: 12, corrupted: false, unidentified: false,
    props: { phys: null, ele: [], chaos: null, aps: null, crit: null, armour: null, evasion: null, es: null, block: null, spirit: null },
    mods: [
      { text: 'Monsters deal 35% extra Damage as Fire', kind: 'explicit', values: [35], tier: null, affix: 'prefix' },
      { text: 'Monsters have 40% increased Critical Hit Chance', kind: 'explicit', values: [40], tier: null, affix: 'prefix' },
      { text: 'Players have 30% less Recovery Rate of Life and Energy Shield', kind: 'explicit', values: [30], tier: null, affix: 'suffix' },
      { text: 'Area has patches of Burning Ground', kind: 'explicit', values: [], tier: null, affix: 'suffix' },
    ],
  },
  rates, ninja: [], spec: null, trade: null, trade_error: null, checked_at: now,
};

const mockSounds = new Map<string, ArrayBuffer>();
export async function mock(cmd: string, args?: Record<string, unknown>): Promise<unknown> {
  await new Promise((r) => setTimeout(r, 120));
  switch (cmd) {
    case 'get_settings': settings.my_items = JSON.parse(localStorage.getItem('mock-my-items') ?? '{}'); return structuredClone(settings);
    case 'save_settings': Object.assign(settings, args?.settings); localStorage.setItem('mock-my-items', JSON.stringify(settings.my_items)); return;
    case 'get_actions': return actions.map((a) => ({ ...a, current: settings.hotkeys[a.id] ?? '' }));
    case 'economy': return view;
    case 'series': {
      const times = Array.from({ length: 72 }, (_, i) => now - (71 - i) * 3600);
      return { times, values: times.map((_, i) => 0.05 + Math.sin(i / 8) * 0.004 + i * 0.0002) };
    }
    case 'price_text':
    case 'recent_checks': return cmd === 'recent_checks' ? [sigil, rare] : rare;
    case 'pinned_result': {
      const q = location.search;
      if (q.includes('mace2')) return { ...rare, item: { ...rare.item, name: 'Grim Thunder', props: { ...rare.item.props, phys: [70, 150], aps: 1.3 },
        mods: [rare.item.mods[0], { text: '+82 to maximum Life', kind: 'explicit', values: [82], tier: 1, affix: 'prefix' }, rare.item.mods[2]] } };
      return q.includes('mace') ? rare : q.includes('waystone') ? waystone : sigil;
    }
    case 'trade_search': return rare.trade;
    case 'hotkeys_state': return false;
    case 'autostart': return false;
    case 'set_autostart': return;
    case 'leveling': {
      const sk = (gem: string, ...supports: string[]) => ({ gem, supports });
      return { level: ['Testchar', 38], dir: 'C:\\Users\\you\\Documents\\My Games\\Path of Exile 2\\BuildPlanner', guides: [{
        key: 'https://example.com/eq', title: '[1.0] Warrior EARTHQUAKE Leveling', author: 'Ulfhednar', link: 'https://example.com/eq', modified: 2, stages: [
          { label: '1-40', from: 1, to: 40, passives: 74, skills: [sk('Earthquake', 'Rapid Attacks I', 'Short Fuse I', 'Fire Attunement'), sk('Rolling Slam', 'Rapid Attacks I', 'Fist of War I', 'Fire Attunement'), sk('Boneshatter', 'Impact Shockwave', 'Magnified Area I'), sk('Infernal Cry', 'Raging Cry'), sk('Shield Charge', 'Stomping Ground')] },
          { label: '41-65 (Campaign Finish)', from: 41, to: 65, passives: 115, skills: [sk('Earthquake', 'Rapid Attacks II', 'Short Fuse II', 'Fire Attunement', 'Close Combat I'), sk('Rolling Slam', 'Rapid Attacks I', 'Fist of War I', 'Fire Attunement'), sk('Infernal Cry', 'Raging Cry'), sk('Seismic Cry', 'Prolonged Duration I'), sk('Leap Slam')] },
          { label: 'Endgame + Maps', from: 66, to: null, passives: 149, skills: [sk('Earthquake', 'Rapid Attacks II', 'Short Fuse II')] },
        ] }, { key: 'https://example.com/sunder', title: '[1.0] Slam Sunder Titan', author: 'someone', link: 'https://example.com/sunder', modified: 1, stages: [
          { label: 'Default Setup', from: 1, to: null, passives: 160, skills: [sk('Sunder', 'Rapid Attacks II', 'Kaom\'s Madness'), sk('Earthshatter', 'Upheaval II', 'Aftershock II')] }] }] };
    }
    case 'hide_level': return;
    case 'level_chars': return [['Testchar', 38], ['Partymate', 12]];
    case 'whisper_log': return 'E:\\SteamLibrary\\steamapps\\common\\Path of Exile 2\\logs\\Client.txt';
    case 'check_update': return { current: '0.1.0', latest: '0.1.0', newer: false, url: '', notes: '' };
    case 'app_info': return { version: '0.1.0', changelog: '# Changelog\n\n## [0.1.0]\n- Preview build' };
    case 'add_sound': mockSounds.set(String(args?.name), new Uint8Array(args?.data as number[]).buffer); return args?.name;
    case 'game_sound': return null;
    case 'sound_file': return mockSounds.get(String(args?.name)) ?? null;
    case 'filter_info': return { dir: 'C:\\Users\\you\\Documents\\My Games\\Path of Exile 2', files: ['Sunder Titan - Campaign.filter', 'Sunder Titan - Maps.filter', 'Warbringer - Maps.filter'], status: null, sounds: ['divine.mp3', ...mockSounds.keys()],
      colors: ['Red', 'Green', 'Blue', 'Brown', 'White', 'Yellow', 'Cyan', 'Grey', 'Orange', 'Pink', 'Purple'],
      shapes: ['Circle', 'Diamond', 'Hexagon', 'Square', 'Star', 'Triangle', 'Cross', 'Moon', 'Raindrop', 'Kite', 'Pentagon', 'UpsideDownHouse'] };
    case 'filter_preview': return [
      [{ base: 'Divine Orb', kind: 'stack', level: null, name: 'Divine Orb', ex: 78.7, category: 'Currency' }, { base: 'Flanged Mace', kind: 'unique', level: null, name: "Chernobog's Pillar", ex: 120, category: 'Weapons' }],
      [{ base: 'Uncut Skill Gem', kind: 'gem', level: 20, name: 'Uncut Skill Gem (Level 20)', ex: 69, category: 'Uncut Gems' }, { base: 'Omen of Chance', kind: 'stack', level: null, name: 'Omen of Chance', ex: 22, category: 'Omens' }],
      [{ base: 'Chaos Orb', kind: 'stack', level: null, name: 'Chaos Orb', ex: 4.3, category: 'Currency' }],
    ];
    default: return null;
  }
}
