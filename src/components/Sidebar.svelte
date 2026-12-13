<script lang="ts">
  import { app, type Page } from '../lib/store.svelte';
  const items: { id: Page; label: string; icon: string; hotkey?: string }[] = [
    { id: 'dashboard', label: 'Dashboard', icon: 'M3 3h7v7H3zM14 3h7v7h-7zM3 14h7v7H3zM14 14h7v7h-7z' },
    { id: 'price', label: 'Price Checker', icon: 'M11 4a7 7 0 1 0 4.2 12.6L20 21.4 21.4 20l-4.8-4.8A7 7 0 0 0 11 4zm0 2a5 5 0 1 1 0 10 5 5 0 0 1 0-10z', hotkey: 'price_check' },
    { id: 'economy', label: 'Economy', icon: 'M4 19h16v2H4zM6 10h3v7H6zm5-4h3v11h-3zm5 6h3v5h-3z', hotkey: 'economy' },
    { id: 'movers', label: 'Market Movers', icon: 'M3 17l6-6 4 4 7-7v5h2V4h-9v2h5l-5 5-4-4-8 8z', hotkey: 'movers' },
    { id: 'trade', label: 'Trade Links', icon: 'M10.6 13.4a1 1 0 0 1 0-1.4l3-3a3 3 0 1 1 4.2 4.2l-2 2-1.4-1.4 2-2a1 1 0 1 0-1.4-1.4l-3 3a1 1 0 0 1-1.4 0zm2.8-2.8a1 1 0 0 1 0 1.4l-3 3a3 3 0 1 1-4.2-4.2l2-2 1.4 1.4-2 2a1 1 0 1 0 1.4 1.4l3-3a1 1 0 0 1 1.4 0z', hotkey: 'trade_link' },
    { id: 'alerts', label: 'Price Alerts', icon: 'M12 22a2.5 2.5 0 0 0 2.5-2.5h-5A2.5 2.5 0 0 0 12 22zm7-6V11a7 7 0 0 0-5.5-6.8V3h-3v1.2A7 7 0 0 0 5 11v5l-2 2v1h18v-1z' },
    { id: 'filter', label: 'Loot Filter', icon: 'M3 4h18l-7 8.5V19l-4 2v-8.5z' },
    { id: 'leveling', label: 'Leveling', icon: 'M12 3l4 5h-3v5h-2V8H8zM5 15h14v2H5zm0 4h14v2H5z', hotkey: 'leveling' },
    { id: 'settings', label: 'Settings', icon: 'M19.4 13a7.6 7.6 0 0 0 0-2l2.1-1.6-2-3.4-2.5 1a7.4 7.4 0 0 0-1.7-1L15 3h-4l-.4 2.6a7.4 7.4 0 0 0-1.7 1l-2.5-1-2 3.4L6.6 11a7.6 7.6 0 0 0 0 2l-2.1 1.6 2 3.4 2.5-1a7.4 7.4 0 0 0 1.7 1L11 21h4l.4-2.6a7.4 7.4 0 0 0 1.7-1l2.5 1 2-3.4zM13 15.5a3.5 3.5 0 1 1 0-7 3.5 3.5 0 0 1 0 7z' },
  ];
  /** Icons only on narrow windows, unless the user picked open/closed with the toggle (remembered). */
  let width = $state(1240);
  let pick = $state(localStorage.getItem('nav'));
  const collapsed = $derived(pick ? pick === 'closed' : width < 1100);
  const toggle = () => { pick = collapsed ? 'open' : 'closed'; localStorage.setItem('nav', pick); };
</script>

<svelte:window bind:innerWidth={width} />

<nav class:collapsed>
  <button class="item toggle" onclick={toggle} title={collapsed ? 'Show menu names' : 'Icons only'} aria-label={collapsed ? 'Expand menu' : 'Collapse menu'} aria-expanded={!collapsed}>
    <svg viewBox="0 0 24 24" width="18" height="18" aria-hidden="true"><path d={collapsed ? 'M9 6l6 6-6 6-1.4-1.4L12.2 12 7.6 7.4z' : 'M15 6l1.4 1.4L11.8 12l4.6 4.6L15 18l-6-6z'} fill="currentColor" /></svg>
    {#if !collapsed}<span class="grow label muted">Collapse</span>{/if}
  </button>
  {#each items as it (it.id)}
    {@const key = it.hotkey ? app.settings?.hotkeys[it.hotkey] : ''}
    <button class="item" class:active={app.page === it.id} onclick={() => (app.page = it.id)} title={key ? `${it.label} (${key})` : it.label} aria-label={it.label}>
      <svg viewBox="0 0 24 24" width="18" height="18" aria-hidden="true"><path d={it.icon} fill="currentColor" /></svg>
      {#if !collapsed}<span class="grow label">{it.label}</span>{/if}
    </button>
  {/each}
  <div class="foot muted" class:hide={collapsed}>Not affiliated with Grinding Gear Games.<br />Prices: poe.ninja · trade site</div>
</nav>

<style>
  nav { width: 220px; flex: none; transition: width 0.18s var(--ease); padding: 12px 10px; border-right: 1px solid var(--line); display: flex; flex-direction: column; gap: 2px; background: #110c07; }
  .item { height: 40px; width: 100%; background: transparent; border: 1px solid transparent; justify-content: flex-start; gap: 10px; color: var(--muted); font-weight: 500; }
  .item:hover { background: var(--hover); color: var(--text); border-color: transparent; }
  .item.active { background: linear-gradient(90deg, #3a2a14, #20170d); color: var(--gold2); border-color: var(--line2); box-shadow: inset 3px 0 0 var(--gold); }
  .label { text-align: left; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .foot { margin-top: auto; font-size: 11px; line-height: 1.5; padding: 8px; }
  .foot.hide { visibility: hidden; }
  .collapsed { width: 62px; }
  .collapsed .item { justify-content: center; padding: 0; }
  .toggle { height: 30px; margin-bottom: 6px; }
</style>
