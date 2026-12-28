// SPDX-License-Identifier: MIT
// Ask a resolver where an identifier leads, then CiteAs how to cite it. Requests carry the identifier and nothing else.
const [resolver, value, cite] = __acornArgs;
const ask = async (url) => {
    try {
        const response = await fetch(url, { credentials: 'omit', referrerPolicy: 'no-referrer', signal: AbortSignal.timeout(30000) });
        return { status: response.status, body: await response.json().catch(() => null) };
    } catch {
        return { status: 0, body: null };
    }
};
const path = value.split('/').map(encodeURIComponent).join('/');
const handle = resolver ? await ask(resolver + '/api/handles/' + path + '?type=URL') : null;
// CiteAs makes up a placeholder for an identifier that is not registered, so it is asked only about the others.
const citeas = cite && handle?.status !== 404 ? await ask('https://api.citeas.org/product/' + encodeURIComponent(cite)) : null;
if (citeas?.body) citeas.body = { citations: citeas.body.citations, title: citeas.body.metadata?.title };
return { citeas, handle };
