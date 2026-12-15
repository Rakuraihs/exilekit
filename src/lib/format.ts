import type { Category, EconItem, Item, Mod, Rates } from './types';

/** Currencies a price can be shown in. The id is the poe.ninja Currency id (adaptive: the biggest of ex / chaos / div it reaches 1 of). */
export const UNITS = [
  { id: 'adaptive', label: 'Adaptive (ex / chaos / div)', short: '' },
  { id: 'divine', label: 'Divine Orb', short: 'div' },
  { id: 'exalted', label: 'Exalted Orb', short: 'ex' },
  { id: 'chaos', label: 'Chaos Orb', short: 'chaos' },
  { id: 'annul', label: 'Orb of Annulment', short: 'annul' },
  { id: 'chance', label: 'Orb of Chance', short: 'chance' },
  { id: 'alch', label: 'Orb of Alchemy', short: 'alch' },
];

/** The currency a price in `mode` is shown in. Adaptive: the biggest of ex / chaos / div the price reaches 1 of
 *  (so "3 ex", then "2 chaos", then "1.5 div"); under 1 of each, the cheapest coin. Without rates: ex or div. */
export function unitOf(div: number, mode: string, rates?: Rates): string {
  if (mode !== 'adaptive' && UNITS.some((u) => u.id === mode)) return mode;
  const coins = ([['divine', 1], ['exalted', rates?.exalted || 0], ['chaos', rates?.chaos || 0]] as const).filter(([, per]) => per > 0);
  const reached = coins.filter(([, per]) => div * per >= 0.995).sort((a, b) => a[1] - b[1]); // 0.5%: a coin priced against its own rate
  return (reached[0] ?? [...coins].sort((a, b) => b[1] - a[1])[0])[0];
}

/** How many of a currency one Divine Orb buys; null when its price is unknown. */
function perDiv(unit: string, rates: Rates, currency?: EconItem[]): number | null {
  if (unit === 'divine') return 1;
  if (unit === 'exalted') return rates.exalted;
  if (unit === 'chaos') return rates.chaos;
  const v = currency?.find((c) => c.id === unit)?.value;
  return v ? 1 / v : null;
}

/** Price in Divine Orbs -> readable "1.25 div" / "37 ex" / "4 chance", in the chosen currency (`currency` = poe.ninja Currency items). */
export function price(div: number | null | undefined, rates: Rates, mode = 'adaptive', currency?: EconItem[]): string {
  if (div == null || !isFinite(div)) return '—';
  const unit = unitOf(div, mode, rates), per = perDiv(unit, rates, currency);
  if (per == null) return price(div, rates);
  return `${num(div * per, unit === 'divine' ? 3 : 2)} ${UNITS.find((u) => u.id === unit)!.short}`;
}

/** The same price in div, ex and chaos, minus the one the main price is already in. */
export function alt(div: number | null | undefined, rates: Rates, mode = 'adaptive'): string {
  if (div == null || !isFinite(div)) return '';
  const shown = unitOf(div, mode, rates);
  return ['divine', 'exalted', 'chaos'].filter((u) => u !== shown).map((u) => price(div, rates, u)).join(' · ');
}

export function num(n: number, small = 2): string {
  const a = Math.abs(n);
  if (a >= 1000) return n.toLocaleString('en-US', { maximumFractionDigits: 0 });
  if (a >= 100) return n.toFixed(0);
  if (a >= 10) return n.toFixed(1).replace(/\.0$/, '');
  if (a >= 1) return n.toFixed(2).replace(/\.?0+$/, '');
  return n.toFixed(small).replace(/\.?0+$/, '') || '0';
}

export function pct(n: number | null | undefined): string {
  if (n == null || !isFinite(n)) return '—';
  return `${n > 0 ? '+' : ''}${Math.abs(n) >= 100 ? n.toFixed(0) : n.toFixed(1)}%`;
}

/** Trade listing price -> Divine Orbs, using poe.ninja currency values. */
export function toDiv(amount: number, currency: string, rates: Rates, currencyCat?: Category): number | null {
  if (currency === 'divine') return amount;
  if (currency === 'exalted') return amount / rates.exalted;
  if (currency === 'chaos') return amount / rates.chaos;
  const c = currencyCat?.items.find((i) => i.id === currency);
  return c ? amount * c.value : null;
}

