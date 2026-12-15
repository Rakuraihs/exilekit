<script lang="ts">
  import Tooltip from './components/Tooltip.svelte';
  import PriceView from './components/PriceView.svelte';
  import { api, on, win } from './lib/api';
  import { app } from './lib/store.svelte';
  import type { PriceResult, Settings } from './lib/types';

  let result = $state<PriceResult | null>(null);
  let error = $state('');
  let loading = $state(false);
  /** A pinned copy ("pin-N" window): shows one fixed result and ignores new price checks. */
  const pinned = location.hash === '#/popup/pin';

  $effect(() => {
    api.settings().then((s) => (app.settings = s));
    api.economy().then((v) => (app.econ = v)).catch(() => {});
    const offs = [on<Settings>('settings-changed', (s) => (app.settings = s))];
    if (pinned) {
      api.pinnedResult().then((r) => (result = r));
      return () => offs.forEach((p) => p.then((f) => f()));
    }
    offs.push(
      on('price-start', () => { loading = true; error = ''; }),
      on<{ Ok?: PriceResult; Err?: string } | PriceResult>('price-result', (r) => {
        loading = false;
        // Rust Result<T, String> serialises as { Ok } / { Err }.
        if ('Err' in r && r.Err) { error = r.Err; result = null; }
        else result = ('Ok' in r ? r.Ok : r) as PriceResult;
      }),
    );
    if (!('__TAURI_INTERNALS__' in window)) api.recent().then((r) => (result = r[0]));
    return () => offs.forEach((p) => p.then((f) => f()));
  });

  const close = async () => (pinned ? (await win())?.close() : api.hidePopup());
  const pin = () => result && api.pinPopup($state.snapshot(result) as PriceResult);
  const drag = async (e: MouseEvent) => { if (e.button === 0) (await win())?.startDragging(); };

  /** A pinned listing opens a compare panel beside the price check: the window grows by its width (towards
   *  the side with room on this monitor) and shrinks back where it was when the panel closes, unless it was moved
   *  since (dragged, or shown again at the cursor by the next price check). */
  const SIDE = 370;
  let widened: { x: number; at: number } | null = null;
  async function side(open: boolean) {
    const w = await win();
    if (!w || open === !!widened) return;
    const { currentMonitor, LogicalSize, PhysicalPosition } = await import('@tauri-apps/api/window');
    const k = await w.scaleFactor(), size = (await w.innerSize()).toLogical(k), pos = await w.outerPosition();
    if (open) {
      const m = await currentMonitor(), grow = Math.round(SIDE * k);
      const right = m ? m.position.x + m.size.width : Infinity;
      const shift = pos.x + Math.round((size.width + SIDE) * k) > right;
      const at = shift ? Math.max(m?.position.x ?? 0, pos.x - grow) : pos.x;
      widened = { x: pos.x, at };
      await w.setSize(new LogicalSize(size.width + SIDE, size.height));
      if (shift) await w.setPosition(new PhysicalPosition(at, pos.y));
    } else {
      const { x, at } = widened!;
      widened = null;
      await w.setSize(new LogicalSize(Math.max(320, size.width - SIDE), size.height));
      if (pos.x === at && x !== at) await w.setPosition(new PhysicalPosition(x, pos.y));
    }
  }
</script>

<Tooltip />

<svelte:window onkeydown={(e) => e.key === 'Escape' && close()} />

<div class="pop">
  <header onmousedown={drag} role="toolbar" tabindex="-1">
    <img src="/icon.svg" alt="" width="18" height="18" />
    <span class="display grow">{pinned ? 'Pinned' : 'Price check'}</span>
    {#if pinned}
      <button class="ghost sm icon pin on" title="Unpin: close this pinned copy" aria-label="Unpin (close this pinned copy)" aria-pressed="true"
        onmousedown={(e) => e.stopPropagation()} onclick={close}>📌</button>
    {:else}
      <button class="ghost sm icon" title="Pin: keep this result open in its own window. The next price check opens a new popup."
        aria-label="Pin this result" disabled={!result} onmousedown={(e) => e.stopPropagation()} onclick={pin}>📌</button>
    {/if}
    <button class="ghost sm icon" aria-label="Close (Esc)" onmousedown={(e) => e.stopPropagation()} onclick={close}>✕</button>
  </header>
  <div class="body">
    {#if loading && !result}
      <div class="skeleton" style="height: 28px; width: 60%"></div>
      <div class="skeleton" style="height: 90px"></div>
      <div class="skeleton" style="height: 160px"></div>
    {:else if error}
      <p class="error">{error}</p>
    {:else if result}
      {#if loading}<div class="refresh muted">Checking…</div>{/if}
      <PriceView {result} compact onpin={side} />
    {:else}
      <p class="muted">Hover an item in game and press <kbd>{app.settings?.hotkeys.price_check || 'Ctrl+E'}</kbd>.</p>
    {/if}
  </div>
</div>

<style>
  .pop { height: 100vh; display: flex; flex-direction: column; border: 1px solid var(--line2); border-radius: 10px; overflow: hidden; background: var(--bg); }
  header { height: 38px; display: flex; align-items: center; gap: 8px; padding: 0 6px 0 12px; background: linear-gradient(#1f170e, #140e08); border-bottom: 1px solid var(--line); cursor: move; user-select: none; color: var(--gold2); }
  .pin.on { background: #2a1f12; border-color: var(--gold); }
  .body { flex: 1; overflow: auto; padding: 12px; display: flex; flex-direction: column; gap: 10px; }
  .refresh { font-size: 12px; }
</style>
