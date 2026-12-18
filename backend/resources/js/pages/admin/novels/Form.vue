<script setup lang="ts">
import { ref } from 'vue';
import { Link, useForm } from '@inertiajs/vue3';

import AdminLayout from '../../../layouts/AdminLayout.vue';
import { useAutoSlug } from '../../../composables/useAutoSlug';

interface NovelDetail {
    id: number;
    slug: string;
    title: string;
    summary: string;
    cover: string;
    position: number;
    published: boolean;
}

const props = defineProps<{ novel?: NovelDetail; next_position?: number }>();

const form = useForm({
    title: props.novel?.title ?? '',
    slug: props.novel?.slug ?? '',
    summary: props.novel?.summary ?? '',
    position: props.novel?.position ?? props.next_position ?? 0,
    published: props.novel?.published ?? true,
    cover: null as File | null,
});

const { markTouched } = useAutoSlug(form, props.novel?.slug);

const coverInput = ref<HTMLInputElement | null>(null);

function onCover(event: Event) {
    form.cover = (event.target as HTMLInputElement).files?.[0] ?? null;
}

function submit() {
    const options = {
        forceFormData: true,
        onSuccess: () => {
            form.reset('cover');
            if (coverInput.value) {
                coverInput.value.value = '';
            }
        },
    };

    if (props.novel) {
        form.put(`/admin/novels/${props.novel.slug}`, options);
    } else {
        form.post('/admin/novels', options);
    }
}
</script>

<template>
    <AdminLayout>
        <div class="admin-head">
            <div>
                <h1>{{ novel ? 'Editar novela' : 'Nueva novela' }}</h1>
                <p class="metadata">{{ novel ? novel.slug : 'Se mostrará en el catálogo cuando esté publicada.' }}</p>
            </div>
            <Link class="button secondary" href="/admin/novels">Volver</Link>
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
                    <p class="hint">Se publicará en /novelas/{{ form.slug || '…' }}/</p>
                    <p v-if="form.errors.slug" class="error">{{ form.errors.slug }}</p>
                </div>
            </div>
            <div class="field">
                <label for="summary">Sinopsis</label>
                <textarea id="summary" v-model="form.summary"></textarea>
                <p v-if="form.errors.summary" class="error">{{ form.errors.summary }}</p>
            </div>
            <div class="field-row">
                <div class="field">
                    <label for="cover">Portada</label>
                    <input id="cover" ref="coverInput" type="file" accept="image/*" @change="onCover" />
                    <p class="hint">Imagen de hasta 5 MB. Se ajusta a 720×1080 y se convierte a WebP.</p>
                    <p v-if="form.errors.cover" class="error">{{ form.errors.cover }}</p>
                    <img v-if="novel" class="thumb" :src="novel.cover" alt="" style="width: 5rem; height: 7.5rem" />
                </div>
                <div class="field">
                    <label for="position">Orden</label>
                    <input id="position" v-model.number="form.position" type="number" min="0" />
                    <p v-if="form.errors.position" class="error">{{ form.errors.position }}</p>
                </div>
            </div>
            <label class="checkbox" style="margin-bottom: 1rem">
                <input v-model="form.published" type="checkbox" />
                Publicada
            </label>
            <button class="button" type="submit" :disabled="form.processing">Guardar</button>
        </form>
    </AdminLayout>
</template>
