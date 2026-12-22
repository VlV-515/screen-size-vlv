<script lang="ts">
  import { CircleCheck, TriangleAlert } from '@lucide/svelte';
  import { actions, t } from '../lib/app.svelte';
  import type { Language, State, Theme } from '../lib/types';
  import Segments from './Segments.svelte';
  import Switch from './Switch.svelte';

  const { state }: { state: State } = $props();
  const languages: { value: Language; text: string }[] = [
    { value: 'en', text: 'English' },
    { value: 'es-MX', text: 'Español' },
  ];
  const themes: { value: Theme; text: string }[] = $derived([
    { value: 'dark', text: t('themeDark') },
    { value: 'light', text: t('themeLight') },
    { value: 'system', text: t('themeSystem') },
  ]);
</script>

<!-- Without this permission nothing works, so it goes first while it is missing. -->
<section class={["card permission", { missing: !state.trusted }]}>
  {#if state.trusted}<CircleCheck size={20} />{:else}<TriangleAlert size={20} />{/if}
  <div>
    <p>{t(state.trusted ? 'accessibilityReady' : 'accessibilityMissing')}</p>
    {#if !state.trusted}<p class="hint">{t('accessibilityHint')}</p>{/if}
  </div>
  {#if !state.trusted}
    <button class="button primary" onclick={actions.requestAccessibility}>{t('requestAccessibility')}</button>
  {/if}
</section>

<section class="group">
  <h2>{t('appearance')}</h2>
  <div class="card">
    <div class="line">{t('language')}<Segments name="language" label={t('language')} value={state.language} options={languages} onselect={actions.language} /></div>
    <div class="line">{t('theme')}<Segments name="theme" label={t('theme')} value={state.theme} options={themes} onselect={actions.theme} /></div>
    <Switch key="showMenuBarIcon" label={t('showMenuBarIcon')} hint={t('menuBarIconHint')} on={state.toggles.showMenuBarIcon} />
    <Switch key="showVisualOverlay" label={t('showOverlay')} on={state.toggles.showVisualOverlay} />
    <Switch key="showTooltips" label={t('showTooltips')} on={state.toggles.showTooltips} />
  </div>
</section>

<section class="group">
  <h2>{t('application')}</h2>
  <div class="card">
    <Switch
      key="launchAtLogin"
      label={t('launchAtLogin')}
      hint={state.toggles.launchAtLogin && state.loginItem === 'approval' ? t('loginApproval') : undefined}
      error={state.loginError}
      on={state.toggles.launchAtLogin}
    />
    <Switch key="showPreferencesOnLaunch" label={t('showPreferencesOnLaunch')} on={state.toggles.showPreferencesOnLaunch} />
  </div>
</section>

<div class="end"><button class="button" onclick={actions.quit}>{t('quit')}</button></div>

<style>
  .permission { display: flex; align-items: center; gap: 12px; margin-top: 14px; padding: 12px 14px; }
  .permission > div { flex: 1; }
  .permission :global(svg) { color: var(--added); }
  .permission.missing { border-color: var(--accent); }
  .permission.missing :global(svg) { color: var(--accent-ink); }
  .end { display: flex; justify-content: flex-end; margin-top: 18px; }
</style>
