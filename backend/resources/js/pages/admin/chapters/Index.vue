<script setup lang="ts">
import { computed, ref } from 'vue';
import { Link, router } from '@inertiajs/vue3';

import AdminLayout from '../../../layouts/AdminLayout.vue';

interface NovelRef {
    id: number;
    slug: string;
    title: string;
}

interface ChapterRow {
    id: number;
    slug: string;
    title: string;
    position: number;
    published: boolean;
}

const props = defineProps<{ novel: NovelRef; chapters: ChapterRow[] }>();

const selected = ref<string[]>([]);
const allSelected = computed(() => props.chapters.length > 0 && selected.value.length === props.chapters.length);

function toggleAll(event: Event) {
    selected.value = (event.target as HTMLInputElement).checked ? props.chapters.map((chapter) => chapter.slug) : [];
}

function move(index: number, offset: number) {
    const target = index + offset;
    if (target < 0 || target >= props.chapters.length) {
        return;
    }

    const slugs = props.chapters.map((chapter) => chapter.slug);
    [slugs[index], slugs[target]] = [slugs[target], slugs[index]];

    router.put(`/admin/novels/${props.novel.slug}/chapters/order`, { slugs }, { preserveScroll: true });
}

function setPublished(published: boolean) {
    if (selected.value.length === 0) {
        return;
    }

    router.put(
        `/admin/novels/${props.novel.slug}/chapters/publish`,
        { slugs: selected.value, published },
        { preserveScroll: true, onSuccess: () => (selected.value = []) },
    );
}

function destroy(chapter: ChapterRow) {
    if (confirm(`¿Eliminar el capítulo «${chapter.title}»?`)) {
        router.delete(`/admin/novels/${props.novel.slug}/chapters/${chapter.slug}`);
    }
}
</script>

<template>
    <AdminLayout>
        <div class="admin-head">
            <div>
                <h1>{{ novel.title }}</h1>
                <p class="metadata">{{ chapters.length }} capítulos</p>
            </div>
            <div class="actions">
                <Link class="button secondary" href="/admin/novels">Volver</Link>
                <Link class="button" :href="`/admin/novels/${novel.slug}/chapters/create`">Nuevo capítulo</Link>
            </div>
        </div>
        <div class="panel table-wrap">
            <div class="actions bulk-bar">
                <label class="checkbox">
                    <input type="checkbox" :checked="allSelected" @change="toggleAll" />
                    Todos
                </label>
                <button
                    class="button small secondary"
                    type="button"
                    :disabled="selected.length === 0"
                    @click="setPublished(true)"
                >
                    Publicar
                </button>
                <button
                    class="button small secondary"
                    type="button"
                    :disabled="selected.length === 0"
                    @click="setPublished(false)"
                >
                    Despublicar
                </button>
                <span class="metadata">{{ selected.length }} seleccionados</span>
            </div>
            <table class="table">
                <thead>
                    <tr>
                        <th></th>
                        <th>#</th>
                        <th>Título</th>
                        <th>Slug</th>
                        <th>Estado</th>
                        <th>Orden</th>
                        <th></th>
                    </tr>
                </thead>
                <tbody>
                    <tr v-for="(chapter, index) in chapters" :key="chapter.id">
                        <td><input v-model="selected" type="checkbox" :value="chapter.slug" /></td>
                        <td>{{ chapter.position }}</td>
                        <td>{{ chapter.title }}</td>
                        <td>{{ chapter.slug }}</td>
                        <td>{{ chapter.published ? 'Publicado' : 'Borrador' }}</td>
                        <td>
                            <div class="actions">
                                <button
                                    class="button small secondary"
                                    type="button"
                                    :disabled="index === 0"
                                    aria-label="Subir"
                                    @click="move(index, -1)"
                                >
                                    ↑
                                </button>
                                <button
                                    class="button small secondary"
                                    type="button"
                                    :disabled="index === chapters.length - 1"
                                    aria-label="Bajar"
                                    @click="move(index, 1)"
                                >
                                    ↓
                                </button>
                            </div>
                        </td>
                        <td>
                            <div class="actions">
                                <Link
                                    class="button small secondary"
                                    :href="`/admin/novels/${novel.slug}/chapters/${chapter.slug}/edit`"
                                >
                                    Editar
                                </Link>
                                <button class="button small danger" type="button" @click="destroy(chapter)">
                                    Eliminar
                                </button>
                            </div>
                        </td>
                    </tr>
                    <tr v-if="chapters.length === 0">
                        <td colspan="7">Todavía no hay capítulos.</td>
                    </tr>
                </tbody>
            </table>
        </div>
    </AdminLayout>
</template>
