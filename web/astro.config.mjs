// @ts-check
import { defineConfig } from 'astro/config';
import ncmData from './integrations/ncm-data.ts';
import pagefind from 'astro-pagefind';

import expressiveCode from 'astro-expressive-code';

const base = process.env.SITE_BASE ?? '/';

export default defineConfig({
  base,
  integrations: [
    pagefind(),
    ncmData(),
    expressiveCode(),
  ],
});