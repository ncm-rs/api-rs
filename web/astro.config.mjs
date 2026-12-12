// @ts-check
import { defineConfig } from 'astro/config';
import ncmData from './integrations/ncm-data.ts';
import pagefind from 'astro-pagefind';
import mermaid from 'astro-mermaid';

import expressiveCode from 'astro-expressive-code';

const base = process.env.SITE_BASE ?? '/';

export default defineConfig({
  base,
  integrations: [
    // Must come before the markdown-processing integrations.
    mermaid({
      autoTheme: true,
      mermaidConfig: {
        themeVariables: {
          fontFamily:
            'system-ui, -apple-system, "Segoe UI", "Noto Sans SC", "PingFang SC", "Microsoft YaHei", sans-serif',
        },
      },
    }),
    pagefind(),
    ncmData(),
    expressiveCode(),
  ],
});