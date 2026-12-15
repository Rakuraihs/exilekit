<script lang="ts">
  import CurrencyPairs from '../components/CurrencyPairs.svelte';
  import Chart from '../components/Chart.svelte';
  import Spark from '../components/Spark.svelte';
  import { api } from '../lib/api';
  import { forecast, type Forecast } from '../lib/forecast';
  import CurrencySelect from '../components/CurrencySelect.svelte';
  import { pct } from '../lib/format';
  import { app, money, moneyAlt, rates, saveSettings, toggleWatch, uid } from '../lib/store.svelte';
  import type { EconItem, Series } from '../lib/types';

  type Row = { key: string; type: string; item: EconItem; ch24: number | null };
  let q = $state('');
  let sort = $state<{ by: 'value' | 'ch24' | 'change' | 'volume' | 'name'; dir: 1 | -1 }>({ by: 'value', dir: -1 });
  let sel = $state<Row | null>(null);
  let series = $state<Series | null>(null);
  let fc = $state<Forecast | null>(null);
  let alertRule = $state<'above' | 'below' | 'rise' | 'drop'>('below');
  let alertValue = $state(0);

  const cats = $derived(app.econ?.snapshot.categories ?? []);
  const groups = $derived([...new Set(cats.map((c) => c.group))]);
  const watch = $derived(app.settings?.watch ?? []);

  const rows = $derived.by(() => {
    const ch = app.econ?.change24 ?? {};
    let list: Row[] =
      app.economyType === '__watch'
        ? watch.flatMap((k) => {
            const [t, ...id] = k.split('/');
            const item = cats.find((c) => c.type === t)?.items.find((i) => i.id === id.join('/'));
            return item ? [{ key: k, type: t, item, ch24: ch[k] ?? null }] : [];
          })
        : (q ? cats : cats.filter((c) => c.type === app.economyType)).flatMap((c) =>
            c.items.map((item) => ({ key: `${c.type}/${item.id}`, type: c.type, item, ch24: ch[`${c.type}/${item.id}`] ?? null })),
          );
    if (q) {
      const s = q.toLowerCase();
      list = list.filter((r) => r.item.name.toLowerCase().includes(s) || (r.item.base ?? '').toLowerCase().includes(s));
    }
    const get = (r: Row) => (sort.by === 'name' ? r.item.name : sort.by === 'ch24' ? r.ch24 : sort.by === 'volume' ? (r.item.volume ?? r.item.listings) : r.item[sort.by]) ?? -Infinity;
    return [...list].sort((a, b) => {
      const x = get(a), y = get(b);
      return (typeof x === 'string' ? x.localeCompare(String(y)) : (x as number) - (y as number)) * sort.dir;
    });
  });

  function by(col: typeof sort.by) {
    sort = { by: col, dir: sort.by === col ? (-sort.dir as 1 | -1) : col === 'name' ? 1 : -1 };
  }

  async function open(r: Row) {
    sel = r;
    series = null;
    fc = null;
    alertValue = Math.round(r.item.value * rates().exalted * 10) / 10;
    series = await api.series(r.key);
    fc = forecast(series?.times ?? [], series?.values ?? [], r.item.spark);
  }

  async function addAlert() {
    if (!sel || !app.settings) return;
    await saveSettings({ alerts: [...app.settings.alerts, { id: uid(), key: sel.key, name: sel.item.name, rule: alertRule, value: alertValue, enabled: true, last_fired: null }] });
    app.page = 'alerts';
  }
  const arrow = (c: typeof sort.by) => (sort.by === c ? (sort.dir > 0 ? ' ▲' : ' ▼') : '');
</script>

