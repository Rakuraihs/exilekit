<script lang="ts">
  import { api, on, win } from './lib/api';
  import { stageAt, stageDiff } from './lib/format';
  import { app } from './lib/store.svelte';
  import type { LevelInfo, Settings } from './lib/types';

  // Leveling helper overlay: your guide stage's gems, and what changes at the next stage once it's close.
  let info = $state<LevelInfo | null>(null);
  let timer: ReturnType<typeof setTimeout> | undefined;
  const guide = $derived(info?.guides.find((g) => g.key === app.settings?.level_guide) ?? info?.guides[0] ?? null);
  const lvl = $derived(info?.level?.[1] ?? 1);
  const at = $derived(guide ? stageAt(guide, lvl) : { cur: null, next: null });
  const soon = $derived(at.cur && at.next && lvl >= at.next.from - 5 ? stageDiff(at.cur, at.next) : null);

  // true: a level-up opened it (hide after 15 s); false: the hotkey did (stays); null: already open, just refresh.
  async function load(auto: boolean | null) {
    info = await api.leveling();
    if (auto !== null) clearTimeout(timer);
    if (auto) timer = setTimeout(close, 15_000);
  }
  function close() { clearTimeout(timer); api.hideLevel(); }

  let box: HTMLDivElement;
  $effect(() => {
    const ro = new ResizeObserver(async () => {
      const w = await win();
      if (!w || !box) return;
      const { LogicalSize } = await import('@tauri-apps/api/dpi');
      await w.setSize(new LogicalSize(360, Math.ceil(box.scrollHeight) + 2));
    });
    ro.observe(box);
    return () => ro.disconnect();
  });
  const drag = async (e: MouseEvent) => { if (e.button === 0) (await win())?.startDragging(); };

  $effect(() => {
    api.settings().then((s) => (app.settings = s));
    load(false);
    const offs = [on<boolean | null>('level-show', (auto) => load(auto)), on<Settings>('settings-changed', (s) => (app.settings = s))];
    return () => { offs.forEach((o) => o.then((f) => f())); clearTimeout(timer); };
  });
</script>

<div class="lv" bind:this={box}>
  <header onmousedown={drag} role="toolbar" tabindex="-1">
    <img src="/icon.svg" alt="" width="16" height="16" />
    <span class="display grow">Level {info?.level?.[1] ?? '?'}{#if at.cur}{' · '}{at.cur.label}{/if}</span>
    {#if info?.level}<span class="faint">{info.level[0]}</span>{/if}
    <button class="ghost sm icon" aria-label="Close" onmousedown={(e) => e.stopPropagation()} onclick={close}>✕</button>
  </header>
  {#if !guide}
    <div class="row muted">No build file found. Export a guide to the game (Build Planner Export on the guide page), then press the hotkey again.</div>
  {:else}
    {#if soon && at.next}
      <div class="row next">
        <b class="gold">At level {at.next.from}: {at.next.label}</b>
        {#each soon.added as s}<div><span class="up">+ {s.gem}</span>{#if s.supports.length}{' '}<span class="faint">with {s.supports.join(', ')}</span>{/if}</div>{/each}
        {#each soon.changed as c}<div>{c.gem}:{#if c.add.length}{' '}<span class="up">+ {c.add.join(', ')}</span>{/if}{#if c.drop.length}{' '}<span class="down">− {c.drop.join(', ')}</span>{/if}</div>{/each}
        {#if soon.dropped.length}<div class="down">− {soon.dropped.join(', ')}</div>{/if}
      </div>
    {/if}
    {#if at.cur}
      {#each at.cur.skills as s}
        <div class="row sk"><b>{s.gem}</b>{#if s.supports.length}<span class="muted">{s.supports.join(' · ')}</span>{/if}</div>
      {/each}
    {/if}
    <div class="row faint">{guide.title}</div>
  {/if}
</div>

<style>
  .lv { display: flex; flex-direction: column; background: var(--bg, #120d08); border: 1px solid var(--gold, #8a6a3a); border-radius: 8px; overflow: hidden; font-size: 13px; }
  header { display: flex; align-items: center; gap: 8px; padding: 4px 6px 4px 10px; border-bottom: 1px solid var(--line); cursor: move; user-select: none; }
  .row { display: flex; flex-direction: column; align-items: flex-start; gap: 2px; padding: 6px 10px; border-bottom: 1px solid #241a10; text-align: left; }
  .sk { flex-direction: row; flex-wrap: wrap; gap: 2px 8px; align-items: baseline; }
  .next { background: color-mix(in srgb, var(--gold, #8a6a3a) 10%, transparent); }
  .gold { color: var(--gold2); }
  .up { color: var(--up); } .down { color: var(--down); }
</style>
