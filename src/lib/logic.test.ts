import { describe, expect, it } from 'vitest';
import { nextTab, palette, parseSize, plainNotes, spoken, translate } from './logic';
import texts from './texts.json';

describe('texts', () => {
  it('exist in both languages', () => {
    expect(Object.keys(texts['es-MX']).sort()).toEqual(Object.keys(texts.en).sort());
    expect(translate('es-MX', 'absoluteSize')).toBe('Tamaño absoluto');
  });
});

describe('palette', () => {
  it('follows macOS only when asked', () => {
    expect(palette('system', true)).toBe('light');
    expect(palette('system', false)).toBe('dark');
    expect(palette('dark', true)).toBe('dark');
    expect(palette('light', false)).toBe('light');
  });
});

describe('spoken', () => {
  it('names the symbols and keeps the letters', () => {
    expect(spoken(['⌃', '⌘', '←'])).toBe('Control Command Left');
    expect(spoken(['⇧', 'K'])).toBe('Shift K');
  });
});

describe('parseSize', () => {
  it('accepts numbers and rejects the rest', () => {
    expect(parseSize(' 800 ')).toBe(800);
    expect(parseSize('85,6')).toBe(86);
    for (const bad of ['', '  ', 'wide', 'Infinity']) expect(parseSize(bad)).toBeNull();
  });
});

describe('nextTab', () => {
  it('wraps around and ignores other keys', () => {
    const tabs = ['a', 'b', 'c'];
    expect(nextTab(tabs, 'c', 'ArrowDown')).toBe('a');
    expect(nextTab(tabs, 'a', 'ArrowUp')).toBe('c');
    expect(nextTab(tabs, 'a', 'Enter')).toBeNull();
  });
});

describe('plainNotes', () => {
  it('removes the marks and keeps the text', () => {
    expect(plainNotes("## What's new\n\n- **Faster:** a # stays.\n")).toBe("What's new\n\n- Faster: a # stays.");
  });
});
