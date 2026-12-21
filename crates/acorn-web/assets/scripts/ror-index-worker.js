// SPDX-License-Identifier: MIT
self.onmessage = async ({ data: { url, identifiers } }) => {
    try {
        const response = await fetch(url, { credentials: 'omit', redirect: 'error' });
        if (!response.ok) throw new Error('Local registry unavailable');
        const bytes = await response.arrayBuffer();
        if (bytes.byteLength > 65536) throw new Error('Local registry manifest too large');
        const { shards, ...metadata } = JSON.parse(new TextDecoder().decode(bytes));
        if (!Array.isArray(shards) || !shards.every((prefix) => /^0[a-z0-9]{2}$/.test(prefix))) throw new Error('Invalid local registry manifest');
        const requested = [...new Set(identifiers.map((id) => id.slice('https://ror.org/'.length, 'https://ror.org/'.length + 3)))].filter((prefix) => shards.includes(prefix));
        const entries = await Promise.all(requested.map(async (prefix) => {
            const shardUrl = `${url.slice(0, url.lastIndexOf('/'))}/ror-shards/${prefix}.json`;
            const shardResponse = await fetch(shardUrl, { credentials: 'omit', redirect: 'error' });
            if (!shardResponse.ok) throw new Error('Local registry shard unavailable');
            const shardBytes = await shardResponse.arrayBuffer();
            if (shardBytes.byteLength > 1048576) throw new Error('Local registry shard too large');
            return JSON.parse(new TextDecoder().decode(shardBytes));
        }));
        const selected = Object.fromEntries(identifiers.flatMap((id) => {
            const prefix = id.slice('https://ror.org/'.length, 'https://ror.org/'.length + 3);
            const shard = entries[requested.indexOf(prefix)];
            return shard && Object.hasOwn(shard, id) ? [[id, shard[id]]] : [];
        }));
        self.postMessage({ index: { ...metadata, organizations: selected } });
    } catch (error) {
        self.postMessage({ error: String(error) });
    }
};