<div class="eco fade-in">
  <aside>
    <button class="cat" class:active={app.economyType === '__watch'} onclick={() => (app.economyType = '__watch')}>★ Watchlist <span class="faint">{watch.length}</span></button>
    {#each groups as g (g)}
      <div class="group">{g}</div>
      {#each cats.filter((c) => c.group === g) as c (c.type)}
        <button class="cat" class:active={app.economyType === c.type && !q} onclick={() => { app.economyType = c.type; q = ''; }}>{c.label} <span class="faint">{c.items.length}</span></button>
      {/each}
    {/each}
  </aside>
  <section class="main">
    <div class="row wrap top">
      <h1 class="grow">{q ? 'Search all' : app.economyType === '__watch' ? 'Watchlist' : (cats.find((c) => c.type === app.economyType)?.label ?? 'Economy')}</h1>
      <CurrencySelect />
      <input type="search" class="find" placeholder="Search every category…" bind:value={q} />
    </div>
    {#if !app.econ}
      <div class="empty">{app.econLoading ? 'Loading prices…' : app.econError || 'No price data yet.'}</div>
    {:else}
      <div class="table panel">
        <table>
          <thead>
            <tr>
              <th onclick={() => by('name')}>Item{arrow('name')}</th>
              <th class="num" onclick={() => by('value')}>Price{arrow('value')}</th>
              <th class="num" onclick={() => by('ch24')}>24 h{arrow('ch24')}</th>
              <th class="num" onclick={() => by('change')}>7 d{arrow('change')}</th>
              <th class="trend">Trend</th>
              <th class="num" onclick={() => by('volume')}>Volume / listed{arrow('volume')}</th>
              <th></th>
            </tr>
          </thead>
          <tbody>
            {#each rows.slice(0, 400) as r (r.key)}
              <tr class:sel={sel?.key === r.key} onclick={() => open(r)}>
                <td><div class="row">{#if r.item.icon}<img class="icon-img" src={r.item.icon} alt="" data-tip={r.item.name} loading="lazy" />{/if}<div><div>{r.item.name}</div>{#if r.item.base || r.item.variant}<div class="faint small">{[r.item.base, r.item.variant].filter(Boolean).join(' · ')}</div>{/if}</div></div></td>
                <td class="num"><b class="gold">{money(r.item.value)}</b><div class="faint small">{moneyAlt(r.item.value)}</div></td>
                <td class="num" class:up={(r.ch24 ?? 0) > 0} class:down={(r.ch24 ?? 0) < 0}>{pct(r.ch24)}</td>
                <td class="num" class:up={(r.item.change ?? 0) > 0} class:down={(r.item.change ?? 0) < 0}>{pct(r.item.change)}</td>
                <td class="trend"><Spark values={r.item.spark} /></td>
                <td class="num muted">{r.item.volume != null ? money(r.item.volume) : (r.item.listings ?? '—')}</td>
                <td><button class="ghost sm icon" aria-label="Watch" onclick={(e) => { e.stopPropagation(); toggleWatch(r.key); }}>{watch.includes(r.key) ? '★' : '☆'}</button></td>
              </tr>
            {:else}
              <tr><td colspan="7" class="empty">Nothing matches.</td></tr>
            {/each}
          </tbody>
        </table>
      </div>
    {/if}
  </section>
  {#if sel}
    <section class="detail panel fade-in">
      <div class="row"><h2 class="grow">{sel.item.name}</h2><button class="ghost sm icon" aria-label="Close" onclick={() => (sel = null)}>✕</button></div>
      <div class="price display">{money(sel.item.value)}</div>
      <div class="faint">{moneyAlt(sel.item.value)} · 24 h {pct(sel.ch24)} · 7 d {pct(sel.item.change)}</div>
      {#if sel.type === 'Currency'}<CurrencyPairs item={sel.item} />{/if}
      {#if series}<Chart times={series.times} values={series.values} />{:else}<div class="skeleton" style="height:180px"></div>{/if}
      {#if fc}
        <div class="fc fc-{fc.dir}">{fc.dir === 'up' ? '▲ Likely rising' : fc.dir === 'down' ? '▼ Likely falling' : '● Holding steady'} <span class="muted">· {pct(fc.pct24)} next 24 h · confidence {Math.round(fc.confidence * 100)}%</span></div>
        <p class="faint small">Trend line through recent prices, extended a day ahead. Markets turn; this is not advice.</p>
      {/if}
      <div class="row">
        <button class="sm" onclick={() => toggleWatch(sel!.key)}>{watch.includes(sel.key) ? '★ Watching' : '☆ Watch'}</button>
      </div>
      <h3>New alert</h3>
      <div class="row">
        <select bind:value={alertRule}>
          <option value="below">Price below (ex)</option><option value="above">Price above (ex)</option>
          <option value="rise">Rises by % in 24 h</option><option value="drop">Drops by % in 24 h</option>
        </select>
        <input type="number" step="any" bind:value={alertValue} style="width: 90px" />
        <button class="sm primary" onclick={addAlert}>Add</button>
      </div>
    </section>
  {/if}
</div>

<style>
  .eco { display: flex; height: 100%; min-height: 0; position: relative; }
  td { white-space: nowrap; }
  /* Narrow (the portrait screen, the menu open): item names wrap, and below 640px the sparkline column goes,
     so the table never scrolls sideways. */
  td:first-child { white-space: normal; min-width: 140px; }
  .table { container-type: inline-size; }
  @container (max-width: 640px) { .trend { display: none; } }
  aside { width: 190px; border-right: 1px solid var(--line); overflow: auto; padding: var(--space-3) var(--space-2); display: flex; flex-direction: column; gap: 2px; }
  .group { font: 600 11px Inter; text-transform: uppercase; letter-spacing: 0.08em; color: var(--faint); margin: 12px 8px 4px; }
  .cat { height: 30px; width: 100%; justify-content: space-between; background: transparent; border-color: transparent; color: var(--muted); font-size: 13px; }
  .cat:hover { background: var(--hover); color: var(--text); border-color: transparent; }
  .cat.active { background: #2a1f12; color: var(--gold2); border-color: var(--line2); }
  .main { flex: 1; min-width: 0; display: flex; flex-direction: column; padding: var(--space-5); gap: var(--space-3); }
  .table { flex: 1; overflow: auto; min-height: 0; }
  tr { cursor: pointer; }
  tr.sel { background: #2a1f12; }
  .gold { color: var(--gold2); font-weight: 600; }
  .small { font-size: 11px; }
  .detail { position: absolute; top: 12px; right: 12px; bottom: 12px; width: min(380px, calc(100% - 24px)); padding: 16px; display: flex; flex-direction: column; gap: 10px; overflow: auto; box-shadow: -12px 0 40px rgba(0,0,0,.55); z-index: 5; background: var(--panel2); }
  .price { font-size: 26px; color: var(--gold2); }
  .fc { font-size: 13px; padding: 6px 10px; border-radius: 6px; background: #1a130c; border: 1px solid var(--line); }
  .fc-up { color: var(--up); } .fc-down { color: var(--down); } .fc-flat { color: var(--currency); }
  .find { width: 280px; max-width: 100%; }
  /* Narrow window: the trend and volume columns go first, so price and change stay readable. */
  @media (max-width: 760px) { aside { width: 140px; } .main { padding: var(--space-3); } th:nth-child(5), td:nth-child(5), th:nth-child(6), td:nth-child(6) { display: none; } td:first-child, td .small { white-space: normal; } }
  p { margin: 0; }
</style>
