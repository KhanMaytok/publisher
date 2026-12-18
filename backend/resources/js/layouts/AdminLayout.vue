<script setup lang="ts">
import { computed } from 'vue';
import { Link, usePage } from '@inertiajs/vue3';

const page = usePage();
const toast = computed(() => page.flash.toast);
const onNovels = computed(() => page.url.startsWith('/admin/novels'));
</script>

<template>
    <header class="masthead shell">
        <Link href="/admin/novels" class="wordmark">Publisher<span aria-hidden="true"></span></Link>
        <nav class="admin-nav">
            <Link href="/admin/novels" :aria-current="onNovels ? 'page' : undefined">Novelas</Link>
            <Link href="/" target="_blank">Ver sitio</Link>
            <Link href="/admin/logout" method="post" as="button" class="button small secondary">Salir</Link>
        </nav>
    </header>
    <main class="admin shell">
        <slot />
    </main>
    <p v-if="typeof toast === 'string'" class="toast" role="status">{{ toast }}</p>
</template>
