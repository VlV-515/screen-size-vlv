/** Mirrors `State` in `src-tauri/src/commands.rs`. */
import type { TextKey } from './logic';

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
  | 'centerResizesWindow'
  | 'lookForUpdates';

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

/** Mirrors `Status` in `src-tauri/src/update.rs`. */
export interface Update {
  phase: 'idle' | 'checking' | 'latest' | 'found' | 'downloading' | 'installing' | 'installed';
  /** The one that can replace this one. */
  version: string | null;
  /** Markdown. */
  notes: string;
  percent: number;
  error: { text: TextKey; detail: string } | null;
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
  update: Update;
}
