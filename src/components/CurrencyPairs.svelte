<script lang="ts">
  import { neighbours, num, pct, type Pair } from '../lib/format';
  import { app, category } from '../lib/store.svelte';
  import type { EconItem } from '../lib/types';

  /** A currency priced in its nearest pricier and cheaper traded currency, each with how that rate moved. */
  let { item }: { item: EconItem } = $props();
  const n = $derived(neighbours(item, category('Currency')?.items ?? [], app.econ?.change24 ?? {}));
  const cls = (v: number | null) => (v == null ? 'muted' : v >= 0 ? 'up' : 'down');
</script>

{#snippet line(p: Pair, dir: string)}
  <div class="pair" title="{dir} traded currency. Change is of this rate, not of the Divine price.">
    <span>1 {item.name} = <b class="gold">{num(p.rate, 3)}</b> {p.other.name}</span>
    <span class={cls(p.ch24)}>{pct(p.ch24)} 24 h</span>
    <span class={cls(p.ch7)}>{pct(p.ch7)} 7 d</span>
  </div>
{/snippet}

{#if n.up || n.down}
  <div class="pairs">
    {#if n.up}{@render line(n.up, 'Next pricier')}{/if}
    {#if n.down}{@render line(n.down, 'Next cheaper')}{/if}
  </div>
{/if}

<style>
  .pairs { display: flex; flex-direction: column; gap: 3px; margin-top: 6px; font-size: 12.5px; }
  .pair { display: flex; gap: 10px; flex-wrap: wrap; }
  .pair span:first-child { min-width: 0; }
</style>
