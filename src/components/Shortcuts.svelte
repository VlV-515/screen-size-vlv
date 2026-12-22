<script lang="ts">
  import { RotateCcw, X } from '@lucide/svelte';
  import { actions, t, tip } from '../lib/app.svelte';
  import { spoken } from '../lib/logic';
  import type { State } from '../lib/types';
  import CenterSize from './CenterSize.svelte';
  import Screen from './Screen.svelte';
  import Switch from './Switch.svelte';

  const { state }: { state: State } = $props();
</script>

<div class="card top"><Switch key="shortcutsEnabled" label={t('shortcutsEnabled')} on={state.toggles.shortcutsEnabled} /></div>

<ul class="card">
  {#each state.actions as action (action.id)}
    {const recording = $derived(state.recording === action.id)}
    <li class={{ off: !state.toggles.shortcutsEnabled }}>
      <div class="row">
        <Screen preview={action.preview} />
        <span class="name">{t(action.id)}</span>
        {#if recording}
          <span class="listening" role="status"><i></i>{t('recording')}</span>
        {:else if action.keys.length}
          <span class="keys" role="img" aria-label={spoken(action.keys)}>{#each action.keys as key, index (index)}<kbd>{key}</kbd>{/each}</span>
        {:else}
          <span class="muted">{t('notSet')}</span>
        {/if}
        <button class="button record" aria-label="{t(recording ? 'cancel' : 'record')}: {t(action.id)}" title={tip(t('recordingHint'))} onclick={() => void actions.record(recording ? null : action.id)}>
          {t(recording ? 'cancel' : 'record')}
        </button>
        <button class="icon-button" aria-label="{t('clear')}: {t(action.id)}" title={tip(t('clear'))} disabled={!action.keys.length || recording} onclick={() => void actions.clear(action.id)}><X size={15} /></button>
      </div>
      {#if recording}<p class="hint note">{t('recordingHint')}</p>{/if}
      {#if action.id === 'center'}<CenterSize {state} />{/if}
    </li>
  {/each}
</ul>

<div class="end"><button class="button" onclick={actions.restoreShortcuts}><RotateCcw size={14} />{t('restoreDefaults')}</button></div>

<style>
  .top { margin-top: 14px; }
  ul { list-style: none; margin-top: 12px; }
  li { padding: 10px 12px 10px 14px; }
  li + li { border-top: 1px solid var(--line); }
  .row { display: flex; align-items: center; gap: 10px; min-height: 40px; }
  .name { flex: 1; margin-left: 4px; font-weight: 600; }
  .off .keys { opacity: 0.45; }
  .keys { display: flex; gap: 5px; }
  kbd {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    min-width: 28px;
    height: 27px;
    padding: 0 7px;
    border: 1px solid var(--line);
    border-radius: 7px;
    background: var(--key);
    box-shadow: 0 2px 0 var(--key-edge), var(--shadow);
    font: 500 13px/1 -apple-system, system-ui, sans-serif;
  }
  .record { width: 82px; }
  .listening { display: flex; align-items: center; gap: 8px; color: var(--accent-ink); font-weight: 600; }
  .listening i { width: 8px; height: 8px; border-radius: 50%; background: var(--accent); }
  .note { margin-left: 76px; }
  .end { display: flex; justify-content: flex-end; margin-top: 14px; }
  @media (prefers-reduced-motion: no-preference) {
    .listening i { animation: pulse 1.1s ease-in-out infinite alternate; }
    @keyframes pulse { to { opacity: 0.3; } }
  }
</style>
