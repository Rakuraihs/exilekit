<script lang="ts">
  let { values, width = 80, height = 24 }: { values: (number | null)[]; width?: number; height?: number } = $props();
  const pts = $derived.by(() => {
    const v = values.map((x, i) => [i, x] as const).filter((p): p is readonly [number, number] => p[1] != null);
    if (v.length < 2) return { d: '', up: true };
    const ys = v.map((p) => p[1]);
    const lo = Math.min(...ys), hi = Math.max(...ys), span = hi - lo || 1;
    const n = Math.max(values.length - 1, 1);
    const d = v.map(([i, y], k) => `${k ? 'L' : 'M'}${((i / n) * (width - 2) + 1).toFixed(1)},${(height - 2 - ((y - lo) / span) * (height - 4)).toFixed(1)}`).join('');
    return { d, up: ys[ys.length - 1] >= ys[0] };
  });
</script>

<svg {width} {height} viewBox="0 0 {width} {height}" aria-hidden="true">
  {#if pts.d}
    <path d={pts.d} fill="none" stroke={pts.up ? 'var(--up)' : 'var(--down)'} stroke-width="1.6" stroke-linejoin="round" stroke-linecap="round" />
  {:else}
    <line x1="1" x2={width - 1} y1={height / 2} y2={height / 2} stroke="var(--faint)" stroke-dasharray="2 3" />
  {/if}
</svg>
