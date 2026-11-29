import { defineCollection } from 'astro:content';
import { glob } from 'astro/loaders';
import { z } from 'astro/zod';

const base = './src/content/novelas';
const orderedEntry = z.object({
  title: z.string().min(1),
  order: z.number().int().positive(),
});

const novels = defineCollection({
  loader: glob({
    base,
    pattern: '*/novela.md',
    generateId: ({ entry }) => entry.replace(/\/novela\.md$/, ''),
  }),
  schema: orderedEntry.extend({ summary: z.string().min(1) }),
});

const chapters = defineCollection({
  loader: glob({
    base,
    pattern: '*/capitulos/*.md',
    generateId: ({ entry }) => entry.replace('/capitulos/', '/').replace(/\.md$/, ''),
  }),
  schema: orderedEntry,
});

export const collections = { novels, chapters };
