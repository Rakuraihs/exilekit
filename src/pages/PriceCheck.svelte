<script lang="ts">
  import PriceView from '../components/PriceView.svelte';
  import { api } from '../lib/api';
  import { app } from '../lib/store.svelte';
  import type { PriceResult } from '../lib/types';

  let text = $state('');
  let result = $state<PriceResult | null>(null);
  let error = $state('');
  let busy = $state(false);
  let recent = $state<PriceResult[]>([]);

  $effect(() => { api.recent().then((r) => { recent = r; result ??= r[0] ?? null; }); });

  async function check(t = text) {
    if (!t.trim()) return;
    busy = true;
    error = '';
    try {
      result = await api.priceText(t);
      recent = await api.recent();
    } catch (e) {
      error = String(e);
    } finally {
      busy = false;
    }
  }

  async function fromClipboard() {
    try {
      text = await navigator.clipboard.readText();
      await check(text);
    } catch {
      error = 'Could not read the clipboard. Paste the item text into the box instead.';
    }
  }
</script>

<div class="page fade-in">
  <div class="row wrap"><h1 class="grow">Price Checker</h1><span class="muted">In game: hover an item, press <kbd>{app.settings?.hotkeys.price_check || 'Ctrl+E'}</kbd></span></div>
  <div class="layout">
    <div class="left">
      <div class="panel box">
        <h3>Check copied item</h3>
        <p class="muted">Copy an item in game (Ctrl+C or Ctrl+Alt+C), then paste it here or use the clipboard button.</p>
        <textarea rows="8" bind:value={text} placeholder="Item Class: …&#10;Rarity: …"></textarea>
        <div class="row">
          <button class="primary" onclick={() => check()} disabled={busy}>{busy ? 'Checking…' : 'Check price'}</button>
          <button onclick={fromClipboard} disabled={busy}>From clipboard</button>
        </div>
        {#if error}<p class="error">{error}</p>{/if}
      </div>
      <div class="panel box">
        <h3>Recent</h3>
        {#each recent as r, i (i)}
          <button class="ghost line" class:active={r === result} onclick={() => (result = r)}>
            <span class="grow rarity-{r.item.rarity} name">{r.item.name}</span><span class="faint">{new Date(r.checked_at * 1000).toLocaleTimeString([], { hour: '2-digit', minute: '2-digit' })}</span>
          </button>
        {:else}<p class="muted">Nothing checked yet.</p>{/each}
      </div>
    </div>
    <div class="right">
      {#if result}<PriceView {result} />{:else}<div class="empty panel">Your price checks show up here.</div>{/if}
    </div>
  </div>
</div>

<style>
  .page { height: 100%; }
  .layout { display: grid; grid-template-columns: 340px minmax(0, 1fr); gap: 14px; min-height: 0; flex: 1; }
  .left { display: flex; flex-direction: column; gap: 12px; min-height: 0; }
  .right { overflow: auto; min-height: 0; padding-right: 4px; }
  /* Narrow window: one column that scrolls, the result above the paste box. */
  @media (max-width: 860px) { .layout { grid-template-columns: minmax(0, 1fr); overflow: auto; } .layout > * { min-height: auto; } .right { order: -1; overflow: visible; } }

  .box p { margin: 0; font-size: 13px; }
  .line { width: 100%; justify-content: flex-start; height: 32px; font-size: 13px; }
  .line.active { background: var(--hover); border-color: var(--line2); }
  .name { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; text-align: left; }
</style>
