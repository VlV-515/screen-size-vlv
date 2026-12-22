/** Fictional answers to review the interface in a browser, without the app (`npm run dev`). */
import type { ActionId, CenterKey, Language, SizingMode, State, Theme, ToggleKey } from './types';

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

const commands: Record<string, (args: never) => void> = {
  set_toggle: ({ key, on }: { key: ToggleKey; on: boolean }) => (state.toggles[key] = on),
  set_center_value: ({ key, value }: { key: CenterKey; value: number }) => (state.centerValues[key] = value),
  set_center_mode: ({ mode }: { mode: SizingMode }) => (state.centerMode = mode),
  set_language: ({ language }: { language: Language }) => (state.language = language),
  set_theme: ({ theme }: { theme: Theme }) => (state.theme = theme),
  record: (args: { action: ActionId | null }) => (state.recording = args.action),
  clear_shortcut: (args: { action: ActionId }) => (action(args.action).keys = []),
  restore_shortcuts: () => Object.assign(state, defaults()),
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
