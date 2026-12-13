<script lang="ts">
  import { api, on, win } from './lib/api';
  import type { Whisper } from './lib/types';

  // Buy whispers from the game's log, newest first. The window hides itself a minute after the last one.
  type Row = Whisper & { at: number };
  let rows = $state<Row[]>([]);
  let timer: ReturnType<typeof setTimeout> | undefined;

  const hideSoon = () => { clearTimeout(timer); timer = setTimeout(close, 60_000); };
  function close() { rows = []; api.hideWhisper(); }
  function dismiss(i: number) { rows.splice(i, 1); if (!rows.length) close(); }
  // The window is as tall as its whispers (up to 3).
  let box: HTMLDivElement;
  $effect(() => {
    const ro = new ResizeObserver(async () => {
      const w = await win();
      if (!w || !box) return;
      const { LogicalSize } = await import('@tauri-apps/api/dpi');
      await w.setSize(new LogicalSize(380, Math.ceil(box.scrollHeight) + 2));
    });
    ro.observe(box);
    return () => ro.disconnect();
  });
  const drag = async (e: MouseEvent) => { if (e.button === 0) (await win())?.startDragging(); };

  $effect(() => {
    // Preview: one sample whisper.
    if (!('__TAURI_INTERNALS__' in window)) rows = [{ from: 'Buyer_1', item: 'Surefooted Sigil Jade Amulet', price: '3 divine', league: 'Conquerors of Wraeclast', tab: 'SALE', left: 2, top: 12, note: 'still there?', at: Date.now() }];
    const off = on<Whisper>('whisper', (w) => { rows = [{ ...w, at: Date.now() }, ...rows].slice(0, 3); hideSoon(); });
    return () => { off.then((f) => f()); clearTimeout(timer); };
  });
</script>

<div class="wh" bind:this={box}>
  <header onmousedown={drag} role="toolbar" tabindex="-1">
    <img src="/icon.svg" alt="" width="16" height="16" />
    <span class="display grow">Buyer whisper</span>
    <button class="ghost sm icon" aria-label="Close" onmousedown={(e) => e.stopPropagation()} onclick={close}>✕</button>
  </header>
  {#each rows as r, i (r.at)}
    <div class="row">
      <div class="grow">
        <div><b class="gold">{r.from}</b> wants <b>{r.item}</b></div>
        <div class="muted">for <b class="price">{r.price}</b>{#if r.tab}{' · '}tab <b>{r.tab}</b> (left {r.left}, top {r.top}){/if}</div>
        {#if r.note}<div class="faint">“{r.note}”</div>{/if}
      </div>
      <button class="ghost sm icon" aria-label="Dismiss this whisper" onclick={() => dismiss(i)}>✕</button>
    </div>
  {/each}
</div>

<style>
  .wh { display: flex; flex-direction: column; background: var(--bg, #120d08); border: 1px solid var(--gold, #8a6a3a); border-radius: 8px; overflow: hidden; }
  header { display: flex; align-items: center; gap: 8px; padding: 4px 6px 4px 10px; border-bottom: 1px solid var(--line); cursor: move; user-select: none; }
  .row { display: flex; gap: 8px; align-items: flex-start; padding: 8px 10px; font-size: 13px; border-bottom: 1px solid #241a10; }
  .gold, .price { color: var(--gold2); }
</style>
