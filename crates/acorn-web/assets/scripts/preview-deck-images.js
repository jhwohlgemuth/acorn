// SPDX-License-Identifier: MIT
// The `data:` URLs of stored lead images for thumbnails, with photos reduced to `width` pixels so several previews stay small.
// SVG images stay as they are: Rust decides whether a presentation may show them.
const [images, width] = __acornArgs;
const reduce = async (source) => {
    if (!/^data:image\/(?:jpeg|png|webp);/.test(source)) return source;
    const image = new Image();
    image.src = source;
    try { await image.decode(); } catch { return source; }
    const scale = width / image.naturalWidth;
    if (scale >= 1) return source;
    const canvas = document.createElement('canvas');
    canvas.width = width;
    canvas.height = Math.max(1, Math.round(image.naturalHeight * scale));
    canvas.getContext('2d').drawImage(image, 0, 0, canvas.width, canvas.height);
    return canvas.toDataURL('image/webp', 0.8);
};
const inlined = await (window.acornAssets?.inline(images) ?? images);
return Object.fromEntries(await Promise.all(Object.entries(inlined).map(async ([path, source]) => [path, await reduce(source)])));
