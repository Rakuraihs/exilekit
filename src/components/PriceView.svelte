<script lang="ts">
  import { untrack } from 'svelte';
  import { api } from '../lib/api';
  import { forecast, type Forecast } from '../lib/forecast';
  import { ago, alt, compare, median, modKey, modsVs, num, pct, price, roll, slotName, slotOf, toDiv, unitOf } from '../lib/format';
  import { app, category, saveSettings, toggleWatch, uid, unit } from '../lib/store.svelte';
  import type { Listing, PriceResult, SearchSpec, StatFilter, TradeResult } from '../lib/types';
  import CurrencyPairs from './CurrencyPairs.svelte';
  import CurrencySelect from './CurrencySelect.svelte';
  import Spark from './Spark.svelte';

  /** `onpin`: the compare side panel opened or closed (the price window widens for it). */
  let { result, compact = false, onpin }: { result: PriceResult; compact?: boolean; onpin?: (open: boolean) => void } = $props();

  let spec = $state<SearchSpec | null>(null);
  let trade = $state<TradeResult | null>(null);
  let tradeError = $state<string | null>(null);
  let searching = $state(false);
  let fc = $state<Forecast | null>(null);
  let saved = $state(false);
  let alertOpen = $state(false);
  let alertRule = $state<'above' | 'below' | 'rise' | 'drop'>('below');
  let alertValue = $state(0);
  let alertAdded = $state(false);
  /** Listings come most expensive first (as last searched); then there is no "cheapest" estimate. */
  let tradeDesc = $state(false);
  /** The hovered listing and where its compare panel goes: over the half of the window away from the pointer. */
  let peek = $state<{ i: number; style: string } | null>(null);
  let root = $state<HTMLElement>();
  /** Clicked listings stay open in the side panel, newest first, to compare at leisure; hover only peeks. */
  let pinned = $state<number[]>([]);
  $effect(() => {
    const open = pinned.length > 0;
    untrack(() => onpin?.(open));
  });
  let sideEl = $state<HTMLElement>();
  const pin = (i: number) => {
    const was = pinned.includes(i);
    pinned = was ? pinned.filter((p) => p !== i) : [i, ...pinned];
    peek = null;
    // Narrow: the panel sits under the listings, so bring it into view. Checked after the popup has had time
    // to widen for it (then it sits beside the listings and nothing should scroll).
    if (!was)
      setTimeout(() => sideEl && getComputedStyle(sideEl).position !== 'sticky' && sideEl.scrollIntoView({ block: 'nearest', behavior: 'smooth' }), 300);
  };
  const unpin = (i: number) => (pinned = pinned.filter((p) => p !== i));

  /** Per listing: what its Copy whisper button last did. */
  let act = $state<Record<string, { ok: boolean; text: string }>>({});
  async function copyWhisper(l: Listing) {
    if (!l.whisper || !l.id) return;
    try {
      await api.copyText(l.whisper);
      act[l.id] = { ok: true, text: 'Whisper copied: paste it in game chat' };
    } catch {
      act[l.id] = { ok: false, text: 'Could not copy the whisper' };
    }
  }
  let loadingMore = $state(false);
  /** The next 10 listings of the same search (one fetch request, only on click: the trade site rate-limits). */
  async function more() {
    if (!trade?.query_id || !trade.rest?.length) return;
    loadingMore = true;
    tradeError = null;
    try {
      const next = await api.tradeMore(trade.query_id, trade.rest.slice(0, 10));
      trade = { ...trade, listings: [...trade.listings, ...next], rest: trade.rest.slice(10) };
    } catch (e) {
      tradeError = String(e);
    } finally {
      loadingMore = false;
    }
  }
  function peekAt(i: number, e: Event) {
    const r = (e.currentTarget as HTMLElement).getBoundingClientRect(), box = root!.getBoundingClientRect();
    const below = r.top + r.height / 2 < innerHeight / 2;
    const at = below ? `top:${Math.round(r.bottom + 8)}px;max-height:${Math.round(innerHeight - r.bottom - 16)}px` : `bottom:${Math.round(innerHeight - r.top + 8)}px;max-height:${Math.round(r.top - 16)}px`;
    peek = { i, style: `left:${Math.round(box.left)}px;width:${Math.round(box.width)}px;${at}` };
  }

  const it = $derived(result.item);
  const rates = $derived(result.rates.exalted ? result.rates : (app.econ?.snapshot.rates ?? { exalted: 1, chaos: 1 }));
  const hit = $derived(result.ninja[0] ?? null);
  const mode = $derived(unit());
  const cur = $derived(category('Currency')?.items);
  const show = (div: number | null | undefined) => price(div, rates, mode, cur);
  // Upgrade compare: your remembered item for this slot (rings: two, pick which one).
  const slot = $derived(slotOf(it));
  const mine = $derived(slot ? (app.settings?.my_items?.[slot] ?? []) : []);
  let mineIdx = $state(0);
  const same = (a: typeof it, b: typeof it) => a.name === b.name && a.base === b.base && JSON.stringify(a.mods) === JSON.stringify(b.mods);
  const isMine = $derived(mine.some((m) => same(m, it)));
  const against = $derived(mine[Math.min(mineIdx, mine.length - 1)] ?? null);
  const diffs = $derived(against && !isMine ? compare(it, against) : []);
  function markMine() {
    if (!slot || !app.settings) return;
    const keep = slot === 'Rings' ? 2 : 1;
    const list = [...mine];
    if (list.length >= keep) list.splice(Math.min(mineIdx, list.length - 1), 1);
    list.push($state.snapshot(it) as typeof it);
    saveSettings({ my_items: { ...app.settings.my_items, [slot]: list } });
  }
  function forgetMine() {
    if (!slot || !app.settings) return;
    saveSettings({ my_items: { ...app.settings.my_items, [slot]: mine.filter((m) => !same(m, it)) } });
  }
  const fmt = (v: number | null) => (v == null ? '—' : Math.abs(v) >= 100 ? v.toFixed(0) : +v.toFixed(1) + '');

  // Waystone check: mods the user marked bad (remembered at any value) flag every later waystone.
  const isWaystone = $derived(it.class.includes('Waystone'));
  const bad = $derived(new Set(app.settings?.waystone_bad ?? []));
  const badCount = $derived(it.mods.filter((m) => bad.has(modKey(m.text))).length);
  function toggleBad(text: string) {
    const k = modKey(text), list = app.settings?.waystone_bad ?? [];
    saveSettings({ waystone_bad: list.includes(k) ? list.filter((x) => x !== k) : [...list, k] });
  }
  const rollOf = $derived(new Map(result.item.mods.map((m) => [m.text, roll(m)])));
  const watched = $derived(hit ? (app.settings?.watch ?? []).includes(hit.key) : false);

  $effect(() => {
    spec = result.spec ? structuredClone($state.snapshot(result.spec)) : null;
    trade = result.trade;
    tradeError = result.trade_error;
    saved = false;
    alertOpen = false;
    alertAdded = false;
    fc = null;
    peek = null;
    pinned = [];
    tradeDesc = false;
    const h = result.ninja[0];
    if (h) {
      alertValue = Math.round(h.item.value * untrack(() => rates.exalted) * 10) / 10;
      api.series(h.key).then((s) => (fc = forecast(s?.times ?? [], s?.values ?? [], h.item.spark)));
    }
  });

  const listingDiv = $derived(
    (trade?.listings ?? []).map((l) => toDiv(l.amount, l.currency, rates, category('Currency'))).filter((v): v is number => v != null),
  );
  const estimate = $derived(tradeDesc ? null : median(listingDiv.slice(0, 5)));

  async function search() {
    if (!spec) return;
    searching = true;
    tradeError = null;
    peek = null;
    pinned = [];
    try {
      const desc = !!spec.sort_desc;
      trade = await api.tradeSearch($state.snapshot(spec));
      tradeDesc = desc;
    } catch (e) {
      tradeError = String(e);
    } finally {
      searching = false;
    }
  }

  function setKind(s: StatFilter, kind: string) {
    const k = s.kinds?.find(([name]) => name === kind);
    if (k) [s.kind, s.id] = k;
  }
  /** Fractured, desecrated or crafted: the trade site's "explicit" finds these and the plain roll. */
  const special = (s: StatFilter) => ['fractured', 'desecrated', 'crafted'].includes(s.kind) && !!s.kinds?.some(([k]) => k === 'explicit');
  const hasSpecial = $derived(!!spec && (spec.stats.some(special) || !!spec.corrupted || !!spec.states?.some(([, on]) => on)));
  const stateLabel: Record<string, string> = { twice_corrupted: 'Twice corrupted', sanctified: 'Sanctified', mirrored: 'Mirrored', foreseeing: 'Foreseeing', mutated: 'Cultivated Vaal' };
  function allNormal() {
    if (!spec) return;
    spec.stats.filter(special).forEach((s) => setKind(s, 'explicit'));
    spec.corrupted = null;
    spec.states?.forEach((s) => (s[1] = false));
    search();
  }

  async function saveSearch() {
    if (!trade || !app.settings) return;
    const name = it.rarity === 'Unique' ? it.name : `${it.rarity} ${it.base}`;
    await saveSettings({ saved_searches: [...app.settings.saved_searches, { id: uid(), name, url: trade.url }] });
    saved = true;
  }

  async function addAlert() {
    if (!hit || !app.settings) return;
    const a = { id: uid(), key: hit.key, name: hit.item.name, rule: alertRule, value: alertValue, enabled: true, last_fired: null };
    await saveSettings({ alerts: [...app.settings.alerts, a] });
    alertOpen = false;
    alertAdded = true;
  }

  const kindLabel: Record<string, string> = { explicit: 'Explicit', implicit: 'Implicit', rune: 'Augment', enchant: 'Enchant', crafted: 'Crafted', fractured: 'Fractured', desecrated: 'Desecrated', skill: 'Skill' };
