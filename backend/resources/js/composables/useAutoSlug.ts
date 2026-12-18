import { ref, watch } from 'vue';

export function slugify(value: string) {
    return value
        .normalize('NFD')
        .replace(/[\u0300-\u036f]/g, '')
        .toLowerCase()
        .replace(/[^a-z0-9]+/g, '-')
        .replace(/^-+|-+$/g, '');
}

/**
 * Keeps `form.slug` in sync with `form.title` until the slug is edited by hand.
 * Pass the existing slug when editing so a published URL never changes by accident.
 */
export function useAutoSlug(form: { title: string; slug: string }, existingSlug = '') {
    const touched = ref(Boolean(existingSlug));

    watch(
        () => form.title,
        (title) => {
            if (!touched.value) {
                form.slug = slugify(title);
            }
        },
    );

    return { markTouched: () => (touched.value = true) };
}
