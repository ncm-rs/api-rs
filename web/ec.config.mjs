import { defineEcConfig } from 'astro-expressive-code';

export default defineEcConfig({
  themes: ['github-light', 'github-dark'],
  themeCssSelector: (theme) =>
    `[data-theme='${theme.name.includes('dark') ? 'dark' : 'light'}']`,
  styleOverrides: {
    borderRadius: '10px',
    borderWidth: '1px',
    codeFontSize: '0.85rem',
    codeFontFamily: 'var(--font-mono)',
    codePaddingBlock: '1rem',
    codePaddingInline: '1rem',
  },
});
