<script lang="ts">
  import { actions, t } from '../lib/app.svelte';
  import { plainNotes } from '../lib/logic';
  import type { State } from '../lib/types';
  import Switch from './Switch.svelte';

  const { state }: { state: State } = $props();
  const update = $derived(state.update);
  const notes = $derived(plainNotes(update.notes));
  const checking = $derived(update.phase === 'checking');
  const downloading = $derived(update.phase === 'downloading');
  const installing = $derived(update.phase === 'installing' || update.phase === 'installed');
  const busy = $derived(checking || downloading || installing);
</script>

<section class="card first">
  <Switch key="lookForUpdates" label={t('lookForUpdates')} hint={t('lookForUpdatesHint')} on={state.toggles.lookForUpdates} />
  <div class="line">
    <span>
      {t('version')} {state.version}
      <span class="hint" role="status">{update.phase === 'latest' ? t('updateNone') : ''}</span>
    </span>
    <button class="button" disabled={busy} onclick={actions.checkUpdate}>{t(checking ? 'checking' : 'checkNow')}</button>
  </div>
</section>

{#if update.error}
  <div class="problem" role="alert">
    <p>{t(update.error.text)}</p>
    {#if update.error.detail}<p class="hint">{update.error.detail}</p>{/if}
  </div>
{/if}

{#if update.version}
  <section class="group">
    <h2>{t('updateTitle')}</h2>
    <div class="card new">
      <h3>{t('appName')} {update.version}</h3>
      {#if notes}<div class="notes">{notes}</div>{/if}
      {#if downloading}<progress max="100" value={update.percent} aria-label={t('downloading')}></progress>{/if}
      <div class="row">
        <span class="muted">{downloading ? `${t('downloading')}: ${update.percent}%` : t('updateRestart')}</span>
        <button class="button primary" disabled={busy} onclick={actions.installUpdate}>{t(installing ? 'installing' : 'updateNow')}</button>
      </div>
    </div>
  </section>
{/if}

<style>
  .first { margin-top: 14px; }
  .line .hint { display: block; }
  .problem { margin-top: 14px; padding: 0 2px; color: var(--danger); overflow-wrap: anywhere; }
  .new { display: grid; gap: 10px; padding: 14px; }
  h3 { margin: 0; font-size: 15px; font-weight: 650; }
  .notes { max-height: 220px; overflow-y: auto; padding: 9px 11px; border: 1px solid var(--line); border-radius: 8px; background: var(--bg); white-space: pre-wrap; overflow-wrap: anywhere; -webkit-user-select: text; user-select: text; }
  progress { width: 100%; accent-color: var(--accent); }
  .row { display: flex; align-items: center; justify-content: space-between; gap: 16px; }
</style>
