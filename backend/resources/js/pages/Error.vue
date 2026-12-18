<script setup lang="ts">
import { Link } from '@inertiajs/vue3';

defineProps<{ error: { status: number; message: string } }>();
</script>

<template>
    <main class="error-page">
        <div>
            <p class="status">{{ error.status }}</p>
            <p class="metadata">{{ error.message }}</p>
            <Link href="/" class="button secondary" style="margin-top: 1.25rem">Volver al catálogo</Link>
        </div>
    </main>
</template>
