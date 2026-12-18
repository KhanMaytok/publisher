<script setup lang="ts">
import { onBeforeUnmount, onMounted, ref } from 'vue';
import { Link } from '@inertiajs/vue3';

import Publication from '../layouts/Publication.vue';
import { markRead } from '../progress';

interface NovelRef {
    slug: string;
    title: string;
}

interface ChapterRef {
    slug: string;
    title: string;
}

interface ChapterDetail extends ChapterRef {
    body_html: string;
}

const props = defineProps<{
    novel: NovelRef;
    chapter: ChapterDetail;
    index: number;
    total: number;
    previous: ChapterRef | null;
    next: ChapterRef | null;
}>();

const end = ref<HTMLElement | null>(null);
let observer: IntersectionObserver | null = null;

function markFromLink() {
    markRead(props.novel.slug, props.chapter.slug);
}

onMounted(() => {
    if (!end.value) {
        return;
    }

    // A short chapter can show its footer on arrival, before anyone has read it.
    let footerWasOffscreen = false;
    observer = new IntersectionObserver((entries) => {
        for (const entry of entries) {
            if (!entry.isIntersecting) {
                footerWasOffscreen = true;
            } else if (footerWasOffscreen) {
                markRead(props.novel.slug, props.chapter.slug);
                observer?.disconnect();
                break;
            }
        }
    });
    observer.observe(end.value);
});

onBeforeUnmount(() => {
    observer?.disconnect();
});
</script>

<template>
    <Publication :title="chapter.title">
        <article class="reader">
            <Link class="back" :href="`/novelas/${novel.slug}`">{{ novel.title }}</Link>
            <header class="chapter-heading">
                <h1>{{ chapter.title }}</h1>
                <p class="metadata">Capítulo {{ index + 1 }} de {{ total }}</p>
            </header>
            <div class="prose" v-html="chapter.body_html"></div>
            <footer ref="end" class="chapter-end" :data-read-at-end="chapter.slug" :data-novel="novel.slug">
                <Link v-if="previous" class="previous" :href="`/novelas/${novel.slug}/${previous.slug}`">
                    Capítulo anterior · {{ previous.title }}
                </Link>
                <span v-else></span>
                <Link
                    :href="next ? `/novelas/${novel.slug}/${next.slug}` : `/novelas/${novel.slug}`"
                    @click="markFromLink"
                >
                    {{ next ? `Siguiente capítulo · ${next.title}` : 'Volver a los capítulos' }}
                </Link>
            </footer>
        </article>
    </Publication>
</template>
