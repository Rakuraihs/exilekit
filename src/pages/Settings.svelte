<script lang="ts">
  import HotkeyInput from '../components/HotkeyInput.svelte';
  import { api, autoScale } from '../lib/api';
  import { app, saveSettings } from '../lib/store.svelte';
  import type { ActionInfo, UpdateInfo } from '../lib/types';

  let tab = $state<'shortcuts' | 'general' | 'about'>('shortcuts');
  let actions = $state<ActionInfo[]>([]);
  let info = $state<{ version: string; changelog: string } | null>(null);
  let autostart = $state(false);
  api.autostart().then((v) => (autostart = v)).catch(() => {});
  async function toggleAutostart(e: Event & { currentTarget: HTMLInputElement }) {
    const on = e.currentTarget.checked;
    try { await api.setAutostart(on); autostart = on; } catch (err) { e.currentTarget.checked = autostart; alert(String(err)); }
  }
  let whisperLog = $state('');
  api.whisperLog().then((p) => (whisperLog = p)).catch(() => {});
  let update = $state<UpdateInfo | null>(null);
  let updateError = $state('');
  let checking = $state(false);

  const refresh = async () => (actions = await api.actions());
  $effect(() => { refresh(); api.appInfo().then((i) => (info = i)); });

  const screens = $derived([...new Set(actions.map((a) => a.screen))]);
  const s = $derived(app.settings!);

  async function setKey(id: string, v: string) {
    await saveSettings({ hotkeys: { ...s.hotkeys, [id]: v } });
    await refresh();
  }
  async function resetAll() {
    await saveSettings({ hotkeys: Object.fromEntries(actions.map((a) => [a.id, a.default])) });
    await refresh();
  }
  let installing = $state(false);
  async function installUpdate() {
    installing = true;
    updateError = '';
    try { await api.installUpdate(); } catch (e) { updateError = String(e); installing = false; }
  }
  async function checkUpdate() {
    checking = true;
    updateError = '';
    try { update = await api.checkUpdate(); } catch (e) { updateError = String(e); } finally { checking = false; }
  }

  /** Tiny markdown for the bundled changelog: headings, bullets, paragraphs. Text is escaped first. */
  function md(src: string) {
    const esc = (t: string) => t.replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;');
    const inline = (t: string) => esc(t).replace(/\[([^\]]+)\]\([^)]+\)/g, '$1').replace(/\*\*([^*]+)\*\*/g, '<b>$1</b>');
    let html = '', inList = false;
    for (const line of src.split('\n')) {
      const li = /^\s*-\s+(.*)/.exec(line);
      if (li) { if (!inList) { html += '<ul>'; inList = true; } html += `<li>${inline(li[1])}</li>`; continue; }
      if (/^\s{2,}\S/.test(line) && inList) { html = html.replace(/<\/li>$/, ` ${inline(line.trim())}</li>`); continue; }
      if (inList) { html += '</ul>'; inList = false; }
      const h = /^(#{1,3})\s+(.*)/.exec(line);
      if (h) html += `<h${h[1].length + 2}>${inline(h[2])}</h${h[1].length + 2}>`;
      else if (line.trim()) html += `<p>${inline(line)}</p>`;
    }
    return html + (inList ? '</ul>' : '');
  }
</script>