</script>

<div class="pv-host">
<div class="pv-wrap" class:pinned={pinned.length > 0}>
<div class="pv fade-in" class:compact bind:this={root}>
  <div class="head">
    <div class="grow">
      <div class="name rarity-{it.rarity}">{it.name}</div>
      {#if it.base && it.base !== it.name}<div class="base rarity-{it.rarity}">{it.base}</div>{/if}
      <div class="meta muted">
        {it.class}{#if it.ilvl} · iLvl {it.ilvl}{/if}{#if it.level} · Level {it.level}{/if}{#if it.waystone_tier} · Tier {it.waystone_tier}{/if}{#if it.quality} · Q{it.quality}%{/if}
        {#if it.corrupted}<span class="chip corrupt">Corrupted</span>{/if}{#each it.states ?? [] as s (s)}<span class="chip">{stateLabel[s] ?? s}</span>{/each}
      </div>
    </div>
    {#if hit?.item.icon}<img class="big-icon" src={hit.item.icon} alt="" />{/if}
  </div>

  {#if isWaystone && it.mods.length}
    <div class="panel way" class:danger={badCount > 0}>
      <div class="verdict">{#if badCount}✗ {badCount} bad mod{badCount > 1 ? 's' : ''} for you: skip or reroll{:else}✓ No bad mods for you{/if}</div>
      {#each it.mods as m, i (i)}
        {@const isBad = bad.has(modKey(m.text))}
        <div class="wmod" class:bad={isBad}>
          <span class="grow">{m.text}</span>
          <button class="sm" class:on={isBad} aria-pressed={isBad} title={isBad ? 'Marked bad: flagged on every waystone, any value. Click to unmark.' : 'Mark this mod bad for your build'} onclick={() => toggleBad(m.text)}>{isBad ? 'Bad' : 'OK'}</button>
        </div>
      {/each}
    </div>
  {/if}

  {#if hit}
    <div class="price-box panel">
      <div class="row">
        <div class="grow">
          <div class="row wrap label-row"><div class="label muted grow">poe.ninja price{#if it.stack && it.stack > 1} · each{/if}</div>{#if !compact}<CurrencySelect small />{/if}</div>
          <div class="price display">{show(hit.item.value)}</div>
          <div class="faint">{alt(hit.item.value, rates, mode)}{#if it.stack && it.stack > 1} · stack of {it.stack} = <b class="gold">{show(hit.item.value * it.stack)}</b>{/if}</div>
          {#if hit.category === 'Currency'}<CurrencyPairs item={hit.item} />{/if}
        </div>
        <Spark values={hit.item.spark} width={96} height={36} />
      </div>
      <div class="stats">
        <div><span class="muted">24 h</span> <b class:up={(hit.change24 ?? 0) > 0} class:down={(hit.change24 ?? 0) < 0}>{pct(hit.change24)}</b></div>
        <div><span class="muted">7 d</span> <b class:up={(hit.item.change ?? 0) > 0} class:down={(hit.item.change ?? 0) < 0}>{pct(hit.item.change)}</b></div>
        {#if hit.item.volume != null}<div><span class="muted">Volume</span> <b>{show(hit.item.volume)}</b></div>{/if}
        {#if hit.item.listings != null}<div><span class="muted">Listed</span> <b>{hit.item.listings}</b></div>{/if}
      </div>
      {#if fc}
        <div class="fc fc-{fc.dir}" title="Trend line through the last {fc.basis === 'hourly' ? '48 hours' : '7 days'}, extended 24 h. Not advice.">
          {fc.dir === 'up' ? '▲ Likely rising' : fc.dir === 'down' ? '▼ Likely falling' : '● Holding steady'}
          <span class="muted">· trend {pct(fc.pct24)} next 24 h · confidence {Math.round(fc.confidence * 100)}%</span>
        </div>
      {/if}
      {#if result.ninja.length > 1}
        <div class="variants muted">Other variants: {#each result.ninja.slice(1, 4) as v (v.key)}<span class="chip">{v.item.variant ?? v.category} {show(v.item.value)}</span>{/each}</div>
      {/if}
      <div class="row actions">
        <button class="sm" onclick={() => toggleWatch(hit.key)}>{watched ? '★ Watching' : '☆ Watch'}</button>
        <button class="sm" onclick={() => (alertOpen = !alertOpen)}>🔔 Alert</button>
      </div>
      {#if alertOpen}
        <div class="row alert-form fade-in">
          <select bind:value={alertRule}>
            <option value="below">Price below (ex)</option>
            <option value="above">Price above (ex)</option>
            <option value="rise">Rises by % in 24 h</option>
            <option value="drop">Drops by % in 24 h</option>
          </select>
          <input type="number" step="any" bind:value={alertValue} style="width:90px" />
          <button class="sm primary" onclick={addAlert}>Add</button>
        </div>
      {:else if alertAdded}
        <p class="muted alert-form fade-in">Alert added. It works without Watch; manage it on Price Alerts.</p>
      {/if}
    </div>
  {/if}

  {#if spec}
    <div class="panel filters">
      <div class="row"><h3 class="grow">Trade search</h3>
        <select class="sm-select" bind:value={spec.status} title="Which listings to search">
          <option value="available">Instant buyout + in person</option>
          <option value="securable">Instant buyout only</option>
          <option value="online">In person (online)</option>
          <option value="any">Any</option>
        </select>
      </div>
      <div class="flt">
        {#if spec.pdps_min != null}
          <label class="f"><input type="checkbox" bind:checked={spec.use_pdps} /> <span class="grow">Physical DPS</span> <span class="muted">min</span><input type="number" bind:value={spec.pdps_min} title={spec.pdps_min == null ? '' : String(spec.pdps_min)} /></label>
        {/if}
        {#if spec.edps_min != null}
          <label class="f"><input type="checkbox" bind:checked={spec.use_edps} /> <span class="grow">Elemental DPS</span> <span class="muted">min</span><input type="number" bind:value={spec.edps_min} title={spec.edps_min == null ? '' : String(spec.edps_min)} /></label>
        {/if}
        {#if spec.ilvl_min != null}
          <label class="f"><input type="checkbox" bind:checked={spec.use_ilvl} /> <span class="grow">Item level</span> <span class="muted">min</span><input type="number" bind:value={spec.ilvl_min} title={spec.ilvl_min == null ? '' : String(spec.ilvl_min)} /></label>
        {/if}
        {#if spec.sockets_min != null}
          <label class="f"><input type="checkbox" bind:checked={spec.use_sockets} /> <span class="grow">Sockets</span> <span class="muted">min</span><input type="number" bind:value={spec.sockets_min} title={String(spec.sockets_min)} /></label>
        {/if}
        {#if spec.base && spec.category}
          <label class="f"><input type="checkbox" bind:checked={spec.use_base} /> <span class="grow">Only base <b>{spec.base}</b></span></label>
        {/if}
        {#if it.corrupted}
          <label class="f"><input type="checkbox" bind:checked={() => !!spec!.corrupted, (v) => (spec!.corrupted = v || null)} /> <span class="grow">Only <b>Corrupted</b> items</span></label>
        {/if}
        {#each spec.states ?? [] as s (s[0])}
          <label class="f"><input type="checkbox" bind:checked={s[1]} /> <span class="grow">Only <b>{stateLabel[s[0]] ?? s[0]}</b> items</span></label>
        {/each}
        {#each spec.stats as s, i (i)}
          <label class="f mod-f" class:off={!s.enabled}>
            <input type="checkbox" bind:checked={s.enabled} />
            <span class="grow">{s.text}</span>
            {#if (s.kinds?.length ?? 0) > 1}<select class="kind" value={s.kind} onchange={(e) => setKind(s, e.currentTarget.value)} aria-label="Mod type" title="Search this roll as another mod type. Explicit also finds fractured, desecrated and crafted ones.">{#each s.kinds ?? [] as [k] (k)}<option value={k}>{kindLabel[k]}</option>{/each}</select>{:else if s.kind !== 'explicit' && kindLabel[s.kind]}<span class="kind">{kindLabel[s.kind]}</span>{/if}
            {@render rollBar(rollOf.get(s.text))}
            {#if s.min != null}<span class="muted mm">min</span><input class="lo" type="number" step="any" bind:value={s.min} title={s.min == null ? '' : String(s.min)} aria-label="Minimum" /><span class="muted">{compact ? '–' : 'max'}</span><input type="number" step="any" placeholder={compact ? 'max' : '—'} bind:value={s.max} title={s.max == null ? '' : String(s.max)} aria-label="Maximum" />{/if}
          </label>
        {/each}
        {#each spec.unmatched as u (u)}<div class="f off faint" title="No trade filter matches this line">{u}</div>{/each}
      </div>
      <div class="row"><button class="primary sm" onclick={search} disabled={searching}>{searching ? 'Searching…' : 'Search again'}</button>
        {#if hasSpecial}<button class="sm" onclick={allNormal} disabled={searching} title="Same rolls on any item: fractured, desecrated and crafted count as plain explicit, and it need not be corrupted, sanctified, mirrored...">Search as normal item</button>{/if}</div>
    </div>
  {/if}

  {#if tradeError}<div class="error panel pad">{tradeError}</div>{/if}

  {#if trade}
    <div class="panel trade">
      <div class="row wrap">
        <div class="grow">
          <div class="label muted">{#if hit}With these rolls · {/if}{trade.total} listed · {tradeDesc ? 'most expensive first' : `cheapest ${Math.min(5, listingDiv.length)}`}</div>
          <div class="price display">{estimate != null ? `≈ ${show(estimate)}` : tradeDesc && trade.listings.length ? show(listingDiv[0]) : 'No listings'}</div>
          {#if estimate != null}<div class="faint">{alt(estimate, rates, mode)}</div>{/if}
        </div>
        {#if compact || !hit}<CurrencySelect small />{/if}
        {#if spec}
          <select class="sm-select" bind:value={spec.sort_desc} onchange={search} disabled={searching} aria-label="Listing order" title="Listing order">
            <option value={false}>Cheapest first</option><option value={true}>Most expensive first</option>
          </select>
        {/if}
        <button class="sm" onclick={() => api.openUrl(trade!.url)}>Open on trade ↗</button>
        <button class="sm" onclick={saveSearch} disabled={saved}>{saved ? 'Saved' : 'Save search'}</button>
      </div>
      <div class="listings" class:scroll={trade.listings.length > 10}>
        {#each trade.listings as l, i (i)}
          {@const d = listingDiv[i]}
          <!-- Hover or focus a listing: its mods against this item, in a panel that stays clear of the pointer. -->
          <button type="button" class="lrow" class:peeked={peek?.i === i || pinned.includes(i)} aria-pressed={pinned.includes(i)}
            onmouseenter={(e) => l.mods?.length && !pinned.includes(i) && peekAt(i, e)} onmouseleave={() => (peek = null)}
            onfocus={(e) => peekAt(i, e)} onblur={() => (peek = null)} onclick={() => pin(i)} title="Click to pin it beside the price check (pin several to compare)">
            <b class="gold">{num(l.amount)} {l.currency}</b>
            {#if d != null && unitOf(d, mode, rates) !== l.currency}<span class="faint" data-tip={alt(d, rates, mode)}>({show(d)})</span>{/if}
            <span class="grow"></span>
            <span class="faint">{l.account ?? ''}</span>
            <span class="muted">{ago(l.indexed)}</span>
          </button>
        {/each}
        {#if trade.rest?.length}<button class="sm more" onclick={more} disabled={loadingMore}>{loadingMore ? 'Loading…' : `Show 10 more (${trade.rest.length} left)`}</button>{/if}
      </div>
      {#if peek && trade.listings[peek.i]?.mods?.length}
        {@const l = trade.listings[peek.i]}
        <div class="peek panel" style={peek.style} role="tooltip">
          <div class="row"><b class="gold grow">{num(l.amount)} {l.currency}</b><span class="faint">{l.account ?? ''}</span></div>
          <div class="faint">This listing's mods · ▲▼ against the item you checked · click to pin</div>
          {@render vsList(l)}
        </div>
      {/if}
    </div>
  {/if}

  {#if slot && !it.unidentified}
    <div class="panel cmp">
      {#if isMine}
        <div class="row"><span class="grow up">✓ This is your {slotName(slot)}</span><button class="sm" onclick={forgetMine}>Forget</button></div>
      {:else if against}
        {@const better = diffs.filter((d) => d.delta > 0).length}
        {@const worse = diffs.filter((d) => d.delta < 0).length}
        <div class="row">
          <span class="grow"><b>vs your {slotName(slot)}</b> <span class="faint">{against.name}</span></span>
          {#if mine.length > 1}{#each mine as _, i (i)}<button class="sm" class:on={mineIdx === i} onclick={() => (mineIdx = i)}>Ring {i + 1}</button>{/each}{/if}
        </div>
        <div class="faint">▲ {better} more · ▼ {worse} less <span class="muted">(stat by stat; you judge what matters)</span></div>
        {#each diffs.slice(0, 8) as d (d.label)}
          <div class="drow"><span class="grow">{d.label}</span><span class="muted">{fmt(d.next)} vs {fmt(d.mine)}</span><b class={d.delta > 0 ? 'up' : 'down'}>{d.delta > 0 ? '+' : ''}{fmt(d.delta)}</b></div>
        {/each}
        {#if diffs.length > 8}<div class="faint">+{diffs.length - 8} smaller differences</div>{/if}
        <div class="row"><button class="sm" onclick={markMine}>Use this as mine{mine.length > 1 ? ` (replaces Ring ${Math.min(mineIdx, mine.length - 1) + 1})` : ''}</button></div>
      {:else}
        <div class="row"><span class="grow muted">Wearing this? Mark it, and other items for this slot are compared with it.</span><button class="sm" onclick={markMine}>This is mine</button></div>
      {/if}
    </div>
  {/if}

  {#if !compact && it.mods.length}
    <div class="panel mods">
      {#each it.mods as m, i (i)}
        <div class="mod"><span class="grow">{m.text}</span>{@render rollBar(rollOf.get(m.text))}{#if m.tier}<span class="chip" title={m.affix ?? ''}>T{m.tier}</span>{/if}{#if kindLabel[m.kind] && m.kind !== 'explicit'}<span class="faint">{kindLabel[m.kind]}</span>{/if}</div>
      {/each}
    </div>
  {/if}
</div>
{#if pinned.length && trade}
  <aside class="side fade-in" aria-label="Pinned listings compared with your item" bind:this={sideEl}>
    <div class="row side-head"><b class="grow">Pinned ({pinned.length})</b><span class="faint">▲▼ vs your item</span>
      {#if pinned.length > 1}<button class="ghost sm" onclick={() => (pinned = [])}>Clear all</button>{/if}</div>
    {#each pinned as i (i)}
      {@const l = trade.listings[i]}
      {#if l}
        <section class="pcard panel">
          <div class="row"><b class="gold grow">{num(l.amount)} {l.currency}</b><span class="faint acct">{l.account ?? ''}</span>
            <button class="ghost sm icon" aria-label="Unpin this listing" title="Unpin" onclick={() => unpin(i)}>✕</button></div>
          <div class="row wrap">
            {#if l.instant}<button class="primary sm" onclick={() => trade && api.openUrl(trade.url)} title="Opens this search on pathofexile.com: click Travel to hideout on this listing there ({l.account ?? 'seller'}, {num(l.amount)} {l.currency})">Travel on trade site ↗</button>{/if}
            {#if l.whisper}<button class="sm" class:ghost={l.instant} onclick={() => copyWhisper(l)} title="Copies the seller whisper to paste in game chat">Copy whisper</button>{/if}
          </div>
          {#if l.id && act[l.id]}
            {@const a = act[l.id]}
            <div class={a.ok ? 'note up' : 'note error'}>{a.text}</div>
          {/if}
          {@render vsList(l)}
        </section>
      {/if}
    {/each}
  </aside>
{/if}
</div>
</div>

{#snippet vsList(l: Listing)}
  {@const vs = modsVs((l.mods ?? []).map((m) => m.text), it)}
  {#each vs.rows as r, k (k)}
    {@const kind = l.mods![k].kind}
    <div class="drow"><span class="grow">{#if kindLabel[kind] && kind !== 'explicit'}<span class="kind">{kindLabel[kind]}</span>{/if}{r.text}</span>
      {#if r.theirs}<span class="faint">yours lacks</span>{:else if r.delta != null && Math.abs(r.delta) > 1e-9}<b class={r.delta > 0 ? 'up' : 'down'}>{r.delta > 0 ? '▲ +' : '▼ '}{fmt(r.delta)}</b>{:else if r.delta != null}<span class="muted">same</span>{/if}
    </div>
  {/each}
  {#each vs.missing as m (m)}<div class="drow down"><span class="grow">✗ {m}</span><span class="faint">only yours</span></div>{/each}
{/snippet}

{#snippet rollBar(r: ReturnType<typeof roll> | undefined)}
  {#if r}
    <span class="roll {r.out ?? ''}" title={`Roll ${r.text}${r.out === 'above' ? ': above its normal range (corrupted)' : r.out === 'below' ? ': below its normal range (corrupted)' : ''}`}>
      {#if r.out === 'above'}▲ max+{:else if r.out === 'below'}▼ min−{:else}<span class="bar"><span style="width: {Math.round(r.pct * 100)}%"></span></span>{Math.round(r.pct * 100)}%{/if}
    </span>
  {/if}
{/snippet}

<style>
  .roll { flex: none; display: inline-flex; align-items: center; gap: 4px; font-size: 11px; color: var(--muted); white-space: nowrap; }
  .roll.above { color: var(--up); font-weight: 600; }
  .roll.below { color: var(--down); font-weight: 600; }
  .bar { width: 36px; height: 5px; border-radius: 3px; background: #2a2016; overflow: hidden; display: inline-block; }
  .bar span { display: block; height: 100%; background: var(--gold2); }
  .cmp { display: flex; flex-direction: column; gap: 4px; font-size: 13px; }
  .cmp .on { border-color: var(--gold); color: var(--gold2); }
  .drow { display: flex; gap: 8px; align-items: center; }
  .drow b { min-width: 48px; text-align: right; }
  .up { color: var(--up); } .down { color: var(--down); }
  .way { display: flex; flex-direction: column; gap: 4px; border-color: #2f5a36; }
  .way.danger { border-color: #7a2a1e; }
  .verdict { font-weight: 700; color: var(--up); margin-bottom: 4px; }
  .way.danger .verdict { color: var(--down); }
  .wmod { display: flex; align-items: center; gap: 8px; font-size: 13px; color: #b9b2ff; }
  .wmod.bad { color: var(--down); }
  .wmod button { min-width: 48px; }
  .wmod button.on { border-color: var(--down); color: var(--down); }
  .pv { display: flex; flex-direction: column; gap: 10px; }
  .head { display: flex; gap: 10px; align-items: flex-start; }
  .name { font: 700 18px Cinzel, serif; }
  .base { font-size: 14px; opacity: 0.85; }
  .meta { font-size: 12px; margin-top: 4px; display: flex; gap: 6px; align-items: center; flex-wrap: wrap; }
  .corrupt { color: var(--down); border-color: #6b2a20; }
  .big-icon { width: 52px; height: 52px; object-fit: contain; }
  .panel { padding: 12px; }
  .pad { padding: 10px 12px; }
  .label { font-size: 12px; }
  .label-row .label { flex: 1 0 auto; } /* the picker wraps under it rather than covering it */
  .price { font-size: 26px; color: var(--gold2); line-height: 1.2; }
  .gold { color: var(--gold2); }
  .stats { display: flex; gap: 16px; margin-top: 10px; font-size: 13px; flex-wrap: wrap; }
  .fc { margin-top: 10px; font-size: 13px; padding: 6px 10px; border-radius: 6px; background: #1a130c; border: 1px solid var(--line); }
  .fc-up { color: var(--up); } .fc-down { color: var(--down); } .fc-flat { color: var(--currency); }
  .variants { margin-top: 8px; font-size: 12px; display: flex; gap: 6px; flex-wrap: wrap; align-items: center; }
  .actions { margin-top: 10px; }
  .alert-form { margin-top: 8px; }
  .filters h3 { margin: 0; }
  .sm-select { height: 28px; font-size: 12px; }
  .flt { display: flex; flex-direction: column; gap: 2px; margin: 10px 0; }
  .f { display: flex; align-items: center; flex-wrap: wrap; gap: 4px 8px; padding: 4px 6px; border-radius: 6px; font-size: 13px; cursor: pointer; }
  /* The mod text keeps at least ~140px: below that the roll bar and min/max boxes wrap under it. */
  .f > .grow { flex: 1 1 140px; min-width: 0; }
  .f:hover { background: var(--hover); }
  .f.off { opacity: 0.55; }
  /* Each box grows with its number (never cut off) between 5 and 12 characters; hover shows the full value. */
  .f input[type='number'] { field-sizing: content; width: auto; min-width: 5ch; max-width: 12ch; height: 26px; padding: 0 6px; flex: none; appearance: textfield; }
  .f input[type='number']::-webkit-inner-spin-button, .f input[type='number']::-webkit-outer-spin-button { appearance: none; margin: 0; }
  /* The popup is narrow: no min/max words, so the mod text keeps its width. */
  .compact .f .mm { display: none; }
  .compact .f { gap: 6px; }
  .kind { font-size: 10px; text-transform: uppercase; color: var(--muted); margin-right: 6px; letter-spacing: 0.05em; }
  .mod-f .kind { font-size: 11px; margin-right: 0; flex: none; }
  select.kind { height: 26px; width: auto; padding: 0 6px; }
  /* The mod text has the first line to itself; type, roll and min/max sit under it. */
  .mod-f { gap: 6px; padding: 9px 6px; border-top: 1px solid var(--line); border-radius: 0; }
  .mod-f > .grow { flex: 1 1 calc(100% - 32px); }
  .mod-f > .grow + :not(.mm) { margin-left: 29px; }
  .mod-f > .mm, .compact .mod-f > .lo { margin-left: auto; }
  .trade > .row > .grow { flex: 1 1 200px; }
  .listings { margin-top: 8px; display: flex; flex-direction: column; }
  .lrow { display: flex; gap: 8px; align-items: center; padding: 5px 2px; border-top: 1px solid #241a10; font-size: 13px; border-radius: 4px; }
  button.lrow { flex-wrap: wrap; row-gap: 2px; height: auto; width: 100%; background: none; border: 0; border-top: 1px solid #241a10; border-radius: 0; text-align: left; font: inherit; font-size: 13px; color: inherit; cursor: default; }
  button.lrow:disabled { opacity: 1; }
  .lrow.peeked { background: var(--hover); }
  /* Side by side when there is room for both; under the listings when the price check is narrow. */
  .pv-host { container-type: inline-size; }
  .pv-wrap { display: grid; grid-template-columns: minmax(0, 1fr); gap: 10px; align-items: start; }
  .pv-wrap.pinned { grid-template-columns: minmax(0, 1fr) min(360px, 45%); }
  .side { position: sticky; top: 0; max-height: calc(100vh - 70px); overflow: auto; display: flex; flex-direction: column; gap: 8px; font-size: 13px; }
  .side-head { flex-wrap: wrap; color: var(--text); }
  .pcard { display: flex; flex-direction: column; gap: 4px; color: #b9b2ff; padding: 10px; }
  .pcard .acct { min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .pcard .note { font-size: 12px; display: flex; flex-wrap: wrap; gap: 6px; align-items: center; }
  @container (max-width: 720px) {
    .pv-wrap.pinned { grid-template-columns: minmax(0, 1fr); }
    .side { position: static; max-height: none; }
  }
  .listings.scroll { max-height: 360px; overflow-y: auto; }
  .more { margin-top: 6px; align-self: center; }
  .peek { position: fixed; z-index: 50; overflow: auto; display: flex; flex-direction: column; gap: 4px; font-size: 13px; color: #b9b2ff; box-shadow: 0 12px 32px #000a; background: var(--bg); }
  .peek .drow b { min-width: 56px; }
  .mods { display: flex; flex-direction: column; gap: 4px; font-size: 13px; color: #b9b2ff; }
  .mod { display: flex; gap: 8px; align-items: center; }
  .compact .price { font-size: 24px; }
</style>
