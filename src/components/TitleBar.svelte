<script lang="ts">
  import { win } from '../lib/api';
  import { app, loadEcon, saveSettings } from '../lib/store.svelte';
  import { ago } from '../lib/format';
  const act = async (f: 'minimize' | 'toggleMaximize' | 'close') => (await win())?.[f]();
</script>

<header data-tauri-drag-region>
  <div class="brand" data-tauri-drag-region>
    <img src="/icon.svg" alt="" width="22" height="22" />
    <span class="display">ExileKit</span>
  </div>
  <div class="mid" data-tauri-drag-region>
    {#if app.settings}
      <select aria-label="League" value={app.settings.league} onchange={(e) => saveSettings({ league: e.currentTarget.value })}>
        {#each app.econ?.leagues.length ? app.econ.leagues : [{ id: app.settings.league, name: app.settings.league }] as l (l.id)}
          <option value={l.id}>{l.name}</option>
        {/each}
      </select>
    {/if}
    {#if app.econ}
      <span class="chip" title="1 Divine Orb in Exalted Orbs">1 div = {app.econ.snapshot.rates.exalted.toFixed(1)} ex</span>
    {/if}
    <button class="ghost sm" onclick={() => loadEcon(true)} disabled={app.econLoading} title="Reload prices">
      {app.econLoading ? 'Updating…' : app.econ ? `Prices ${ago(app.econ.snapshot.updatedAt)}` : 'Load prices'}
    </button>
    <span class="dot" class:on={app.hotkeysOn} title={app.hotkeysOn ? 'Hotkeys active' : 'Hotkeys wait for the game window'}></span>
  </div>
  <div class="win">
    <button class="ghost icon" aria-label="Minimise" onclick={() => act('minimize')}>&#8212;</button>
    <button class="ghost icon" aria-label="Maximise" onclick={() => act('toggleMaximize')}>&#9633;</button>
    <button class="ghost icon close" aria-label="Close to tray" onclick={() => act('close')}>&#10005;</button>
  </div>
</header>

<style>
  header { height: 44px; display: flex; align-items: center; gap: 12px; padding: 0 6px 0 14px; border-bottom: 1px solid var(--line); background: linear-gradient(#1a130c, #120d08); user-select: none; }
  .brand { display: flex; align-items: center; gap: 8px; width: 196px; font-size: 16px; color: var(--gold2); }
  .mid { flex: 1; min-width: 0; display: flex; align-items: center; gap: 10px; height: 100%; white-space: nowrap; }
  select { height: 28px; min-width: 120px; max-width: 260px; flex: 0 1 auto; text-overflow: ellipsis; }
  .win { display: flex; }
  .win button { height: 32px; width: 40px; border-radius: 6px; }
  .close:hover { background: #7a2318; border-color: #7a2318; }
  .dot { width: 8px; height: 8px; border-radius: 50%; background: var(--faint); }
  .dot.on { background: var(--up); box-shadow: 0 0 8px var(--up); }
</style>
