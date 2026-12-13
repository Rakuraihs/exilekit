<script lang="ts">
  import { api } from '../lib/api';
  import { app, saveSettings, uid } from '../lib/store.svelte';
  import type { PriceResult, SavedSearch } from '../lib/types';

  let name = $state('');
  let url = $state('');
  let editing = $state<string | null>(null);
  let error = $state('');
  let recent = $state<PriceResult[]>([]);
  $effect(() => { api.recent().then((r) => (recent = r.filter((x) => x.trade))); });

  const list = $derived(app.settings?.saved_searches ?? []);

  async function save() {
    error = '';
    if (!/^https:\/\/(www\.)?pathofexile\.com\/trade2\//.test(url.trim())) return void (error = 'Paste a pathofexile.com/trade2 link.');
    const item: SavedSearch = { id: editing ?? uid(), name: name.trim() || 'Saved search', url: url.trim() };
    await saveSettings({ saved_searches: editing ? list.map((s) => (s.id === editing ? item : s)) : [...list, item] });
    name = url = '';
    editing = null;
  }
  function edit(s: SavedSearch) { editing = s.id; name = s.name; url = s.url; }
  const remove = (id: string) => saveSettings({ saved_searches: list.filter((s) => s.id !== id) });
  function move(i: number, d: number) {
    const l = [...list];
    const [x] = l.splice(i, 1);
    l.splice(Math.max(0, Math.min(l.length, i + d)), 0, x);
    saveSettings({ saved_searches: l });
  }
</script>

<div class="page fade-in">
  <div class="row"><h1 class="grow">Trade Links</h1><span class="muted">Hover an item in game and press <kbd>{app.settings?.hotkeys.trade_link || 'not set'}</kbd> to open it on the trade site.</span></div>
  <div class="cols">
    <section class="panel box">
      <h2>Saved searches</h2>
      <div class="form">
        <input type="text" placeholder="Name, e.g. Cheap +3 maces" bind:value={name} />
        <input type="text" placeholder="https://www.pathofexile.com/trade2/search/poe2/…" bind:value={url} />
        <div class="row"><button class="primary sm" onclick={save}>{editing ? 'Save changes' : 'Add search'}</button>{#if editing}<button class="sm" onclick={() => { editing = null; name = url = ''; }}>Cancel</button>{/if}</div>
        {#if error}<p class="error">{error}</p>{/if}
      </div>
      {#each list as s, i (s.id)}
        <div class="line">
          <button class="ghost grow open" onclick={() => api.openUrl(s.url)} title={s.url}><b>{s.name}</b> <span class="faint">↗</span></button>
          <button class="ghost sm icon" aria-label="Move up" onclick={() => move(i, -1)}>↑</button>
          <button class="ghost sm icon" aria-label="Move down" onclick={() => move(i, 1)}>↓</button>
          <button class="ghost sm" onclick={() => edit(s)}>Edit</button>
          <button class="ghost sm" onclick={() => remove(s.id)}>Delete</button>
        </div>
      {:else}<p class="muted">No saved searches yet. Add a trade link above, or press “Save search” after a price check.</p>{/each}
    </section>
    <section class="panel box">
      <h2>From recent price checks</h2>
      {#each recent as r, i (i)}
        <div class="line">
          <span class="grow rarity-{r.item.rarity}">{r.item.name} <span class="faint">{r.item.base !== r.item.name ? r.item.base : ''}</span></span>
          <span class="muted">{r.trade?.total} listed</span>
          <button class="sm" onclick={() => api.openUrl(r.trade!.url)}>Open ↗</button>
        </div>
      {:else}<p class="muted">Price-checked rares and other trade-searched items appear here.</p>{/each}
    </section>
  </div>
</div>

<style>
  .page { padding: 22px 26px; display: flex; flex-direction: column; gap: 14px; }
  .cols { display: grid; grid-template-columns: 1fr 1fr; gap: 12px; }
  .box { padding: 16px; display: flex; flex-direction: column; gap: 6px; }
  .form { display: flex; flex-direction: column; gap: 8px; margin: 8px 0 12px; }
  .line { display: flex; align-items: center; gap: 6px; padding: 4px 0; border-bottom: 1px solid #241a10; font-size: 13px; }
  .open { justify-content: flex-start; }
  p { margin: 0; font-size: 13px; }
</style>
