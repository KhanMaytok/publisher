<script setup lang="ts">
import { Head, useForm } from '@inertiajs/vue3';

const form = useForm({
    email: '',
    password: '',
    remember: false,
});

function submit() {
    form.post('/login', {
        onFinish: () => form.reset('password'),
    });
}
</script>

<template>
    <Head>
        <title>Entrar · Publisher</title>
    </Head>
    <main class="login">
        <div class="panel">
            <h1>Entrar</h1>
            <p class="hint">Acceso para administrar las novelas.</p>
            <form style="margin-top: 1.25rem" @submit.prevent="submit">
                <div class="field">
                    <label for="email">Correo</label>
                    <input id="email" v-model="form.email" type="email" autocomplete="username" autofocus />
                    <p v-if="form.errors.email" class="error">{{ form.errors.email }}</p>
                </div>
                <div class="field">
                    <label for="password">Contraseña</label>
                    <input id="password" v-model="form.password" type="password" autocomplete="current-password" />
                    <p v-if="form.errors.password" class="error">{{ form.errors.password }}</p>
                </div>
                <label class="checkbox" style="margin-bottom: 1rem">
                    <input v-model="form.remember" type="checkbox" />
                    Recordarme
                </label>
                <button class="button" type="submit" :disabled="form.processing">Entrar</button>
            </form>
        </div>
    </main>
</template>
