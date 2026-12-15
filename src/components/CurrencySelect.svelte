<script lang="ts">
  import { UNITS } from '../lib/format';
  import { saveSettings, unit } from '../lib/store.svelte';

  let { id, small = false }: { id?: string; small?: boolean } = $props();
</script>

<!-- One setting for every screen: picking here changes prices everywhere. -->
<select {id} class:small value={unit()} aria-label="Show prices in" title="Show prices in" onchange={(e) => saveSettings({ currency_display: e.currentTarget.value })}>
  {#each UNITS as u (u.id)}<option value={u.id}>{u.label}</option>{/each}
</select>

<style>
  select { max-width: 100%; }
  .small { height: 28px; font-size: 12px; }
</style>
