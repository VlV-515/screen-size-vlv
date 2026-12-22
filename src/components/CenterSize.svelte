<script lang="ts">
  import { actions, t } from '../lib/app.svelte';
  import type { CenterKey, SizingMode, State } from '../lib/types';
  import SizeField from './SizeField.svelte';

  const { state }: { state: State } = $props();
  const resizes = $derived(state.toggles.centerResizesWindow);

  const MODES: { mode: SizingMode; text: 'absoluteSize' | 'relativeToScreenSize'; width: CenterKey; height: CenterKey; unit: string }[] = [
    { mode: 'relative', text: 'relativeToScreenSize', width: 'centerRelativeWidthPercent', height: 'centerRelativeHeightPercent', unit: '%' },
    { mode: 'absolute', text: 'absoluteSize', width: 'centerAbsoluteWidth', height: 'centerAbsoluteHeight', unit: 'pt' },
  ];
</script>

<div class="options">
  <label class="check">
    <input type="checkbox" checked={resizes} onchange={(event) => void actions.toggle('centerResizesWindow', event.currentTarget.checked)} />
    {t('andResizeTo')}
  </label>
  {#each MODES as { mode, text, width, height, unit } (mode)}
    {const chosen = $derived(state.centerMode === mode)}
    <div class={["mode", { off: !resizes }]}>
      <label class="check">
        <input type="radio" name="center-mode" checked={chosen} disabled={!resizes} onchange={() => void actions.centerMode(mode)} />
        {t(text)}
      </label>
      <SizeField key={width} label={t('width')} {unit} value={state.centerValues[width]} disabled={!resizes || !chosen} />
      <SizeField key={height} label={t('height')} {unit} value={state.centerValues[height]} disabled={!resizes || !chosen} />
    </div>
  {/each}
</div>

<style>
  .options { display: grid; gap: 6px; margin: 6px 0 2px 76px; }
  .check { display: flex; align-items: center; gap: 8px; }
  .mode { display: flex; align-items: center; gap: 12px; }
  .mode .check { flex: 1; }
  .off { color: var(--muted); }
  input { accent-color: var(--accent); width: 14px; height: 14px; margin: 0; flex: none; }
</style>
