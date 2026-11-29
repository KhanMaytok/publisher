export function isRead(chapter: string) {
  try {
    return localStorage.getItem(`publisher:la-ultima-marea:${chapter}`) === 'read';
  } catch {
    return false;
  }
}

export function markRead(chapter: string) {
  try {
    localStorage.setItem(`publisher:la-ultima-marea:${chapter}`, 'read');
  } catch {
    // Chapter navigation still works when storage is unavailable.
  }
}
