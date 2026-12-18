<script setup lang="ts">
import { Head, Link, usePage } from '@inertiajs/vue3';

defineProps<{ title?: string }>();

const page = usePage();
</script>

<template>
    <Head>
        <title>{{ title ? `${title} · Publisher` : 'Publisher' }}</title>
    </Head>
    <header class="masthead shell">
        <Link href="/" class="wordmark">Publisher<span aria-hidden="true"></span></Link>
        <Link href="/" class="catalog-link" :aria-current="page.url === '/' ? 'page' : undefined">Catálogo</Link>
    </header>
    <main><slot /></main>
</template>
