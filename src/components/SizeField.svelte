<script lang="ts">
  import { actions } from '../lib/app.svelte';
  import { parseSize } from '../lib/logic';
  import type { CenterKey } from '../lib/types';

  interface Props {
    key: CenterKey;
    label: string;
    unit: string;
    value: number;
    disabled: boolean;
  }
  const { key, label, unit, value, disabled }: Props = $props();

  /** Rust limits the number, so the field always shows what was accepted. */
  async function save(input: HTMLInputElement) {
    const typed = parseSize(input.value);
    if (typed !== null) await actions.centerValue(key, typed);
    input.value = String(Math.round(value));
  }
</script>

<label>
  <span class="muted">{label}</span>
  <span class="field">
    <input inputmode="numeric" value={Math.round(value)} {disabled} onchange={(event) => void save(event.currentTarget)} onkeydown={(event) => event.key === 'Enter' && event.currentTarget.blur()} />
    <span class="muted">{unit}</span>
  </span>
</label>

<style>
  label { display: flex; align-items: center; gap: 7px; }
  .field { display: flex; align-items: center; gap: 4px; padding-right: 8px; border: 1px solid var(--line); border-radius: 7px; background: var(--bg); }
  .field:focus-within { border-color: var(--accent); }
  input { width: 48px; height: 26px; padding: 0 0 0 6px; border: 0; background: none; text-align: right; font-variant-numeric: tabular-nums; outline: none; -webkit-user-select: text; user-select: text; }
</style>
