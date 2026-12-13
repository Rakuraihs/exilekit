<script lang="ts">
  let { value, onchange }: { value: string; onchange: (v: string) => void } = $props();
  let capturing = $state(false);
  const MODS = ['ControlLeft', 'ControlRight', 'ShiftLeft', 'ShiftRight', 'AltLeft', 'AltRight', 'MetaLeft', 'MetaRight'];

  /** KeyboardEvent -> accelerator string the backend parses ("Ctrl+Shift+E", "Ctrl+CapsLock", "F2"). */
  export function accelerator(e: Pick<KeyboardEvent, 'code' | 'ctrlKey' | 'altKey' | 'shiftKey' | 'metaKey'>): string | null {
    if (MODS.includes(e.code)) return null;
    const key = e.code.replace(/^Key/, '').replace(/^Digit/, '');
    const mods = [e.ctrlKey && 'Ctrl', e.altKey && 'Alt', e.shiftKey && 'Shift', e.metaKey && 'Super'].filter(Boolean);
    return [...mods, key].join('+');
  }

  function keydown(e: KeyboardEvent) {
    if (!capturing) return;
    e.preventDefault();
    e.stopPropagation();
    if (e.code === 'Escape') return void (capturing = false);
    if (e.code === 'Backspace' || e.code === 'Delete') {
      capturing = false;
      return onchange('');
    }
    const acc = accelerator(e);
    if (acc) {
      capturing = false;
      onchange(acc);
    }
  }
</script>

<button class="hk" class:capturing onclick={() => (capturing = true)} onkeydown={keydown} onblur={() => (capturing = false)} title="Click, then press the new keys. Backspace clears, Esc cancels.">
  {#if capturing}
    <span class="pulse">Press keys…</span>
  {:else if value}
    {#each value.split('+') as k, i (i)}{#if i}<span class="faint">+</span>{/if}<kbd>{k}</kbd>{/each}
  {:else}
    <span class="faint">Not set</span>
  {/if}
</button>

<style>
  .hk { min-width: 150px; justify-content: center; gap: 4px; }
  .capturing { border-color: var(--gold); box-shadow: 0 0 0 3px #c9a45c33; }
  .pulse { animation: pulse 1s infinite; color: var(--gold2); }
  @keyframes pulse { 50% { opacity: 0.4; } }
</style>
