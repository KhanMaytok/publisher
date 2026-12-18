<script setup lang="ts">
import { Link, useForm } from '@inertiajs/vue3';

import AdminLayout from '../../../layouts/AdminLayout.vue';
import { useAutoSlug } from '../../../composables/useAutoSlug';

interface NovelRef {
    slug: string;
    title: string;
}

interface ChapterDetail {
    slug: string;
    title: string;
    position: number;
    body: string;
    published: boolean;
}

const props = defineProps<{ novel: NovelRef; chapter?: ChapterDetail; next_position?: number }>();

const form = useForm({
    title: props.chapter?.title ?? '',
    slug: props.chapter?.slug ?? '',
    position: props.chapter?.position ?? props.next_position ?? 0,
    body: props.chapter?.body ?? '',
    published: props.chapter?.published ?? true,
});

const { markTouched } = useAutoSlug(form, props.chapter?.slug);

function submit() {
    if (props.chapter) {
        form.put(`/admin/novels/${props.novel.slug}/chapters/${props.chapter.slug}`);
    } else {
        form.post(`/admin/novels/${props.novel.slug}/chapters`);
    }
}
</script>

<template>
    <AdminLayout>
        <div class="admin-head">
            <div>
                <h1>{{ chapter ? 'Editar capítulo' : 'Nuevo capítulo' }}</h1>
                <p class="metadata">{{ novel.title }}</p>
            </div>
            <Link class="button secondary" :href="`/admin/novels/${novel.slug}/chapters`">Volver</Link>
        </div>
        <form class="panel" @submit.prevent="submit">
            <div class="field-row">
                <div class="field">
                    <label for="title">Título</label>
                    <input id="title" v-model="form.title" type="text" />
                    <p v-if="form.errors.title" class="error">{{ form.errors.title }}</p>
                </div>
                <div class="field">
                    <label for="slug">Slug</label>
                    <input id="slug" v-model="form.slug" type="text" @input="markTouched" />
                    <p class="hint">Se publicará en /novelas/{{ novel.slug }}/{{ form.slug || '…' }}/</p>
                    <p v-if="form.errors.slug" class="error">{{ form.errors.slug }}</p>
                </div>
                <div class="field">
                    <label for="position">Orden</label>
                    <input id="position" v-model.number="form.position" type="number" min="0" />
                    <p v-if="form.errors.position" class="error">{{ form.errors.position }}</p>
                </div>
            </div>
            <div class="field">
                <label for="body">Texto (Markdown)</label>
                <textarea id="body" v-model="form.body" class="body"></textarea>
                <p v-if="form.errors.body" class="error">{{ form.errors.body }}</p>
            </div>
            <label class="checkbox" style="margin-bottom: 1rem">
                <input v-model="form.published" type="checkbox" />
                Publicado
            </label>
            <button class="button" type="submit" :disabled="form.processing">Guardar</button>
        </form>
    </AdminLayout>
</template>
