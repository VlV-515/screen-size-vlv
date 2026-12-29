<script lang="ts">
  import { CircleArrowDown, Command, Info, SlidersHorizontal } from '@lucide/svelte';
  import { app, PANES, t, type Pane } from './lib/app.svelte';
  import { nextTab } from './lib/logic';
  import About from './components/About.svelte';
  import General from './components/General.svelte';
  import Shortcuts from './components/Shortcuts.svelte';
  import Updates from './components/Updates.svelte';

  const ICONS = { general: SlidersHorizontal, shortcuts: Command, updates: CircleArrowDown, about: Info };
  const VIEWS = { general: General, shortcuts: Shortcuts, updates: Updates, about: About };
  let tabs = $state<HTMLElement>()!;

  function onkeydown(event: KeyboardEvent) {
    const next = nextTab<Pane>(PANES, app.pane, event.key);
    if (!next) return;
    event.preventDefault();
    app.pane = next;
    tabs.querySelectorAll('button')[PANES.indexOf(next)].focus();
  }
</script>

{#if app.state}
  {const View = $derived(VIEWS[app.pane])}
  <div class="window">
    <aside data-tauri-drag-region>
      <div class="tabs" role="tablist" aria-orientation="vertical" aria-label={t('preferences')} tabindex="-1" bind:this={tabs} {onkeydown}>
        {#each PANES as pane (pane)}
          {const Icon = ICONS[pane]}
          <button id="tab-{pane}" role="tab" aria-selected={app.pane === pane} aria-controls="pane" tabindex={app.pane === pane ? 0 : -1} onclick={() => (app.pane = pane)}>
            <Icon size={16} />{t(pane)}
            {#if pane === 'updates' && app.state.update.version}<span class="dot" role="img" aria-label={t('updateTitle')}></span>{/if}
          </button>
        {/each}
      </div>
    </aside>
    <main>
      <header data-tauri-drag-region><h1 data-tauri-drag-region>{t(app.pane)}</h1></header>
      <div id="pane" class="pane" role="tabpanel" aria-labelledby="tab-{app.pane}">
        {#if app.error}<p class="error" role="alert">{app.error}</p>{/if}
        <View state={app.state} />
      </div>
    </main>
  </div>
{:else if app.error}
  <p class="error" role="alert">{app.error}</p>
{/if}

<style>
  .window { display: grid; grid-template-columns: 184px minmax(0, 1fr); height: 100%; }
  /* The window buttons of macOS sit on the top of the sidebar. */
  aside { background: var(--panel); border-right: 1px solid var(--line); padding: 52px 10px 14px; }
  .tabs { display: grid; gap: 2px; }
  .tabs button { display: flex; align-items: center; gap: 10px; height: 34px; padding: 0 10px; border-radius: 8px; color: var(--muted); text-align: left; }
  .tabs button:hover { color: var(--ink); }
  .tabs [aria-selected='true'] { background: var(--raised); color: var(--ink); font-weight: 600; }
  .tabs [aria-selected='true'] :global(svg) { color: var(--accent-ink); }
  .dot { width: 8px; height: 8px; margin-left: auto; border-radius: 50%; background: var(--accent); }
  main { display: flex; flex-direction: column; min-height: 0; }
  header { padding: 20px 24px 4px; }
  h1 { font-size: 20px; font-weight: 650; letter-spacing: -0.01em; }
  .pane { flex: 1; overflow-y: auto; padding: 0 24px 24px; }
  .error { color: var(--danger); margin-top: 12px; }
</style>
