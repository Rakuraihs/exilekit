<script lang="ts">
  import { price } from '../lib/format';
  import type { Rates } from '../lib/types';
  let { times, values, rates, height = 180 }: { times: number[]; values: (number | null)[]; rates: Rates; height?: number } = $props();
  let w = $state(500);
  let hover = $state<number | null>(null);
  const pad = 8;
  const data = $derived(times.map((t, i) => [t, values[i]] as const).filter((p): p is readonly [number, number] => p[1] != null));
  const scale = $derived.by(() => {
    if (data.length < 2) return null;
    const t0 = data[0][0], t1 = data[data.length - 1][0];
    const ys = data.map((d) => d[1]);
    const lo = Math.min(...ys), hi = Math.max(...ys), span = hi - lo || hi || 1;
    const x = (t: number) => pad + ((t - t0) / (t1 - t0 || 1)) * (w - pad * 2);
    const y = (v: number) => height - pad - ((v - lo) / span) * (height - pad * 2);
    return { x, y, lo, hi };
  });
  const path = $derived(scale ? data.map(([t, v], i) => `${i ? 'L' : 'M'}${scale.x(t).toFixed(1)},${scale.y(v).toFixed(1)}`).join('') : '');
  function move(e: MouseEvent) {
    if (!scale) return;
    const r = (e.currentTarget as SVGElement).getBoundingClientRect();
    const px = e.clientX - r.left;
    let best = 0;
    data.forEach((d, i) => { if (Math.abs(scale.x(d[0]) - px) < Math.abs(scale.x(data[best][0]) - px)) best = i; });
    hover = best;
  }
</script>

<div class="chart" bind:clientWidth={w}>
  {#if scale}
    <svg width={w} {height} onmousemove={move} onmouseleave={() => (hover = null)} role="img" aria-label="Price history">
      <defs><linearGradient id="fill" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#c9a45c" stop-opacity=".35" /><stop offset="1" stop-color="#c9a45c" stop-opacity="0" /></linearGradient></defs>
      <path d="{path}L{scale.x(data[data.length - 1][0])},{height}L{scale.x(data[0][0])},{height}Z" fill="url(#fill)" />
      <path d={path} fill="none" stroke="var(--gold2)" stroke-width="2" stroke-linejoin="round" />
      {#if hover != null}
        {@const d = data[hover]}
        <line x1={scale.x(d[0])} x2={scale.x(d[0])} y1="0" y2={height} stroke="var(--line2)" />
        <circle cx={scale.x(d[0])} cy={scale.y(d[1])} r="4" fill="var(--gold2)" />
      {/if}
    </svg>
    <div class="legend muted">
      {#if hover != null}
        {new Date(data[hover][0] * 1000).toLocaleString([], { weekday: 'short', hour: '2-digit', minute: '2-digit' })} · <b class="val">{price(data[hover][1], rates)}</b>
      {:else}
        Low {price(scale.lo, rates)} · High {price(scale.hi, rates)} · {Math.round((data[data.length - 1][0] - data[0][0]) / 3600)} h of history
      {/if}
    </div>
  {:else}
    <div class="empty" style:height="{height}px">History builds up hourly after the first data run. Check back soon.</div>
  {/if}
</div>

<style>
  .chart { width: 100%; }
  svg { display: block; cursor: crosshair; }
  .legend { font-size: 12px; margin-top: 6px; }
  .val { color: var(--gold2); }
</style>
