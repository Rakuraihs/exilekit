import { api, on } from './api';
import { alt, price } from './format';
import type { Category, EconItem, EconView, Settings } from './types';

export type Page = 'dashboard' | 'price' | 'economy' | 'movers' | 'trade' | 'alerts' | 'filter' | 'settings';

export const app = $state({
  page: 'dashboard' as Page,
  settings: null as Settings | null,
  econ: null as EconView | null,
  econError: '',
  econLoading: false,
  hotkeysOn: false,
  economyType: 'Currency',
});

export async function init() {
  app.settings = await api.settings();
  await loadEcon();
  on('econ-updated', () => loadEcon());
  on<Settings>('settings-changed', (s) => (app.settings = s));
  on<string>('navigate', (p) => (app.page = p as Page));
  setInterval(async () => (app.hotkeysOn = await api.hotkeysOn()), 2000);
}

export async function loadEcon(force = false) {
  app.econLoading = true;
  try {
    app.econ = await api.economy(force);
    app.econError = '';
  } catch (e) {
    app.econError = String(e);
  } finally {
    app.econLoading = false;
  }
}

/** Save a changed copy of the settings (the backend writes it to disk and re-registers hotkeys). */
export async function saveSettings(patch: Partial<Settings>) {
  if (!app.settings) return;
  const next = { ...$state.snapshot(app.settings), ...patch } as Settings;
  await api.saveSettings(next);
  app.settings = next;
}

export function rates() {
  return app.econ?.snapshot.rates ?? { exalted: 1, chaos: 1 };
}

/** The currency the user picked for prices (Settings or any price screen's picker). */
export const unit = () => app.settings?.currency_display ?? 'adaptive';
/** A Divine price in the picked currency, and the same price in div / ex / chaos. */
export const money = (div: number | null | undefined) => price(div, rates(), unit(), category('Currency')?.items);
export const moneyAlt = (div: number | null | undefined) => alt(div, rates(), unit());

export function category(type: string): Category | undefined {
  return app.econ?.snapshot.categories.find((c) => c.type === type);
}

export function lookup(key: string): { cat: Category; item: EconItem } | undefined {
  const [type, ...rest] = key.split('/');
  const cat = category(type);
  const item = cat?.items.find((i) => i.id === rest.join('/'));
  return cat && item ? { cat, item } : undefined;
}

export function toggleWatch(key: string) {
  const w = app.settings?.watch ?? [];
  return saveSettings({ watch: w.includes(key) ? w.filter((k) => k !== key) : [...w, key] });
}

export const uid = () => Math.random().toString(36).slice(2, 10);
