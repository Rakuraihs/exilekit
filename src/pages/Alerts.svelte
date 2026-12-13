<script lang="ts">
  import { pct, price } from '../lib/format';
  import { app, lookup, rates, saveSettings } from '../lib/store.svelte';
  import type { Alert } from '../lib/types';

  const list = $derived(app.settings?.alerts ?? []);
  const rule: Record<Alert['rule'], string> = { above: 'Price above', below: 'Price below', rise: 'Rises by', drop: 'Drops by' };
  const set = (a: Alert, patch: Partial<Alert>) => saveSettings({ alerts: list.map((x) => (x.id === a.id ? { ...x, ...patch } : x)) });
  const remove = (a: Alert) => saveSettings({ alerts: list.filter((x) => x.id !== a.id) });
</script>

<div class="page fade-in">
  <h1>Price Alerts</h1>
  <p class="muted">ExileKit checks prices every 10 minutes (data updates hourly) and shows a Windows notification when a rule matches, at most once every 6 hours per alert. Add alerts from Economy or a price check.</p>
  <div class="panel">
    <table>
      <thead><tr><th>On</th><th>Item</th><th>Rule</th><th class="num">Now</th><th class="num">24 h</th><th>Last fired</th><th></th></tr></thead>
      <tbody>
        {#each list as a (a.id)}
          {@const hit = lookup(a.key)}
          <tr>
            <td><input type="checkbox" checked={a.enabled} onchange={(e) => set(a, { enabled: e.currentTarget.checked })} /></td>
            <td>{a.name}</td>
            <td>
              <div class="row">
                <select value={a.rule} onchange={(e) => set(a, { rule: e.currentTarget.value as Alert['rule'] })}>
                  {#each Object.entries(rule) as [k, v] (k)}<option value={k}>{v}</option>{/each}
                </select>
                <input type="number" step="any" value={a.value} style="width: 90px" onchange={(e) => set(a, { value: +e.currentTarget.value, last_fired: null })} />
                <span class="muted">{a.rule === 'above' || a.rule === 'below' ? 'ex' : '%'}</span>
              </div>
            </td>
            <td class="num gold">{hit ? price(hit.item.value, rates()) : '—'}</td>
            <td class="num">{pct(app.econ?.change24[a.key])}</td>
            <td class="muted">{a.last_fired ? new Date(a.last_fired * 1000).toLocaleString() : 'never'}</td>
            <td><button class="ghost sm" onclick={() => remove(a)}>Delete</button></td>
          </tr>
        {:else}
          <tr><td colspan="7" class="empty">No alerts yet. Open an item in Economy and add one.</td></tr>
        {/each}
      </tbody>
    </table>
  </div>
</div>

<style>
  .page { padding: 22px 26px; display: flex; flex-direction: column; gap: 14px; }
  p { margin: 0; font-size: 13px; }
  .gold { color: var(--gold2); }
  select, input { height: 28px; }
</style>
