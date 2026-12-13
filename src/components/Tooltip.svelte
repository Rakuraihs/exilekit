<script lang="ts">
  /**
   * One app-wide hover label: anything with a title, or an icon-only button with an aria-label, shows its text
   * at once (the native title tooltip is slow and easy to miss), and so does any text cut short with "…" (item names
   * in narrow lists), so a name that doesn't fit can still be read. Kept inside the window.
   */
  let tip = $state<{ text: string; x: number; y: number } | null>(null);
  let box = $state<HTMLDivElement>();
  let el: Element | null = null;

  /** The hovered element or a near parent whose text is clipped with an ellipsis. */
  function clipped(start: Element): HTMLElement | null {
    for (let n: Element | null = start, i = 0; n && i < 4; n = n.parentElement, i++) {
      if (!(n instanceof HTMLElement) || n.tagName === 'SELECT' || n.tagName === 'INPUT') continue;
      if (n.scrollWidth > n.clientWidth + 1 && getComputedStyle(n).textOverflow === 'ellipsis') return n;
    }
    return null;
  }

  function over(e: PointerEvent) {
    const target = e.target as Element;
    const t = target.closest?.('[title], [data-tip], button.icon[aria-label], nav .item[aria-label]') ?? clipped(target);
    if (t === el) return;
    el = t;
    if (!t) { tip = null; return; }
    const title = t.getAttribute('title');
    if (title) { t.setAttribute('data-tip', title); t.removeAttribute('title'); } // no second, native tooltip
    const text = t.getAttribute('data-tip') || t.getAttribute('aria-label') || t.textContent?.trim();
    if (!text) { tip = null; return; }
    const r = t.getBoundingClientRect();
    const side = t.closest('nav.collapsed'); // folded menu: label to the right of the icon
    tip = side ? { text, x: r.right + 8, y: r.top + r.height / 2 } : { text, x: r.left + r.width / 2, y: r.bottom + 6 };
  }
  // Keep the label inside the window once its size is known.
  $effect(() => {
    if (!tip || !box) return;
    const b = box.getBoundingClientRect();
    box.style.left = `${Math.max(6, Math.min(innerWidth - b.width - 6, el?.closest('nav.collapsed') ? tip.x : tip.x - b.width / 2))}px`;
    box.style.top = `${Math.max(6, Math.min(innerHeight - b.height - 6, el?.closest('nav.collapsed') ? tip.y - b.height / 2 : tip.y))}px`;
  });
</script>

<svelte:window onpointerover={over} onpointerdown={() => (tip = null)} onblur={() => { tip = null; el = null; }} />
{#if tip}<div class="tip" role="tooltip" bind:this={box}>{tip.text}</div>{/if}

<style>
  .tip {
    position: fixed; left: -999px; top: -999px; z-index: 1000; max-width: 320px; padding: 5px 9px; border-radius: 6px;
    background: #1f170e; border: 1px solid var(--line2); color: var(--text); font-size: 12.5px; line-height: 1.35;
    box-shadow: var(--shadow); pointer-events: none; white-space: normal;
  }
</style>
