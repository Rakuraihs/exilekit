<script lang="ts">
  import Spark from '../components/Spark.svelte';
  import CurrencySelect from '../components/CurrencySelect.svelte';
  import { pct } from '../lib/format';
  import { app, money, moneyAlt, rates, toggleWatch } from '../lib/store.svelte';

  let span = $state<'24h' | '7d'>('24h');
  let minVol = $state(20);
  let group = $state('all');

  const groups = $derived([...new Set((app.econ?.snapshot.categories ?? []).map((c) => c.group))]);
  const list = $derived.by(() => {
    const ch = app.econ?.change24 ?? {};
    const ex = rates().exalted;
    return (app.econ?.snapshot.categories ?? [])
      .filter((c) => group === 'all' || c.group === group)
      .flatMap((c) =>
        c.items.map((i) => ({ key: `${c.type}/${i.id}`, cat: c.label, item: i, v: span === '24h' ? ch[`${c.type}/${i.id}`] : i.change })),
      )
      // Volume is in divine for exchange items; uniques only have a listing count.
      .filter((m) => m.v != null && isFinite(m.v) && (m.item.volume != null ? m.item.volume * ex >= minVol : (m.item.listings ?? 0) >= 5));
  });
  const up = $derived([...list].sort((a, b) => b.v! - a.v!).slice(0, 25));
  const down = $derived([...list].sort((a, b) => a.v! - b.v!).slice(0, 25));
</script>

<div class="page fade-in">
  <div class="row wrap">
    <h1 class="grow">Market Movers</h1>
    <div class="seg">
      <button class:on={span === '24h'} onclick={() => (span = '24h')}>24 h</button>
      <button class:on={span === '7d'} onclick={() => (span = '7d')}>7 d</button>
    </div>
    <CurrencySelect />
    <select bind:value={group}><option value="all">All categories</option>{#each groups as g (g)}<option value={g}>{g}</option>{/each}</select>
    <label class="row muted">Min volume <input type="number" bind:value={minVol} style="width: 80px" /> ex</label>
  </div>
  <p class="muted note">Ranked by price change with enough trade volume to be real. Low-volume swings are hidden. Real currency-flip margins (buy/sell spread) need GGG's currency exchange API and are planned for a later version.</p>
  <div class="cols">
    {#each [{ title: 'Rising', rows: up, cls: 'up' }, { title: 'Falling', rows: down, cls: 'down' }] as col (col.title)}
      <section class="panel box">
        <h2 class={col.cls}>{col.title}</h2>
        {#each col.rows as m (m.key)}
          <div class="line">
            {#if m.item.icon}<img class="icon-img" src={m.item.icon} alt="" data-tip={m.item.name} loading="lazy" />{/if}
            <div class="grow name"><div>{m.item.name}</div><div class="faint small">{m.cat}</div></div>
            <Spark values={m.item.spark} width={64} height={20} />
            <span class="gold" data-tip={moneyAlt(m.item.value)}>{money(m.item.value)}</span>
            <b class={col.cls} style="width: 64px; text-align: right">{pct(m.v)}</b>
            <button class="ghost sm icon" aria-label="Watch" onclick={() => toggleWatch(m.key)}>{app.settings?.watch.includes(m.key) ? '★' : '☆'}</button>
          </div>
        {:else}<p class="muted">{span === '24h' ? 'No 24 h data yet: the hourly history needs a day to fill up. Try 7 d.' : 'No data.'}</p>{/each}
      </section>
    {/each}
  </div>
</div>

<style>
  .page { height: 100%; }
  .seg { display: flex; }
  .seg button { border-radius: 0; }
  .seg button:first-child { border-radius: 6px 0 0 6px; }
  .seg button:last-child { border-radius: 0 6px 6px 0; border-left: none; }
  .seg .on { background: linear-gradient(#a27b35, #7a5a22); color: #160f06; border-color: #8c6a2e; }
  h1 { flex: 1 1 220px; }
  .note { margin: 0; font-size: 12px; }
  .cols { display: grid; grid-template-columns: 1fr 1fr; gap: 12px; flex: 1; min-height: 0; }
  .box { overflow: auto; }
  @media (max-width: 760px) { .cols { grid-template-columns: 1fr; grid-auto-rows: minmax(260px, 1fr); } }
  .box h2 { margin-bottom: 8px; }
  .line { display: flex; align-items: center; gap: 10px; padding: 4px 4px; border-bottom: 1px solid #241a10; font-size: 13px; }
  .name { overflow: hidden; } .name div { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .small { font-size: 11px; }
  .gold { color: var(--gold2); min-width: 70px; text-align: right; white-space: nowrap; flex: none; }
  p { margin: 0; }
</style>
