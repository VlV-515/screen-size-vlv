/** State of the window. Rust owns it: actions ask for a change and the new state comes back. */
import { invoke, isTauri } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import { palette, translate, type TextKey } from './logic';
import type { ActionId, CenterKey, Language, LinkName, SizingMode, State, Theme, ToggleKey } from './types';

export const PANES = ['general', 'shortcuts', 'updates', 'about'] as const;
export type Pane = (typeof PANES)[number];

const asPane = (name: string): Pane => PANES.find((pane) => pane === name) ?? 'general';

export const app = $state<{ state: State | null; pane: Pane; error: string }>({
  state: null,
  pane: asPane(location.hash.slice(1)),
  error: '',
});

export const t = (key: TextKey): string => translate(app.state?.language ?? 'en', key);

/** Tooltip text, or nothing when the user turned tooltips off. */
export const tip = (text: string): string | undefined => (app.state?.toggles.showTooltips ? text : undefined);

async function call(command: string, args?: Record<string, unknown>): Promise<unknown> {
  try {
    const result = isTauri() ? await invoke(command, args) : await (await import('./demo')).demo.invoke(command, args);
    app.error = '';
    return result;
  } catch (error) {
    app.error = String(error);
  }
}

const refresh = async () => {
  const state = (await call('state')) as State | undefined;
  if (state) app.state = state;
};

export const actions = {
  toggle: (key: ToggleKey, on: boolean) => call('set_toggle', { key, on }),
  centerValue: (key: CenterKey, value: number) => call('set_center_value', { key, value }),
  centerMode: (mode: SizingMode) => call('set_center_mode', { mode }),
  language: (language: Language) => call('set_language', { language }),
  theme: (theme: Theme) => call('set_theme', { theme }),
  record: (action: ActionId | null) => call('record', { action }),
  clear: (action: ActionId) => call('clear_shortcut', { action }),
  restoreShortcuts: () => call('restore_shortcuts'),
  requestAccessibility: () => call('request_accessibility'),
  open: (link: LinkName) => call('open_link', { link }),
  checkUpdate: () => call('check_update'),
  installUpdate: () => call('install_update'),
  quit: () => call('quit'),
};

/** Connects the window. Permissions change outside the app, so focus reads them again. */
export async function start() {
  const light = matchMedia('(prefers-color-scheme: light)');
  const paint = () => (document.documentElement.dataset.theme = palette(app.state?.theme ?? 'dark', light.matches));
  $effect.root(() => {
    $effect(() => {
      paint();
      document.documentElement.lang = app.state?.language ?? 'en';
    });
  });
  light.addEventListener('change', paint);
  addEventListener('focus', () => void refresh());

  if (isTauri()) {
    await listen<State>('state', (event) => (app.state = event.payload));
    await listen<string>('pane', (event) => (app.pane = asPane(event.payload)));
  } else {
    (await import('./demo')).demo.listen((state) => (app.state = state));
  }
  await refresh();
}
