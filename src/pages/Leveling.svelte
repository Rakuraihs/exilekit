<script lang="ts">
  import { api } from '../lib/api';
  import { stageAt, stageDiff } from '../lib/format';
  import { app, saveSettings } from '../lib/store.svelte';
  import type { LevelInfo } from '../lib/types';

  // Your build-planner guides (the files the game imports), staged by level, with in-game gem names.
  let info = $state<LevelInfo | null>(null);
  let chars = $state<[string, number][]>([]);
  const load = () => api.leveling().then((i) => (info = i));
  $effect(() => { load(); api.levelChars().then((c) => (chars = c)); });
  // Party members level up in the same log: follow one character by name.
  async function pickChar(name: string) { await saveSettings({ level_char: name }); load(); }
  const guide = $derived(info?.guides.find((g) => g.key === app.settings?.level_guide) ?? info?.guides[0] ?? null);
  const lvl = $derived(info?.level?.[1] ?? 1);
  const cur = $derived(guide ? stageAt(guide, lvl).cur : null);
</script>

<div class="page fade-in">
  <div class="head">
    <h1 class="display grow">Leveling</h1>
    {#if chars.length}
      <label class="row">Character
        <select value={app.settings?.level_char ?? ''} onchange={(e) => pickChar(e.currentTarget.value)}>
          <option value="">Whoever levelled last{info?.level ? ` (${info.level[0]})` : ''}</option>
          {#each chars as [n, l]}<option value={n}>{n} · level {l}</option>{/each}
        </select>
      </label>
    {:else if info?.level}<span class="chip">{info.level[0]} · level {info.level[1]}</span>{/if}
  </div>

  {#if !info}
    <div class="panel pad muted">Loading…</div>
  {:else if !info.guides.length}
    <div class="panel pad">
      <b>No build files yet.</b>
      <p class="muted">Open a guide (Mobalytics, maxroll, …) and use its "Build Planner Export" / "Download Build File", then import it in game. ExileKit reads the same files from <code>{info.dir}</code> (read only).</p>
    </div>
  {:else if guide}
    <div class="panel pad row">
      <label class="grow">Guide
        <select value={guide.key} onchange={(e) => saveSettings({ level_guide: e.currentTarget.value })}>
          {#each info.guides as g (g.key)}<option value={g.key}>{g.title} · {g.author}</option>{/each}
        </select>
      </label>
      {#if guide.link}<a href={guide.link} target="_blank" rel="noreferrer">Guide page ↗</a>{/if}
    </div>
    <div class="panel pad row">
      <label class="check"><input type="checkbox" checked={app.settings?.level_overlay} onchange={(e) => saveSettings({ level_overlay: e.currentTarget.checked })} />
        Pop up on level-up (15 s). Hotkey: <b>{app.settings?.hotkeys.leveling || 'none'}</b> (change in Settings).</label>
    </div>

    {#each guide.stages as s, i}
      {@const d = i > 0 ? stageDiff(guide.stages[i - 1], s) : null}
      <div class="panel pad stage" class:now={s === cur}>
        <div class="row"><b class="grow">{s.label}</b>{#if s === cur}<span class="chip">you are here</span>{/if}<span class="faint">{s.passives} passive points</span></div>
        {#if d && (d.added.length || d.changed.length || d.dropped.length)}
          <div class="chg">
            {#each d.added as a}<span class="up">+ {a.gem}</span>{/each}
            {#each d.changed as c}<span>{c.gem}:{#if c.add.length}{' '}<span class="up">+{c.add.join(', +')}</span>{/if}{#if c.drop.length}{' '}<span class="down">−{c.drop.join(', −')}</span>{/if}</span>{/each}
            {#each d.dropped as g}<span class="down">− {g}</span>{/each}
          </div>
        {/if}
        {#each s.skills as k}
          <div class="sk"><b>{k.gem}</b>{#each k.supports as x}<span class="chip">{x}</span>{/each}</div>
        {/each}
      </div>
    {/each}
    <p class="faint">The game's Build Planner already highlights the passive tree; this shows the gems per stage and what changes between them.</p>
  {/if}
</div>

<style>
  .head, .row { display: flex; align-items: center; gap: 8px; }
  .grow select { width: 100%; margin-top: 4px; }
  .head select { margin-left: 8px; }
  .stage { display: flex; flex-direction: column; gap: 6px; }
  .stage.now { border-color: var(--gold); }
  .sk { display: flex; flex-wrap: wrap; align-items: center; gap: 6px; font-size: 13px; }
  .chg { display: flex; flex-wrap: wrap; gap: 4px 12px; font-size: 13px; padding: 6px 8px; border-radius: 6px; background: color-mix(in srgb, var(--gold) 8%, transparent); }
  .up { color: var(--up); } .down { color: var(--down); }
  code { font-size: 12px; }
</style>
