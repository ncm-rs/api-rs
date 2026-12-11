import { defineCollection, z } from 'astro:content';
import { loadNcm } from '../integrations/ncm-data';

const docs = defineCollection({
  loader: {
    name: 'ncm-docs',
    load: async ({ store, parseData, renderMarkdown, generateDigest }) => {
      const data = loadNcm();
      store.clear();
      for (const doc of data.docs) {
        const body = doc.markdown;
        const parsed = await parseData({
          id: doc.id,
          data: {
            title: doc.title,
            order: doc.order,
            summary: doc.summary,
            url: doc.url,
          },
        });
        const rendered = await renderMarkdown(body);
        store.set({
          id: doc.id,
          data: parsed,
          body,
          digest: generateDigest(body),
          rendered,
        });
      }
    },
  },
  schema: z.object({
    title: z.string(),
    order: z.number(),
    summary: z.string(),
    url: z.string(),
  }),
});

export const collections = { docs };
