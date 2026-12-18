<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, ref } from 'vue';
import { Link } from '@inertiajs/vue3';

import Publication from '../layouts/Publication.vue';
import { isRead } from '../progress';

interface ChapterLink {
    slug: string;
    title: string;
}

interface NovelDetail {
    slug: string;
    title: string;
    summary: string;
    cover: string;
}

const props = defineProps<{ novel: NovelDetail; chapters: ChapterLink[] }>();

const read = ref(props.chapters.map((chapter) => isRead(props.novel.slug, chapter.slug)));
const next = computed(() => read.value.indexOf(false));

function refreshProgress() {
    read.value = props.chapters.map((chapter) => isRead(props.novel.slug, chapter.slug));
}

function state(index: number) {
    return read.value[index] ? 'Leído' : index === next.value ? 'Por leer' : '';
}

onMounted(() => {
    refreshProgress();
    window.addEventListener('pageshow', refreshProgress);
});

onBeforeUnmount(() => {
    window.removeEventListener('pageshow', refreshProgress);
});
</script>

<template>
    <Publication :title="novel.title">
        <div class="book shell">
            <Link class="back" href="/">Volver al catálogo</Link>
            <div class="book-layout">
                <img class="book-cover" :src="novel.cover" alt="" width="720" height="1080" />
                <div :data-chapter-index="novel.slug">
                    <h1>{{ novel.title }}</h1>
                    <p class="synopsis">{{ novel.summary }}</p>
                    <section class="chapter-index" aria-labelledby="chapters-title">
                        <h2 id="chapters-title">Capítulos</h2>
                        <p class="metadata" data-count>
                            {{ read.filter(Boolean).length }} de {{ chapters.length }} capítulos leídos
                        </p>
                        <ol>
                            <li v-for="(chapter, index) in chapters" :key="chapter.slug">
                                <Link :href="`/novelas/${novel.slug}/${chapter.slug}/`" :data-chapter="chapter.slug">
                                    <span class="chapter-number" aria-hidden="true">{{
                                        String(index + 1).padStart(2, '0')
                                    }}</span>
                                    <span>{{ chapter.title }}</span>
                                    <span class="chapter-state" :class="{ 'next-chapter': index === next }" data-state>
                                        {{ state(index) }}
                                    </span>
                                </Link>
                            </li>
                        </ol>
                    </section>
                </div>
            </div>
        </div>
    </Publication>
</template>
