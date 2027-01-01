// SPDX-License-Identifier: MIT
try {
    if (!window.acornSkill) {
        await new Promise(resolve => window.addEventListener('acorn-effects-ready', resolve, { once: true }));
    }
    const [base, version, id, file] = __acornArgs;
    return { Ok: await window.acornSkill.read(base, version, id, file) };
} catch (error) {
    return { Err: error.message };
}
