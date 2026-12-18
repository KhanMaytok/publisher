<script setup lang="ts">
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

defineProps<{ novel: NovelRef; chapters: ChapterRow[] }>();

function destroy(novel: NovelRef, chapter: ChapterRow) {
    if (confirm(`¿Eliminar el capítulo «${chapter.title}»?`)) {
        router.delete(`/admin/novels/${novel.slug}/chapters/${chapter.slug}`);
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
            <table class="table">
                <thead>
                    <tr>
                        <th>#</th>
                        <th>Título</th>
                        <th>Slug</th>
                        <th>Estado</th>
                        <th></th>
                    </tr>
                </thead>
                <tbody>
                    <tr v-for="chapter in chapters" :key="chapter.id">
                        <td>{{ chapter.position }}</td>
                        <td>{{ chapter.title }}</td>
                        <td>{{ chapter.slug }}</td>
                        <td>{{ chapter.published ? 'Publicado' : 'Borrador' }}</td>
                        <td>
                            <div class="actions">
                                <Link
                                    class="button small secondary"
                                    :href="`/admin/novels/${novel.slug}/chapters/${chapter.slug}/edit`"
                                >
                                    Editar
                                </Link>
                                <button class="button small danger" type="button" @click="destroy(novel, chapter)">
                                    Eliminar
                                </button>
                            </div>
                        </td>
                    </tr>
                    <tr v-if="chapters.length === 0">
                        <td colspan="5">Todavía no hay capítulos.</td>
                    </tr>
                </tbody>
            </table>
        </div>
    </AdminLayout>
</template>
