import { applyTheme, initialTheme } from './theme';
import { describe, expect, it } from 'vitest';

describe('theme', () => {
    it('initialTheme defaults to dark when no theme is set', () => {
        document.documentElement.dataset.theme = '';
        expect(initialTheme()).toBe('dark');
    });

    it('initialTheme reads light from the document dataset', () => {
        document.documentElement.dataset.theme = 'light';
        expect(initialTheme()).toBe('light');
    });

    it('applyTheme writes the theme to the dataset, color scheme, and meta tag', () => {
        document.documentElement.dataset.theme = 'dark';
        document.head.innerHTML = '<meta name="theme-color" content="">';

        applyTheme('light');

        expect(document.documentElement.dataset.theme).toBe('light');
        expect(document.documentElement.style.colorScheme).toBe('light');
        const meta = document.head.querySelector('meta[name="theme-color"]');
        expect(meta?.getAttribute('content')).toBe('#f6f4ec');
    });
});