export function ago(iso: string | null | number): string {
  if (iso == null) return '';
  const t = typeof iso === 'number' ? iso * 1000 : Date.parse(iso);
  const m = Math.max(0, Math.round((Date.now() - t) / 60000));
  if (m < 60) return `${m}m ago`;
  const h = Math.round(m / 60);
  return h < 48 ? `${h}h ago` : `${Math.round(h / 24)}d ago`;
}

export const median = (xs: number[]) => {
  if (!xs.length) return null;
  const s = [...xs].sort((a, b) => a - b);
  return s.length % 2 ? s[(s.length - 1) / 2] : (s[s.length / 2 - 1] + s[s.length / 2]) / 2;
};

/** One currency priced in another: `rate` of `other` per 1 item, and how that rate moved (%). */
export interface Pair { other: EconItem; rate: number; ch24: number | null; ch7: number | null }

/**
 * The nearest pricier ("up") and cheaper ("down") traded currency for a currency item.
 * Both prices are in Divine, so a pair's change is (1 + a) / (1 + b) - 1. Thin markets are skipped:
 * poe.ninja lists some with no trades and a placeholder price.
 */
export function neighbours(item: EconItem, currency: EconItem[], change24: Record<string, number>, minVolume = 20) {
  const ok = currency.filter((c) => c.id !== item.id && c.value > 0 && (c.volume ?? 0) >= minVolume);
  const up = ok.filter((c) => c.value > item.value).sort((a, b) => a.value - b.value)[0];
  const down = ok.filter((c) => c.value < item.value).sort((a, b) => b.value - a.value)[0];
  const rel = (a: number | null | undefined, b: number | null | undefined) =>
    a == null || b == null ? null : ((1 + a / 100) / (1 + b / 100) - 1) * 100;
  const pair = (o: EconItem | undefined): Pair | undefined =>
    o && {
      other: o,
      rate: item.value / o.value,
      ch24: rel(change24[`Currency/${item.id}`], change24[`Currency/${o.id}`]),
      ch7: rel(item.change, o.change),
    };
  return { up: pair(up), down: pair(down) };
}

/** Where a mod's roll sits in its range: 0..1 (low..perfect), or above/below it (corruption can do that).
 *  null when the mod has no range that can roll (no advanced copy, or a fixed value). */
export interface Roll { pct: number; out: 'above' | 'below' | null; text: string }
export function roll(m: Mod): Roll | null {
  const parts: { v: number; lo: number; hi: number }[] = [];
  (m.ranges ?? []).forEach((r, i) => { if (r && m.values[i] != null) parts.push({ v: m.values[i], lo: r[0], hi: r[1] }); });
  if (!parts.length) return null;
  const above = parts.some((p) => p.v > p.hi), below = parts.some((p) => p.v < p.lo);
  const rolling = parts.filter((p) => p.hi > p.lo);
  if (!rolling.length && !above && !below) return null;
  const pct = rolling.length ? rolling.reduce((a, p) => a + Math.min(1, Math.max(0, (p.v - p.lo) / (p.hi - p.lo))), 0) / rolling.length : above ? 1 : 0;
  const text = parts.map((p) => `${p.v} of ${p.lo === p.hi ? p.lo : `${p.lo}–${p.hi}`}`).join(', ');
  return { pct, out: above ? 'above' : below ? 'below' : null, text };
}

/** A mod's text with its numbers as '#', for remembering a mod at any value (like the trade site's stat ids). */
export const modKey = (text: string) => text.replace(/[+-]?\d+(?:\.\d+)?/g, '#').toLowerCase().trim();

