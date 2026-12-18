<script setup lang="ts">
import { computed } from 'vue';
import { Link } from '@inertiajs/vue3';

import Publication from '../layouts/Publication.vue';
import { isRead } from '../progress';

interface ChapterLink {
    slug: string;
    title: string;
}

interface CatalogNovel {
    slug: string;
    title: string;
    summary: string;
    cover: string;
    chapters: ChapterLink[];
}

const props = defineProps<{ novels: CatalogNovel[] }>();

const shelf = computed(() =>
    props.novels.map((book) => {
        const href = `/novelas/${book.slug}`;
        const next = book.chapters.find((chapter) => !isRead(book.slug, chapter.slug));

        return {
            ...book,
            href,
            next,
            started: book.chapters.some((chapter) => isRead(book.slug, chapter.slug)),
        };
    }),
);
</script>

<template>
    <Publication>
        <section class="catalog shell" aria-labelledby="catalog-title">
            <h1 id="catalog-title">Catálogo</h1>
            <ul class="cover-shelf">
                <li v-for="(book, position) in shelf" :key="book.slug">
                    <Link class="catalog-book" :href="book.href">
                        <img
                            :src="book.cover"
                            alt=""
                            width="720"
                            height="1080"
                            :loading="position < 4 ? 'eager' : 'lazy'"
                            :fetchpriority="position === 0 ? 'high' : undefined"
                        />
                        <span class="catalog-title">{{ book.title }}</span>
                    </Link>
                    <p class="metadata">Novela de ejemplo · {{ book.chapters.length }} capítulos</p>
                    <Link v-if="book.started && book.next" class="continue" :href="`${book.href}/${book.next.slug}`">
                        Continuar leyendo · {{ book.next.title }}
                    </Link>
                    <p v-else-if="book.started" class="continue">Leído</p>
                </li>
            </ul>
        </section>
    </Publication>
</template>
