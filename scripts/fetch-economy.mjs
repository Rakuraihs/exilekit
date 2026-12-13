// Hourly economy snapshot for ExileKit, run by .github/workflows/data.yml and published to GitHub Pages.
// Reads only poe.ninja's documented economy endpoints (https://poe.ninja/docs/api), once per hour, with a
// descriptive User-Agent — poe.ninja asks desktop apps to proxy like this instead of calling it per user.
// Usage: node scripts/fetch-economy.mjs [outDir]   (env PREV_URL: where last run's history.json lives)
import { mkdir, readFile, writeFile } from 'node:fs/promises';
import { join } from 'node:path';

const NINJA = 'https://poe.ninja/poe2/api/economy';
const UA = 'ExileKit-data/1.0 (+https://github.com/Rakuraihs/exilekit)';
const OUT = process.argv[2] ?? 'site/data';
const PREV = process.env.PREV_URL ?? 'https://rakuraihs.github.io/exilekit/data';
const LEAGUES = Number(process.env.LEAGUES ?? 2); // current challenge league + its hardcore twin
const KEEP_HOURS = 7 * 24;

// type -> [label, group]; values from the docs' accepted-type tables.
const EXCHANGE = {
  Currency: ['Currency', 'Currency'], Fragments: ['Fragments', 'Endgame'], Abyss: ['Abyssal Bones', 'Endgame'],
  UncutGems: ['Uncut Gems', 'Gems'], LineageSupportGems: ['Lineage Gems', 'Gems'], Essences: ['Essences', 'Currency'],
  SoulCores: ['Soul Cores', 'Currency'], Idols: ['Idols', 'Currency'], Runes: ['Runes', 'Currency'], Ritual: ['Omens', 'Endgame'],
  Expedition: ['Expedition', 'Endgame'], Delirium: ['Liquid Emotions', 'Endgame'], Breach: ['Catalysts', 'Endgame'],
  Verisium: ['Verisium', 'Endgame'], Forgemarks: ['Forgemarks & Bloodmarks', 'Currency'],
};
const STASH = {
  UniqueWeapons: ['Weapons', 'Uniques'], UniqueArmours: ['Armours', 'Uniques'], UniqueAccessories: ['Accessories', 'Uniques'],
  UniqueFlasks: ['Flasks', 'Uniques'], UniqueCharms: ['Charms', 'Uniques'], UniqueJewels: ['Jewels', 'Uniques'],
  UniqueSanctumRelics: ['Relics', 'Uniques'], UniqueTablets: ['Unique Tablets', 'Uniques'], PrecursorTablets: ['Precursor Tablets', 'Endgame'],
};

const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
async function get(url) {
  for (let attempt = 1; ; attempt++) {
    const r = await fetch(url, { headers: { 'User-Agent': UA, Accept: 'application/json' } });
    if (r.ok) return r.json();
    if (attempt >= 3 || (r.status < 500 && r.status !== 429)) throw new Error(`${r.status} ${url}`);
    await sleep(5000 * attempt);
  }
}
const slug = (s) => s.toLowerCase().replace(/[^a-z0-9]+/g, '-').replace(/^-|-$/g, '');
const round = (v) => (v == null ? null : Number(v.toPrecision(5)));

async function previousHistory(sl) {
  try {
    if (PREV.startsWith('file:')) return JSON.parse(await readFile(new URL(`${PREV}/${sl}/history.json`)));
    const r = await fetch(`${PREV}/${sl}/history.json`, { headers: { 'User-Agent': UA } });
    return r.ok ? await r.json() : null;
  } catch {
    return null;
  }
}

async function league(id) {
  const q = (type) => `league=${encodeURIComponent(id)}&type=${type}`;
  const categories = [];
  let rates = null;
  for (const [type, [label, group]] of Object.entries(EXCHANGE)) {
    const j = await get(`${NINJA}/exchange/current/overview?${q(type)}`);
    await sleep(400);
    const meta = new Map((j.items ?? []).map((i) => [i.id, i]));
    if (type === 'Currency') rates = { exalted: j.core?.rates?.exalted ?? 0, chaos: j.core?.rates?.chaos ?? 0 };
    const items = (j.lines ?? []).map((l) => ({
      id: l.id, name: meta.get(l.id)?.name ?? l.id, icon: meta.get(l.id)?.image ?? null, value: round(l.primaryValue),
      volume: round(l.volumePrimaryValue), change: round(l.sparkline?.totalChange), spark: l.sparkline?.data ?? [],
    }));
    // The reference currency (Divine) has no line of its own.
    if (type === 'Currency' && j.core?.primary && !items.some((i) => i.id === j.core.primary)) {
      const p = (j.core.items ?? []).find((i) => i.id === j.core.primary);
      if (p) items.unshift({ id: p.id, name: p.name, icon: p.image, value: 1, volume: null, change: 0, spark: [] });
    }
    categories.push({ type, kind: 'exchange', label, group, items });
  }
  for (const [type, [label, group]] of Object.entries(STASH)) {
    const j = await get(`${NINJA}/stash/current/item/overview?${q(type)}`);
    await sleep(400);
    const items = (j.lines ?? []).map((l) => ({
      id: l.detailsId ?? String(l.id), name: l.name, base: l.baseType ?? null, variant: l.variant ?? null, icon: l.icon ?? null,
      value: round(l.primaryValue), listings: l.listingCount ?? null, change: round(l.sparkLine?.totalChange), spark: l.sparkLine?.data ?? [],
      category: l.category ?? null,
    }));
    categories.push({ type, kind: 'stash', label, group, items });
  }
  return { rates, categories };
}

const now = Math.floor(Date.now() / 3600_000) * 3600; // hour bucket
const leagues = (await get(`${NINJA}/leagues`)).filter((l) => !/early access/i.test(l.name)).slice(0, LEAGUES);
const index = { updatedAt: new Date().toISOString(), leagues: [] };
for (const l of leagues) {
  const sl = slug(l.id);
  const { rates, categories } = await league(l.id);
  const dir = join(OUT, sl);
  await mkdir(dir, { recursive: true });
  await writeFile(join(dir, 'all.json'), JSON.stringify({ updatedAt: index.updatedAt, league: l.id, rates, categories }));

  const prev = (await previousHistory(sl)) ?? { times: [], series: {} };
  const keep = prev.times.map((t, i) => [t, i]).filter(([t]) => t !== now && t > now - KEEP_HOURS * 3600);
  const times = [...keep.map(([t]) => t), now];
  const series = {};
  const current = new Map(categories.flatMap((c) => c.items.map((i) => [`${c.type}/${i.id}`, i.value])));
  for (const key of new Set([...Object.keys(prev.series), ...current.keys()])) {
    const old = prev.series[key] ?? [];
    const vals = [...keep.map(([, i]) => old[i] ?? null), current.get(key) ?? null];
    if (vals.some((v) => v != null)) series[key] = vals;
  }
  await writeFile(join(dir, 'history.json'), JSON.stringify({ times, series }));
  index.leagues.push({ id: l.id, name: l.name, slug: sl });
  console.log(`${l.id}: ${categories.reduce((n, c) => n + c.items.length, 0)} items, ${times.length} history points`);
}
await writeFile(join(OUT, 'index.json'), JSON.stringify(index));
