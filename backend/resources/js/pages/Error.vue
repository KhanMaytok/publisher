<script setup lang="ts">
defineProps<{ error: { status: number; message: string } }>();
</script>

<template>
    <main class="error-page">
        <div>
            <p class="status">{{ error.status }}</p>
            <p class="metadata">{{ error.message }}</p>
        </div>
    </main>
</template>
