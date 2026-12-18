import '../css/app.css';
import { createInertiaApp, router } from '@inertiajs/vue3';
import type { DefineComponent } from 'vue';

const pages = import.meta.glob<DefineComponent>('./pages/**/*.vue');

void createInertiaApp({
    resolve: (name) => pages[`./pages/${name}.vue`](),
    serverHead: true,
    progress: {
        color: '#F53003',
    },
});

if (import.meta.env.DEV && typeof document !== 'undefined') {
    document.addEventListener('laravel:restarted', (event) => {
        event.preventDefault();
        router.reload();
    });
}
