<script setup lang="ts">
import { Link } from '@inertiajs/vue3';

import Publication from '../layouts/Publication.vue';

interface CatalogNovel {
    slug: string;
    title: string;
    summary: string;
    cover: string;
    chapter_count: number;
}

defineProps<{ novels: CatalogNovel[] }>();
</script>

<template>
    <Publication>
        <section class="catalog shell" aria-labelledby="catalog-title">
            <h1 id="catalog-title">Catálogo</h1>
            <ul class="cover-shelf">
                <li v-for="(book, position) in novels" :key="book.slug">
                    <Link class="catalog-book" :href="`/novelas/${book.slug}/`">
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
                    <p class="metadata">Novela de ejemplo · {{ book.chapter_count }} capítulos</p>
                </li>
            </ul>
        </section>
    </Publication>
</template>
