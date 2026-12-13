<script lang="ts">
  import Sidebar from './components/Sidebar.svelte';
  import TitleBar from './components/TitleBar.svelte';
  import Tooltip from './components/Tooltip.svelte';
  import { autoScale, setZoom } from './lib/api';
  import { app, init, saveSettings } from './lib/store.svelte';
  import Alerts from './pages/Alerts.svelte';
  import Dashboard from './pages/Dashboard.svelte';
  import Economy from './pages/Economy.svelte';
  import Leveling from './pages/Leveling.svelte';
  import LootFilter from './pages/LootFilter.svelte';
  import Movers from './pages/Movers.svelte';
  import PriceCheck from './pages/PriceCheck.svelte';
  import Settings from './pages/Settings.svelte';
  import TradeLinks from './pages/TradeLinks.svelte';

  const pages = { dashboard: Dashboard, price: PriceCheck, economy: Economy, movers: Movers, trade: TradeLinks, alerts: Alerts, filter: LootFilter, leveling: Leveling, settings: Settings };
  $effect(() => { init(); });
  const Page = $derived(pages[app.page]);
  const scale = $derived(app.settings?.ui_scale || autoScale());
  $effect(() => { setZoom(scale); });
  /** Ctrl + / Ctrl - / Ctrl 0: text size, like a browser. */
  function zoomKeys(e: KeyboardEvent) {
    if (!e.ctrlKey || e.altKey || !app.settings) return;
    const step = { '=': 0.05, '+': 0.05, '-': -0.05, '0': 0 }[e.key];
    if (step === undefined) return;
    e.preventDefault();
    saveSettings({ ui_scale: step ? Math.round(Math.min(1.75, Math.max(0.8, scale + step)) * 100) / 100 : 0 });
  }
</script>

<svelte:window onkeydown={zoomKeys} />
<Tooltip />
<div class="shell">
  <TitleBar />
  <div class="body">
    <Sidebar />
    <main>
      {#if app.settings}
        {#key app.page}<Page />{/key}
      {:else}
        <div class="empty">Loading…</div>
      {/if}
    </main>
  </div>
</div>

<style>
  .shell { height: 100%; display: flex; flex-direction: column; }
  .body { flex: 1; display: flex; min-height: 0; }
  main { flex: 1; min-width: 0; overflow: auto; }
</style>
