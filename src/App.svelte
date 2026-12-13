<script lang="ts">
  import Sidebar from './components/Sidebar.svelte';
  import TitleBar from './components/TitleBar.svelte';
  import { app, init } from './lib/store.svelte';
  import Alerts from './pages/Alerts.svelte';
  import Dashboard from './pages/Dashboard.svelte';
  import Economy from './pages/Economy.svelte';
  import LootFilter from './pages/LootFilter.svelte';
  import Movers from './pages/Movers.svelte';
  import PriceCheck from './pages/PriceCheck.svelte';
  import Settings from './pages/Settings.svelte';
  import TradeLinks from './pages/TradeLinks.svelte';

  const pages = { dashboard: Dashboard, price: PriceCheck, economy: Economy, movers: Movers, trade: TradeLinks, alerts: Alerts, filter: LootFilter, settings: Settings };
  $effect(() => { init(); });
  const Page = $derived(pages[app.page]);
</script>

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
