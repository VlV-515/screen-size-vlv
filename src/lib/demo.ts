/**
 * Fictional answers to review the interface in a browser, without the app (`npm run dev`).
 * `?update` in the address pretends that there is a new version, and `?update=fail` that its signature is wrong.
 */
import type { ActionId, CenterKey, Language, SizingMode, State, Theme, ToggleKey, Update } from './types';

const options = new URLSearchParams(location.search);
const FOUND = { phase: 'found', version: '9.0.0', notes: "## What's new\n\n- **Fictional feature:** only to see this section." } as const;

const defaults = (): Pick<State, 'actions'> => ({
  actions: [
    { id: 'left', keys: ['⌃', '⌘', '←'], preview: [0, 0, 0.5, 1] },
    { id: 'right', keys: ['⌃', '⌘', '→'], preview: [0.5, 0, 0.5, 1] },
    { id: 'center', keys: ['⌃', '⌘', '↓'], preview: [0.075, 0.05, 0.85, 0.9] },
    { id: 'fullScreen', keys: ['⌃', '⌘', '↑'], preview: [0, 0, 1, 1] },
  ],
});

const state: State = {
  ...defaults(),
  language: 'en',
  theme: 'dark',
  toggles: {
    launchAtLogin: false,
    showPreferencesOnLaunch: false,
    showMenuBarIcon: true,
    showTooltips: true,
    showVisualOverlay: true,
    shortcutsEnabled: true,
    centerResizesWindow: true,
    lookForUpdates: true,
  },
  centerMode: 'relative',
  centerValues: {
    centerAbsoluteWidth: 800,
    centerAbsoluteHeight: 600,
    centerRelativeWidthPercent: 85,
    centerRelativeHeightPercent: 90,
  },
  recording: null,
  trusted: false,
  loginItem: 'off',
  loginError: null,
  version: '0.0.0',
  update: { phase: 'idle', version: null, notes: '', percent: 0, error: null, ...(options.has('update') && FOUND) },
};

const action = (id: ActionId) => state.actions.find((a) => a.id === id)!;

function preview() {
  const { centerAbsoluteWidth: w, centerAbsoluteHeight: h } = state.centerValues;
  const { centerRelativeWidthPercent: rw, centerRelativeHeightPercent: rh } = state.centerValues;
  let size = state.centerMode === 'absolute' ? [w / 1920, h / 1049] : [rw / 100, rh / 100];
  if (!state.toggles.centerResizesWindow) size = [0.5, 0.6];
  const [width, height] = size.map((n) => Math.min(n, 1));
  action('center').preview = [(1 - width) / 2, (1 - height) / 2, width, height];
}

async function changeUpdate(part: Partial<Update>) {
  Object.assign(state.update, part);
  notify(structuredClone(state));
  await new Promise((resolve) => setTimeout(resolve, 200));
}

async function check() {
  await changeUpdate({ phase: 'checking', error: null });
  await changeUpdate(options.has('update') ? FOUND : { phase: 'latest' });
}

async function install() {
  for (let percent = 0; percent <= 100; percent += 10) await changeUpdate({ phase: 'downloading', percent, error: null });
  await changeUpdate({ phase: 'installing' });
  if (options.get('update') === 'fail') await changeUpdate({ phase: 'found', error: { text: 'updateSignatureError', detail: 'The signature verification failed' } });
}

const commands: Record<string, (args: never) => void> = {
  set_toggle: ({ key, on }: { key: ToggleKey; on: boolean }) => (state.toggles[key] = on),
  set_center_value: ({ key, value }: { key: CenterKey; value: number }) => (state.centerValues[key] = value),
  set_center_mode: ({ mode }: { mode: SizingMode }) => (state.centerMode = mode),
  set_language: ({ language }: { language: Language }) => (state.language = language),
  set_theme: ({ theme }: { theme: Theme }) => (state.theme = theme),
  record: (args: { action: ActionId | null }) => (state.recording = args.action),
  clear_shortcut: (args: { action: ActionId }) => (action(args.action).keys = []),
  restore_shortcuts: () => Object.assign(state, defaults()),
  check_update: () => void check(),
  install_update: () => void install(),
  request_accessibility: () => (state.trusted = true),
};

let notify: (state: State) => void = () => {};

export const demo = {
  async invoke(command: string, args: unknown = {}): Promise<unknown> {
    commands[command]?.(args as never);
    preview();
    notify(structuredClone(state));
    return structuredClone(state);
  },
  listen(callback: (state: State) => void) {
    notify = callback;
    addEventListener('keydown', (event) => {
      if (!state.recording || ['Control', 'Alt', 'Shift', 'Meta'].includes(event.key)) return;
      event.preventDefault();
      const modifiers = [event.ctrlKey && '⌃', event.altKey && '⌥', event.shiftKey && '⇧', event.metaKey && '⌘'];
      const keys = modifiers.filter((key) => key !== false);
      if (keys.length && event.key !== 'Escape') action(state.recording).keys = [...keys, event.key.toUpperCase()];
      state.recording = null;
      notify(structuredClone(state));
    });
  },
};
