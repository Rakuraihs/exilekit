<script lang="ts">
  import Spark from '../components/Spark.svelte';
  import { api } from '../lib/api';
  import { pct, price } from '../lib/format';
  import { app, lookup, rates, type Page } from '../lib/store.svelte';
  import type { PriceResult } from '../lib/types';

  const tiles: { page: Page; title: string; text: string; hotkey?: string }[] = [
    { page: 'price', title: 'Price Checker', text: 'Hover an item in game and press the hotkey. Uniques and currency from poe.ninja, rares from the trade site.', hotkey: 'price_check' },
    { page: 'economy', title: 'Economy', text: 'Every category with price, 24 h and 7 d change, volume and a history chart.', hotkey: 'economy' },
    { page: 'movers', title: 'Market Movers', text: 'What is rising and falling right now, filtered by trade volume.', hotkey: 'movers' },
    { page: 'trade', title: 'Trade Links', text: 'Open the hovered item on the trade site and keep your own saved searches.', hotkey: 'trade_link' },
    { page: 'alerts', title: 'Price Alerts', text: 'A Windows notification when an item crosses your price or moves by a %.' },
    { page: 'settings', title: 'Shortcuts', text: 'See and change every hotkey, per screen.' },
  ];

  let recent = $state<PriceResult[]>([]);
  $effect(() => { api.recent().then((r) => (recent = r.slice(0, 5))); });

  const watch = $derived((app.settings?.watch ?? []).map((k) => ({ k, hit: lookup(k) })).filter((w) => w.hit));
  const movers = $derived.by(() => {
    const c = app.econ?.change24 ?? {};
    const all = Object.entries(c)
      .map(([k, v]) => ({ k, v, hit: lookup(k) }))
      .filter((m) => m.hit && (m.hit.item.volume ?? 0) * rates().exalted >= 50);
    all.sort((a, b) => b.v - a.v);
    return { up: all.filter((m) => m.v > 0).slice(0, 5), down: all.filter((m) => m.v < 0).slice(-5).reverse() };
  });
</script>

<div class="page fade-in">
  <h1>Dashboard</h1>
  <div class="tiles">
    {#each tiles as t (t.page)}
      {@const key = t.hotkey ? app.settings?.hotkeys[t.hotkey] : ''}
      <button class="tile panel" onclick={() => (app.page = t.page)}>
        <div class="row"><h2 class="grow">{t.title}</h2>{#if key}<kbd>{key}</kbd>{/if}</div>
        <p class="muted">{t.text}</p>
      </button>
    {/each}
  </div>

  <div class="cols">
    <section class="panel box">
      <h3>Watchlist</h3>
      {#each watch as w (w.k)}
        <button class="line ghost" onclick={() => { app.economyType = w.k.split('/')[0]; app.page = 'economy'; }}>
          {#if w.hit!.item.icon}<img class="icon-img" src={w.hit!.item.icon} alt="" />{/if}
          <span class="grow name">{w.hit!.item.name}</span>
          <Spark values={w.hit!.item.spark} width={60} height={20} />
          <b class="gold">{price(w.hit!.item.value, rates())}</b>
        </button>
      {:else}<p class="muted">Star items in Economy or after a price check to follow them here.</p>{/each}
    </section>
    <section class="panel box">
      <h3>Top movers · 24 h</h3>
      {#each movers.up as m (m.k)}<div class="line"><span class="grow name">{m.hit!.item.name}</span><b class="up">{pct(m.v)}</b></div>{/each}
      {#each movers.down as m (m.k)}<div class="line"><span class="grow name">{m.hit!.item.name}</span><b class="down">{pct(m.v)}</b></div>{/each}
      {#if !movers.up.length && !movers.down.length}<p class="muted">24 h changes appear once the hourly history has a day of data.</p>{/if}
    </section>
    <section class="panel box">
      <h3>Recent price checks</h3>
      {#each recent as r, i (i)}
        <div class="line"><span class="grow name rarity-{r.item.rarity}">{r.item.name}</span><span class="muted">{r.item.base !== r.item.name ? r.item.base : ''}</span></div>
      {:else}<p class="muted">Press <kbd>{app.settings?.hotkeys.price_check || 'Ctrl+E'}</kbd> over an item in game.</p>{/each}
    </section>
  </div>
  {#if app.econError}<p class="error">Prices could not load: {app.econError}</p>{/if}
</div>

<style>
  .page { padding: 22px 26px; display: flex; flex-direction: column; gap: 18px; }
  .tiles { display: grid; grid-template-columns: repeat(auto-fill, minmax(260px, 1fr)); gap: 12px; }
  .tile { height: auto; display: block; text-align: left; padding: 16px; white-space: normal; transition: transform 0.18s var(--ease), border-color 0.18s, box-shadow 0.18s; }
  .tile:hover { transform: translateY(-2px); border-color: var(--gold); box-shadow: var(--shadow); }
  .tile p { margin: 8px 0 0; font-size: 13px; line-height: 1.45; }
  .cols { display: grid; grid-template-columns: repeat(3, minmax(0, 1fr)); gap: 12px; }
  .box { padding: 14px; display: flex; flex-direction: column; gap: 4px; min-width: 0; }
  .box h3 { margin-bottom: 6px; }
  .line { display: flex; align-items: center; gap: 8px; height: 34px; width: 100%; padding: 0 6px; font-size: 13px; text-align: left; }
  .name { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .gold { color: var(--gold2); }
  p { margin: 0; font-size: 13px; }
</style>