/** Gear slots for upgrade compare, by item class; flasks, charms, jewels and the like aren't compared. */
const SLOTS: Record<string, string> = {
  Helmets: 'helmet', 'Body Armours': 'body armour', Gloves: 'gloves', Boots: 'boots', Rings: 'ring', Amulets: 'amulet', Belts: 'belt',
  Shields: 'shield', Bucklers: 'buckler', Foci: 'focus', Quivers: 'quiver', Wands: 'wand', Staves: 'staff', Sceptres: 'sceptre',
};
/** Which of your gear slots an item goes in: every attack weapon shares one slot, the rest go by item class. */
export function slotOf(it: Item): string | null {
  if (!['Rare', 'Unique', 'Magic', 'Normal'].includes(it.rarity)) return null;
  return it.props.aps != null ? 'Weapon' : it.class in SLOTS ? it.class : null;
}
export const slotName = (slot: string) => SLOTS[slot] ?? 'weapon';

/** One line of an upgrade compare: the new item's value, yours, and new minus yours (null = the item lacks it). */
export interface Diff { label: string; next: number | null; mine: number | null; delta: number }
const avg = (v: number[]) => v.reduce((a, b) => a + b, 0) / v.length;
function stats(it: Item): Map<string, number> {
  const m = new Map<string, number>();
  const put = (k: string, v: number | null | undefined) => { if (v != null && Number.isFinite(v) && v !== 0) m.set(k, (m.get(k) ?? 0) + v); };
  const p = it.props;
  if (p.aps != null) {
    if (p.phys) put('Physical DPS', avg(p.phys) * p.aps);
    if (p.ele.length) put('Elemental DPS', p.ele.reduce((a, r) => a + avg(r), 0) * p.aps);
  }
  put('Armour', p.armour); put('Evasion Rating', p.evasion); put('Energy Shield', p.es); put('Block chance %', p.block); put('Spirit', p.spirit);
  put('Critical Hit Chance %', p.aps != null ? p.crit : null);
  // Local mods are already inside the item's own numbers (DPS, crit, armour, block), so they aren't counted twice.
  const local = p.aps != null ? LOCAL_WEAPON : p.armour ?? p.evasion ?? p.es ?? p.block ? LOCAL_DEFENCE : null;
  for (const md of it.mods) {
    const label = md.text.replace(/\d+(?:\.\d+)?/g, '#');
    if (md.values.length && !local?.test(label)) put(label, avg(md.values));
  }
  return m;
}
const LOCAL_WEAPON = /^(Adds # to # \w+ Damage|#% increased Physical Damage|#% increased Attack Speed|\+#% to Critical Hit Chance)$/;
const LOCAL_DEFENCE = /^(\+# to (Armour|Evasion Rating|maximum Energy Shield)|#% increased (Armour|Evasion Rating|Energy Shield|Armour and Evasion|Armour and Energy Shield|Evasion and Energy Shield|Armour, Evasion and Energy Shield|Block chance))$/;
const modLabel = (t: string) => t.replace(/\d+(?:\.\d+)?/g, '#');
/** A trade listing's mod lines against an item's mods, line by line (numbers as '#'): each line's change against
 *  the item's same mod (null = the item lacks it), and the item's mods the listing lacks. */
export function modsVs(lines: string[], it: Item) {
  const mine = new Map(it.mods.filter((m) => m.values.length).map((m) => [modLabel(m.text), m]));
  const rows = lines.map((text) => {
    const v = (text.match(/\d+(?:\.\d+)?/g) ?? []).map(Number), m = mine.get(modLabel(text));
    return { text, delta: m && v.length ? avg(v) - avg(m.values) : null, theirs: !m };
  });
  const seen = new Set(lines.map(modLabel));
  return { rows, missing: [...mine.entries()].filter(([k]) => !seen.has(k)).map(([, m]) => m.text) };
}
/** Every stat either item has, biggest change first. */
export function compare(next: Item, mine: Item): Diff[] {
  const a = stats(next), b = stats(mine);
  return [...new Set([...a.keys(), ...b.keys()])]
    .map((label) => ({ label, next: a.get(label) ?? null, mine: b.get(label) ?? null, delta: (a.get(label) ?? 0) - (b.get(label) ?? 0) }))
    .filter((d) => Math.abs(d.delta) > 1e-9)
    .sort((x, y) => Math.abs(y.delta) - Math.abs(x.delta));
}
