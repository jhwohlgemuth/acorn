// SPDX-License-Identifier: MIT
// Keep a presentation's HTML where `presentation.html` in a new tab can read it, and return the identifier that tab asks for.
// Only the latest few are kept, so an open tab can reload its deck without old decks filling the storage.
const [html, isolated] = __acornArgs;
const kept = 4;
const settled = (request) => new Promise((resolve, reject) => {
    request.onsuccess = () => resolve(request.result);
    request.onerror = () => reject(request.error);
});
try {
    const opening = indexedDB.open('acorn.presentations.v1', 1);
    opening.onupgradeneeded = () => opening.result.createObjectStore('decks', { keyPath: 'id' });
    const database = await settled(opening);
    try {
        const id = crypto.getRandomValues(new Uint32Array(3)).reduce((text, part) => text + part.toString(16).padStart(8, '0'), '');
        const transaction = database.transaction('decks', 'readwrite');
        const decks = transaction.objectStore('decks');
        const saved = new Promise((resolve, reject) => {
            transaction.oncomplete = () => resolve();
            transaction.onabort = transaction.onerror = () => reject(transaction.error);
        });
        decks.put({ created: Date.now(), html, id, isolated });
        const all = decks.getAll();
        all.onsuccess = () => all.result.sort((left, right) => right.created - left.created).slice(kept).forEach((deck) => decks.delete(deck.id));
        await saved;
        return { Ok: id };
    } finally { database.close(); }
} catch (error) {
    return { Err: String(error?.message || error) };
}
