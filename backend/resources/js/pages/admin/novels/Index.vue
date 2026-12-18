<script setup lang="ts">
import { Link, router } from '@inertiajs/vue3';

import AdminLayout from '../../../layouts/AdminLayout.vue';

interface NovelRow {
    id: number;
    slug: string;
    title: string;
    cover: string;
    position: number;
    published: boolean;
}

const props = defineProps<{ novels: NovelRow[] }>();

function destroy(novel: NovelRow) {
    if (confirm(`¿Eliminar «${novel.title}» y todos sus capítulos?`)) {
        router.delete(`/admin/novels/${novel.slug}`);
    }
}
</script>

<template>
    <AdminLayout>
        <div class="admin-head">
            <div>
                <h1>Novelas</h1>
                <p class="metadata">{{ props.novels.length }} en el catálogo</p>
            </div>
            <Link href="/admin/novels/create" class="button">Nueva novela</Link>
        </div>
        <div class="panel table-wrap">
            <table class="table">
                <thead>
                    <tr>
                        <th>Portada</th>
                        <th>Título</th>
                        <th>Slug</th>
                        <th>Orden</th>
                        <th>Estado</th>
                        <th></th>
                    </tr>
                </thead>
                <tbody>
                    <tr v-for="novel in novels" :key="novel.id">
                        <td><img v-if="novel.cover" class="thumb" :src="novel.cover" alt="" /></td>
                        <td>{{ novel.title }}</td>
                        <td>{{ novel.slug }}</td>
                        <td>{{ novel.position }}</td>
                        <td>{{ novel.published ? 'Publicada' : 'Borrador' }}</td>
                        <td>
                            <div class="actions">
                                <Link class="button small secondary" :href="`/admin/novels/${novel.slug}/chapters`"
                                    >Capítulos</Link
                                >
                                <Link class="button small secondary" :href="`/admin/novels/${novel.slug}/edit`"
                                    >Editar</Link
                                >
                                <button class="button small danger" type="button" @click="destroy(novel)">
                                    Eliminar
                                </button>
                            </div>
                        </td>
                    </tr>
                    <tr v-if="novels.length === 0">
                        <td colspan="6">Todavía no hay novelas.</td>
                    </tr>
                </tbody>
            </table>
        </div>
    </AdminLayout>
</template>
