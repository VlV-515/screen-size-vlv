/** Rules that need no screen. */
import texts from './texts.json';
import type { Language, Theme } from './types';

export type TextKey = keyof (typeof texts)['en'];

/** Texts come from `crates/core/src/localization.rs`; a Rust test keeps the file in sync. */
export const translate = (language: Language, key: TextKey): string => texts[language][key];

/** The palette to paint: `system` follows macOS. */
export const palette = (theme: Theme, systemIsLight: boolean): 'dark' | 'light' =>
  theme === 'system' ? (systemIsLight ? 'light' : 'dark') : theme;

const NAMES: Record<string, string> = {
  '⌃': 'Control',
  '⌥': 'Option',
  '⇧': 'Shift',
  '⌘': 'Command',
  '←': 'Left',
  '→': 'Right',
  '↓': 'Down',
  '↑': 'Up',
};

/** Reads a shortcut aloud: `⌃ ⌘ ←` is "Control Command Left". */
export const spoken = (keys: string[]): string => keys.map((key) => NAMES[key] ?? key).join(' ');

/** The number typed in a size field, or `null` if it is not one. Rust limits the range. */
export function parseSize(input: string): number | null {
  const value = Number(input.trim().replace(',', '.'));
  return input.trim() !== '' && Number.isFinite(value) ? Math.round(value) : null;
}

/** The tab that an arrow key leads to, or `null` for other keys. */
export function nextTab<T>(tabs: readonly T[], current: T, key: string): T | null {
  const step = { ArrowDown: 1, ArrowRight: 1, ArrowUp: -1, ArrowLeft: -1 }[key];
  if (!step) return null;
  return tabs[(tabs.indexOf(current) + step + tabs.length) % tabs.length];
}

/** Release notes come in Markdown and are shown as plain text. */
export const plainNotes = (markdown: string): string => markdown.replace(/^#+ /gm, '').replaceAll('**', '').trim();