<div class="page fade-in">
  <h1>Settings</h1>
  <div class="tabs">
    <button class:on={tab === 'shortcuts'} onclick={() => (tab = 'shortcuts')}>Shortcuts</button>
    <button class:on={tab === 'general'} onclick={() => (tab = 'general')}>General</button>
    <button class:on={tab === 'about'} onclick={() => (tab = 'about')}>About &amp; patch notes</button>
  </div>

  {#if tab === 'shortcuts'}
    <div class="panel box">
      <div class="row"><p class="muted grow">Every hotkey, grouped by the screen it opens. Click a key to change it: press the new combination, Backspace clears, Esc cancels. Hotkeys work only while Path of Exile 2 or ExileKit has focus{#if !s.hotkeys_only_in_game} (off: they work everywhere){/if}.</p><button class="sm" onclick={resetAll}>Reset all to defaults</button></div>
      {#each screens as screen (screen)}
        <h3 class="screen">{screen}</h3>
        {#each actions.filter((a) => a.screen === screen) as a (a.id)}
          <div class="hk-row">
            <span class="grow">{a.label}</span>
            {#if a.error}<span class="error small">{a.error}</span>{/if}
            <span class="faint small">default {a.default || 'none'}</span>
            <HotkeyInput value={a.current} onchange={(v) => setKey(a.id, v)} />
            <button class="ghost sm" disabled={a.current === a.default} onclick={() => setKey(a.id, a.default)}>Reset</button>
          </div>
        {/each}
      {/each}
      <h3 class="screen">Sent to the game</h3>
      <div class="hk-row"><span class="grow">Copy the hovered item (advanced copy), once per price-check or trade-link press</span><kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>C</kbd></div>
    </div>
  {:else if tab === 'general'}
    <div class="panel box form">
      <div class="field"><label for="set-league">League</label>
        <div class="stack">
          <select id="set-league" value={s.league} onchange={(e) => saveSettings({ league: e.currentTarget.value })}>
            {#each app.econ?.leagues.length ? app.econ.leagues : [{ id: s.league, name: s.league }] as l (l.id)}<option value={l.id}>{l.name}</option>{/each}
          </select>
          <p class="muted small">Each league has its own economy: Hardcore prices differ from softcore. This one choice sets the prices for the price check, Economy, Market Movers, Price Alerts and the loot filter tiers, and the league the trade site searches. ExileKit can't see which league your character is in (that needs your GGG login), so pick it here or at the top of the window. Changing it reloads prices and rebuilds your filters.</p>
        </div>
      </div>
      <div class="field"><label for="set-trade">Trade search listings</label>
        <select id="set-trade" value={s.trade_status} onchange={(e) => saveSettings({ trade_status: e.currentTarget.value })}>
          <option value="available">Instant buyout + in person</option><option value="securable">Instant buyout only</option>
          <option value="online">In person (online)</option><option value="onlineleague">In person (online in league)</option><option value="any">Any</option>
        </select>
      </div>
      <div class="field"><label for="set-modmin">Mod filter minimum</label>
        <div class="row"><input id="set-modmin" type="range" min="50" max="100" step="5" value={s.stat_min_pct} onchange={(e) => saveSettings({ stat_min_pct: +e.currentTarget.value })} /><b>{s.stat_min_pct}%</b><span class="muted small">of your item's roll</span></div>
      </div>
      <div class="field"><label for="set-prices">Prices shown in</label>
        <select id="set-prices" value={s.currency_display} onchange={(e) => saveSettings({ currency_display: e.currentTarget.value })}>
          <option value="adaptive">Adaptive (ex under 1 div, div above)</option><option value="exalted">Always Exalted</option><option value="divine">Always Divine</option>
        </select>
      </div>
      <div class="field"><label for="set-scale">Text size</label>
        <div class="stack">
          <select id="set-scale" value={String(s.ui_scale)} onchange={(e) => saveSettings({ ui_scale: +e.currentTarget.value })}>
            <option value="0">Auto for this screen ({Math.round(autoScale() * 100)}%)</option>
            {#each [0.9, 1, 1.1, 1.25, 1.4, 1.5, 1.75] as z (z)}<option value={String(z)}>{Math.round(z * 100)}%</option>{/each}
            {#if s.ui_scale && ![0.9, 1, 1.1, 1.25, 1.4, 1.5, 1.75].includes(s.ui_scale)}<option value={String(s.ui_scale)}>{Math.round(s.ui_scale * 100)}%</option>{/if}
          </select>
          <span class="muted small">Ctrl + / Ctrl − / Ctrl 0 also work anywhere in the window.</span>
        </div>
      </div>
      <div class="field"><label for="set-popup">Price popup position</label>
        <div class="row">
          <select id="set-popup" value={s.popup_mode} onchange={(e) => saveSettings({ popup_mode: e.currentTarget.value as 'cursor' | 'fixed' })}>
            <option value="cursor">Next to the mouse</option><option value="fixed">Where I last dragged it</option>
          </select>
          <button class="sm" disabled={!s.popup_pos} onclick={() => saveSettings({ popup_pos: null })}>Reset position</button>
        </div>
      </div>
      <label class="check"><input type="checkbox" checked={s.hotkeys_only_in_game} onchange={(e) => saveSettings({ hotkeys_only_in_game: e.currentTarget.checked })} /> Hotkeys only while the game or ExileKit is focused</label>
      <label class="check"><input type="checkbox" checked={s.restore_clipboard} onchange={(e) => saveSettings({ restore_clipboard: e.currentTarget.checked })} /> Restore my clipboard after a price check</label>
      <label class="check" title="Off: the price check copies with Ctrl+C. On: Ctrl+Alt+C, which adds roll ranges (the % bars) and mod tiers, but the game then pins the item's tooltip open until you close it"><input type="checkbox" checked={s.advanced_copy} onchange={(e) => saveSettings({ advanced_copy: e.currentTarget.checked })} /> Advanced copy: show roll ranges and mod tiers (the game pins the item's tooltip open)</label>
      <label class="check"><input type="checkbox" checked={autostart} onchange={toggleAutostart} /> Start ExileKit with Windows (in the tray, no window)</label>
      <label class="check"><input type="checkbox" checked={s.close_to_tray} onchange={(e) => saveSettings({ close_to_tray: e.currentTarget.checked })} /> Closing the window keeps ExileKit in the tray</label>
      <label class="check"><input type="checkbox" checked={s.whisper_alerts} onchange={(e) => saveSettings({ whisper_alerts: e.currentTarget.checked })} /> Trade whisper alerts: a small window and a sound when someone whispers to buy from you</label>
      {#if s.whisper_alerts}<p class="faint hint">{whisperLog ? `Reading ${whisperLog} (read only; ExileKit never types in game). Drag the window where you want it.` : "Path of Exile 2's log (logs\\Client.txt) wasn't found in a Steam library or the standalone folder."}</p>{/if}
    </div>
  {:else}
    <div class="panel box">
      <div class="row">
        <div class="grow"><h2>ExileKit {info?.version ?? ''}</h2><p class="muted">Free and open source (MIT). Prices from poe.ninja (hourly) and the official trade site. Not affiliated with or endorsed by Grinding Gear Games.</p></div>
        <button onclick={checkUpdate} disabled={checking}>{checking ? 'Checking…' : 'Check for updates'}</button>
        <button onclick={() => api.openUrl('https://github.com/Rakuraihs/exilekit')}>GitHub ↗</button>
      </div>
      {#if update}
        <div class="update" class:new={update.newer}>
          {#if update.newer}<b>Version {update.latest} is available.</b>
            <button class="primary sm" onclick={installUpdate} disabled={installing}>{installing ? 'Installing…' : 'Update now'}</button>
            <button class="sm" onclick={() => api.openUrl(update!.url)}>Release notes ↗</button>{:else}You have the latest version ({update.current}).{/if}
        </div>
      {/if}
      {#if updateError}<p class="error">{updateError}</p>{/if}
      <div class="notes">{@html md(info?.changelog ?? '')}</div>
    </div>
  {/if}
</div>

<style>
  .page { height: 100%; overflow: auto; }
  .tabs { display: flex; gap: 6px; }
  .tabs .on { border-color: var(--gold); color: var(--gold2); background: #2a1f12; }

  .screen { margin-top: 12px; }
  .hk-row { display: flex; align-items: center; gap: 12px; padding: 6px 8px; border-radius: 6px; font-size: 13px; }
  .hk-row:hover { background: var(--hover); }
  .small { font-size: 12px; }
  /* The form uses the window's width: names on the left, controls fill the rest. */
  .form { gap: 14px; }
  .field { display: grid; grid-template-columns: minmax(160px, 240px) 1fr; align-items: center; gap: 12px; }
  .field > label { color: var(--muted); }
  /* Every control in a field column has the same width, so the column reads as one line. */
  .field select, .field .stack, .field > .row { width: 100%; }
  .field .row select { flex: 1; }
  .stack { display: flex; flex-direction: column; gap: var(--space-2); }
  .field > label { align-self: start; padding-top: 9px; }
  .update { padding: 10px 12px; border-radius: 8px; border: 1px solid var(--line); background: #1a130c; display: flex; gap: 10px; align-items: center; }
  .update.new { border-color: var(--gold); }
  .notes :global(h3) { font: 700 16px Cinzel, serif; color: var(--gold2); margin: 18px 0 6px; }
  .notes :global(h4) { font: 700 14px Cinzel, serif; color: var(--gold2); margin: 16px 0 4px; }
  .notes :global(h5) { color: var(--gold); margin: 10px 0 4px; font-size: 13px; }
  .notes :global(li) { margin: 4px 0; line-height: 1.45; }
  .notes :global(p) { color: var(--muted); }
  p { margin: 0; }
</style>
