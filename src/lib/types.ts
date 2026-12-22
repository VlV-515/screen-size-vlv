/** Mirrors `State` in `src-tauri/src/commands.rs`. */
export type Language = 'en' | 'es-MX';
export type Theme = 'dark' | 'light' | 'system';
export type SizingMode = 'absolute' | 'relative';
export type ActionId = 'left' | 'right' | 'center' | 'fullScreen';
export type LinkName = 'profile' | 'project' | 'license';

export type ToggleKey =
  | 'launchAtLogin'
  | 'showPreferencesOnLaunch'
  | 'showMenuBarIcon'
  | 'showTooltips'
  | 'showVisualOverlay'
  | 'shortcutsEnabled'
  | 'centerResizesWindow';

export type CenterKey =
  | 'centerAbsoluteWidth'
  | 'centerAbsoluteHeight'
  | 'centerRelativeWidthPercent'
  | 'centerRelativeHeightPercent';

export interface Action {
  id: ActionId;
  /** Symbols of the shortcut; empty when there is none. */
  keys: string[];
  /** X, Y, width and height as fractions of the screen. */
  preview: [number, number, number, number];
}

export interface State {
  language: Language;
  theme: Theme;
  toggles: Record<ToggleKey, boolean>;
  centerMode: SizingMode;
  centerValues: Record<CenterKey, number>;
  actions: Action[];
  recording: ActionId | null;
  trusted: boolean;
  loginItem: 'off' | 'on' | 'approval';
  loginError: string | null;
  version: string;
}
