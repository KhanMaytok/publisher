import { getCollection } from 'astro:content';

const [books, chapters] = await Promise.all([
  getCollection('novels'),
  getCollection('chapters'),
]);

export const novels = books.sort((a, b) => a.data.order - b.data.order || a.id.localeCompare(b.id))
  .map(({ id: slug, data }) => ({
    slug,
    title: data.title,
    summary: data.summary,
    href: `/novelas/${slug}/`,
    cover: `/portadas/${slug}.webp`,
    chapters: chapters
      .filter(({ id }) => id.startsWith(`${slug}/`))
      .sort((a, b) => a.data.order - b.data.order || a.id.localeCompare(b.id))
      .map((entry) => ({
        slug: entry.id.slice(slug.length + 1),
        title: entry.data.title,
        entry,
      })),
  }));
