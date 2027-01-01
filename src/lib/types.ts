export interface Mod { text: string; kind: string; values: number[]; ranges?: ([number, number] | null)[]; tier: number | null; affix: string | null }
export interface Props {
  phys: [number, number] | null; ele: [number, number][]; chaos: [number, number] | null; aps: number | null;
  crit: number | null; armour: number | null; evasion: number | null; es: number | null; block: number | null; spirit: number | null;
}
export interface Item {
  class: string; rarity: string; name: string; base: string; stack: number | null; ilvl: number | null; level: number | null;
  quality: number | null; sockets?: number | null; waystone_tier: number | null; corrupted: boolean; states?: string[]; unidentified: boolean; props: Props; mods: Mod[];
}
export interface Rates { exalted: number; chaos: number }
export interface EconItem {
  id: string; name: string; icon?: string | null; value: number; volume?: number | null; listings?: number | null;
  change?: number | null; spark: (number | null)[]; base?: string | null; variant?: string | null; category?: string | null;
}
export interface Category { type: string; kind: 'exchange' | 'stash'; label: string; group: string; items: EconItem[] }
export interface Snapshot { updatedAt: string; league: string; rates: Rates; categories: Category[] }
export interface League { id: string; name: string; slug: string }
export interface EconView { snapshot: Snapshot; change24: Record<string, number>; leagues: League[] }
export interface StatFilter { id: string; text: string; kind: string; value: number | null; min: number | null; max?: number | null; enabled: boolean;
  /** Every mod type the trade site knows this stat as: [kind, stat id]. */
  kinds?: [string, string][] }
export interface SearchSpec {
  league: string; status: string; category: string | null; base: string | null; use_base: boolean; name: string | null;
  rarity: string | null; ilvl_min: number | null; use_ilvl: boolean; gem_level: number | null; waystone_tier: number | null;
  pdps_min: number | null; use_pdps: boolean; edps_min: number | null; use_edps: boolean; corrupted: boolean | null; states?: [string, boolean][];
  identified?: boolean | null; sockets_min?: number | null; use_sockets?: boolean;
  stats: StatFilter[]; unmatched: string[]; sort_desc?: boolean;
}
export interface Listing { amount: number; currency: string; indexed: string | null; account: string | null; mods?: { kind: string; text: string; tier?: string | null }[]; id?: string; instant?: boolean; whisper?: string | null }
export interface TradeResult { total: number; listings: Listing[]; url: string; query_id?: string; rest?: string[] }
export interface NinjaHit { key: string; category: string; item: EconItem; change24: number | null }
export interface PriceResult {
  item: Item; rates: Rates; ninja: NinjaHit[]; spec: SearchSpec | null; trade: TradeResult | null;
  trade_error: string | null; checked_at: number;
}
export interface SavedSearch { id: string; name: string; url: string }
export interface Alert { id: string; key: string; name: string; rule: 'above' | 'below' | 'rise' | 'drop'; value: number; enabled: boolean; last_fired: number | null }
export interface Settings {
  league: string; hotkeys: Record<string, string>; trade_status: string; stat_min_pct: number; popup_mode: 'cursor' | 'fixed';
  popup_pos: [number, number] | null; restore_clipboard: boolean; advanced_copy: boolean; hotkeys_only_in_game: boolean; close_to_tray: boolean;
  watch: string[]; alerts: Alert[]; saved_searches: SavedSearch[]; currency_display: string;
  filter_auto: boolean; filter_profiles: FilterProfile[]; filter_dir: string; ui_scale: number; waystone_bad: string[]; my_items: Record<string, Item[]>;
  whisper_alerts: boolean; whisper_pos: [number, number] | null;
}
export interface ActionInfo { id: string; label: string; screen: string; default: string; current: string; error: string | null }
export interface Series { times: number[]; values: (number | null)[] }
export interface UpdateInfo { current: string; latest: string; newer: boolean; url: string; notes: string }
export interface FilterInfo {
  dir: string | null; files: string[]; status: { at: number; written: string[]; errors: string[] } | null;
  colors: string[]; shapes: string[]; sounds: string[]; rejected: string | null;
  /** FilterBlade's strictness levels: name and the price floor in Exalted. */
  levels: [string, number][]; source_levels: Record<string, number>;
}
export interface FilterProfile { name: string; sources: string[]; tiers: Tier[]; skip: string[]; shapes: Record<string, string>;
  /** '' = off, 'auto' = the filter's own level, '0'-'6' = Soft ... Uber Plus Strict. */
  strict: string }
export interface FilterGroups { tiers: FilterEntry[][]; hidden: FilterEntry[] }
export type Rgba = [number, number, number, number];
export interface Tier {
  name: string; min: number; unit: 'ex' | 'div'; cat: string; font: number; text: Rgba; border: Rgba; bg: Rgba;
  sound: number; volume: number; custom_sound: string;
  beam: string; beam_temp: boolean; icon_size: number; icon_color: string; icon_shape: string;
}
export interface FilterEntry { base: string; kind: 'stack' | 'gem' | 'unique'; level: number | null; name: string; ex: number; category: string;
  /** A unique base worth 1+ div that can also drop a unique of a lower tier. */
  gamble?: boolean }
export interface Whisper { from: string; item: string; price: string; league: string; tab: string | null; left: number | null; top: number | null; note: string }
