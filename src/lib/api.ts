import type { ActionInfo, FilterEntry, FilterInfo, EconView, Listing, PriceResult, SearchSpec, Series, Settings, TradeResult, UpdateInfo } from './types';
import { mock } from './mock';

/** True inside the Tauri app; false in a plain browser (UI preview uses mock data). */
export const inApp = typeof window !== 'undefined' && '__TAURI_INTERNALS__' in window;

async function call<T>(cmd: string, args?: Record<string, unknown>): Promise<T> {
  if (!inApp) return mock(cmd, args) as Promise<T>;
  const { invoke } = await import('@tauri-apps/api/core');
  return invoke<T>(cmd, args);
}

export async function on<T>(event: string, fn: (payload: T) => void): Promise<() => void> {
  if (!inApp) return () => {};
  const { listen } = await import('@tauri-apps/api/event');
  return listen<T>(event, (e) => fn(e.payload));
}

export async function win() {
  if (!inApp) return null;
  const { getCurrentWindow } = await import('@tauri-apps/api/window');
  return getCurrentWindow();
}

/** Auto text size: bigger on wide screens (screen.width is in CSS px, so Windows display scaling is already in it). */
export const autoScale = () => (screen.width >= 2400 ? 1.25 : screen.width >= 1900 ? 1.1 : 1);

/** Zooms the whole window like a browser (layout reflows, nothing gets blurry). */
export async function setZoom(scale: number) {
  if (!inApp) { (document.documentElement.style as CSSStyleDeclaration & { zoom: string }).zoom = String(scale); return; }
  const { getCurrentWebview } = await import('@tauri-apps/api/webview');
  await getCurrentWebview().setZoom(scale);
}

export const api = {
  settings: () => call<Settings>('get_settings'),
  saveSettings: (settings: Settings) => call<void>('save_settings', { settings }),
  actions: () => call<ActionInfo[]>('get_actions'),
  economy: (force = false) => call<EconView>('economy', { force }),
  series: (key: string) => call<Series | null>('series', { key }),
  priceText: (text: string) => call<PriceResult>('price_text', { text }),
  tradeSearch: (spec: SearchSpec) => call<TradeResult>('trade_search', { spec }),
  tradeMore: (queryId: string, hashes: string[]) => call<Listing[]>('trade_more', { queryId, hashes }),
  copyText: (text: string) => call<void>('copy_text', { text }),
  recent: () => call<PriceResult[]>('recent_checks'),
  openUrl: (url: string) => (inApp ? call<void>('open_url', { url }) : Promise.resolve(void window.open(url, '_blank'))),
  hidePopup: () => call<void>('hide_popup'),
  hideWhisper: () => call<void>('hide_whisper'),
  whisperLog: () => call<string>('whisper_log'),
  autostart: () => call<boolean>('autostart'),
  setAutostart: (on: boolean) => call<void>('set_autostart', { on }),
  pinPopup: (result: PriceResult) => call<void>('pin_popup', { result }),
  pinnedResult: () => call<PriceResult | null>('pinned_result'),
  filterInfo: () => call<FilterInfo>('filter_info'),
  pickFilterDir: () => call<string | null>('pick_filter_dir'),
  writeFilter: () => call<string[]>('write_filter'),
  addSound: (name: string, data: number[]) => call<string>('add_sound', { name, data }),
  soundFile: (name: string) => call<ArrayBuffer | null>('sound_file', { name }),
  gameSound: (n: number) => call<ArrayBuffer | null>('game_sound', { n }),
  filterPreview: (profile: number) => call<FilterEntry[][]>('filter_preview', { profile }),
  createFilter: (name: string, copyFrom: string | null) => call<string>('create_filter', { name, copyFrom }),
  hotkeysOn: () => call<boolean>('hotkeys_state'),
  checkUpdate: () => call<UpdateInfo>('check_update'),
  installUpdate: () => call<void>('install_update'),
  appInfo: () => call<{ version: string; changelog: string }>('app_info'),
};
