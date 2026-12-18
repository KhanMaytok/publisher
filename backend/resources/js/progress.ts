export function isRead(novel: string, chapter: string) {
    try {
        return localStorage.getItem(`publisher:${novel}:${chapter}`) === 'read';
    } catch {
        return false;
    }
}

export function markRead(novel: string, chapter: string) {
    try {
        localStorage.setItem(`publisher:${novel}:${chapter}`, 'read');
    } catch {
        // Chapter navigation still works when storage is unavailable.
    }
}
