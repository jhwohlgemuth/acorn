// Keep file, files and total in step with FILE_LIMIT, FILE_COUNT and TOTAL_LIMIT in src/session.rs.
const remoteLimits = { batch: 50, concurrency: 6, entries: 100000, file: 16 * 1024 * 1024, files: 10000, gitlabConcurrency: 2, idle: 90000, listing: 64 * 1024 * 1024, total: 256 * 1024 * 1024 };
class RemoteAccessError extends Error {}
class RemoteSizeError extends Error {}
class RemoteTransportError extends Error {
    constructor(message, diagnostic) {
        super(message);
        this.diagnostic = diagnostic;
        this.name = "RemoteTransportError";
    }
}
function createBucketHistory(storage = () => window.localStorage) {
    const key = "acorn.bucket-history.v1";
    const read = () => {
        try {
            const saved = JSON.parse(storage().getItem(key));
            return { repositories: recent(saved?.repositories), refs: recent(saved?.refs) };
        } catch { return { repositories: [], refs: [] }; }
    };

    const recent = (values) => [...new Set((Array.isArray(values) ? values : []).filter((value) => typeof value === "string" && value.length <= 2048).map((value) => value.trim()).filter(Boolean))].slice(0, 20);
    return {
        clear() { try { storage().removeItem(key); return true; } catch { return false; } },
        read,
        remember(input, branch) {
            const saved = read();
            const next = { repositories: recent([input, ...saved.repositories]), refs: recent([branch, ...saved.refs]) };
            try { storage().setItem(key, JSON.stringify(next)); } catch { /* History is optional when storage is unavailable or full. */ }
        },
    };
}
function createRemoteFileLoader(fetcher = fetch) {
    let active;
    return {
        cancel() { active?.abort(); active = undefined; },
        async load(input, maximum, workspaceFile = false) {
            window.acornWorkspace?.cancel?.();
            active?.abort();
            const controller = new AbortController();
            active = controller;
            const timeout = setTimeout(() => controller.abort(), 30000);
            try {
                const file = await loadRemoteFile(input, maximum, controller.signal, fetcher, workspaceFile);
                controller.signal.throwIfAborted();
                if (workspaceFile && !window.acornWorkspace.validPath(file.path)) throw new Error("Choose a CFF, JSON, JSON-LD, RDF/XML, Turtle, YAML, Markdown, text or supported image file for this workspace.");
                return file;
            } catch (error) {
                const message = controller.signal.aborted ? "File download cancelled or timed out." : error instanceof TypeError ? "Could not fetch this file. Check the URL and network connection; the server must allow browser access (CORS). You can download the file and choose it locally instead." : error.message;
                throw new Error(`${message} Current content is unchanged.`);
            } finally { clearTimeout(timeout); if (active === controller) active = undefined; }
        },
    };
}
function createRemoteLoader() {
    let active;
    const credentials = createRepositoryCredentials();
    const file = createRemoteFileLoader();
    const history = createBucketHistory();
    const credentialContext = (input) => {
        try {
            const source = parseRemoteBucket(input);
            const host = source.credentialHost;
            return { host, kind: source.kind, saved: Boolean(credentials.read(source.kind, host)) };
        } catch { return { host: "", kind: "", saved: false }; }
    };
    return {
        cancel() { active?.abort(); active = undefined; file.cancel(); },
        clearData() { const historyCleared = history.clear(); const credentialCleared = credentials.clear(); return historyCleared && credentialCleared; },
        credentialContext,
        file,
        history,
        credentialStatus(input = "") {
            if (input.trim()) {
                const context = credentialContext(input);
                return context.saved ? context.host : "";
            }
            const hosts = credentials.hosts();
            return hosts.length > 1 ? `${hosts.length} repository hosts` : hosts[0] || "";
        },
        clearCredential(input = "") {
            if (!input.trim()) return credentials.clear();
            const context = credentialContext(input);
            return context.host ? credentials.clear(context.kind, context.host) : false;
        },
        setCredential(input, token) {
            const cleaned = token.trim();
            if (!cleaned || cleaned.length > 4096 || /[\r\n]/.test(cleaned)) throw new Error("Enter a valid token.");
            const context = credentialContext(input);
            if (!context.host) throw new Error("Enter a valid repository URL before saving a token.");
            credentials.set(context.kind, context.host, cleaned);
            return context.host;
        },
        async load(input, branch, onProgress = () => {}, scope = "bucket") {
            window.acornWorkspace.cancel();
            const controller = new AbortController();
            active = controller;
            // Abort only when the load stalls, so large buckets are not cut off by a fixed deadline.
            let timeout;
            const arm = () => { clearTimeout(timeout); timeout = setTimeout(() => controller.abort(), remoteLimits.idle); };
            arm();
            let token = "";
            try {
                const parsed = parseRemoteBucket(input, branch);
                const source = scope === "wiki" ? wikiBucketSource(parsed) : scope === "acre" ? acreBucketSource(parsed) : parsed;
                history.remember(input, branch);
                const host = source.credentialHost;
                token = credentials.read(source.kind, host)?.token || "";
                return await loadRemoteBucket(source, controller.signal, fetch, token, progress => {
                    if (active === controller && !controller.signal.aborted) { arm(); onProgress(progress); }
                });
            }
            catch (error) {
                const message = controller.signal.aborted ? "Remote load cancelled or stalled without progress. Your previous session is unchanged." : error instanceof TypeError ? "Could not load this repository. Check the URL, network connection and the server’s CORS settings." : error instanceof SyntaxError ? "The repository returned invalid data." : error.message;
                const redacted = token ? message.replaceAll(token, "[redacted]") : message;
                if (error instanceof RemoteTransportError && !controller.signal.aborted) throw new RemoteTransportError(redacted, error.diagnostic);
                throw new Error(redacted);
            }
            finally { clearTimeout(timeout); if (active === controller) active = undefined; }
        },
    };
}
function createRepositoryCredentials(storage = () => window.sessionStorage, secure = () => window.isSecureContext) {
    const key = "acorn.repository-credentials.v2";
    const legacyKey = "acorn.repository-credential.v1";
    const read = () => {
        if (!secure()) return [];
        try {
            const value = JSON.parse(storage().getItem(key));
            const saved = value?.schema === 2 && Array.isArray(value.credentials) ? value.credentials : [];
            return saved
                .filter((credential) => ["github", "gitlab"].includes(credential?.kind)
                    && typeof credential?.host === "string" && credential.host.length > 0 && credential.host.length <= 255
                    && typeof credential?.token === "string" && credential.token.length > 0 && credential.token.length <= 4096 && !/[\r\n]/.test(credential.token))
                .map((credential) => ({ kind: credential.kind, host: credential.host.toLowerCase(), token: credential.token }));
        } catch { return []; }
    };
    const write = (credentials) => {
        if (!secure()) throw new Error("Repository tokens require a secure browser context.");
        try {
            const target = storage();
            if (credentials.length) target.setItem(key, JSON.stringify({ schema: 2, credentials }));
            else target.removeItem(key);
            target.removeItem(legacyKey);
        } catch { throw new Error("Session storage is unavailable. Repository token was not saved."); }
    };
    return {
        clear(kind = "", host = "") {
            try {
                const target = storage();
                if (!kind || !host) {
                    target.removeItem(key);
                    target.removeItem(legacyKey);
                    return true;
                }
                if (!secure()) return false;
                const current = read();
                const remaining = current.filter((credential) => credential.kind !== kind || credential.host !== host.toLowerCase());
                if (remaining.length === current.length) return false;
                write(remaining);
                return true;
            } catch { return false; }
        },
        hosts() { return [...new Set(read().map((credential) => credential.host))].sort(); },
        read(kind, host) { return read().find((credential) => credential.kind === kind && credential.host === host.toLowerCase()) || null; },
        set(kind, host, token) {
            const normalized = host.toLowerCase();
            const credential = { kind, host: normalized, token };
            const next = [...read().filter((saved) => saved.kind !== kind || saved.host !== normalized), credential]
                .sort((left, right) => left.kind.localeCompare(right.kind) || left.host.localeCompare(right.host));
            write(next);
            return credential;
        },
    };
}
async function loadRemoteBucket(source, signal, fetcher = fetch, token = "", onProgress = () => {}) {
    let base = source.kind === "github" ? `${source.origin}/repos/${source.project.split("/").map(encodeURIComponent).join("/")}` : `${source.origin}/api/v4/projects/${encodeURIComponent(source.project)}`;
    const json = async (path) => JSON.parse(new TextDecoder("utf-8", { fatal: true }).decode((await request(path)).bytes));

    const request = async (path, maximum = remoteLimits.listing, body = undefined, label = "") => {
        signal.throwIfAborted();
        const anonymous = body ? { Accept: "application/json", "Content-Type": "application/json" } : { Accept: "application/json" };
        const headers = token ? { ...anonymous, Authorization: `Bearer ${token}` } : anonymous;
        const step = !path ? "project details" : path.includes("/commits/") ? "the commit" : path.includes("/trees/") || path.startsWith("/repository/tree?") ? "the file listing" : label || (body ? "batched repository files" : "a repository file");
        const url = body ? `${source.origin}/api/graphql` : base + path;
        const method = body ? "POST" : "GET";
        const provider = source.kind === "gitlab" ? "GitLab" : "GitHub";
        try {
            const response = await fetcher(url, { body, method, signal, credentials: "omit", redirect: "follow", referrerPolicy: "no-referrer", headers });
            if (response.url && new URL(response.url).origin !== source.origin) throw new Error(`Repository request for ${step} redirected to another host. Use a repository URL on its final HTTPS host.`);
            if (response.status === 401) {
                const scope = source.kind === "gitlab" ? "read_api" : "Contents read";
                throw new RemoteAccessError(token
                    ? `${provider} rejected the configured token (401) while reading ${step}. Check that the token is active, has ${scope}, and its owner can access this project.`
                    : `${provider} requires authentication (401) while reading ${step}. Save a repository token in this tab.`);
            }
            if (response.status === 403) {
                throw new RemoteAccessError(`${provider} denied access (403) while reading ${step}. Check the token scope and repository access, or ask the provider administrator about access policy.`);
            }
            return { bytes: await readRemoteBytes(response, maximum), link: response.headers.get("link") };
        } catch (error) {
            if (error?.name === "TypeError") {
                let classification = "host-unreachable";
                if (token) {
                    try {
                        await fetcher(url, { body, method, signal, credentials: "omit", redirect: "follow", referrerPolicy: "no-referrer", headers: anonymous });
                        classification = "authenticated-request-blocked";
                    } catch (probeError) {
                        if (probeError?.name !== "TypeError") classification = "unknown";
                    }
                }
                const host = new URL(source.origin).host;
                const diagnostic = {
                    classification,
                    host,
                    origin: window.location?.origin || "unknown",
                    provider,
                    stage: step.charAt(0).toUpperCase() + step.slice(1),
                    tokenConfigured: Boolean(token),
                };
                const reason = classification === "authenticated-request-blocked"
                    ? `${provider} is reachable, but the browser blocked the authenticated request.`
                    : `the browser could not reach ${host}. A VPN requirement, network security gateway, or CORS policy may be responsible.`;
                const credential = token
                    ? "A saved token was configured for this request. The browser may have blocked the request before transmitting it."
                    : "No repository token was configured for this request.";
                throw new RemoteTransportError(`Could not load ${step}: ${reason} ${credential}`, diagnostic);
            }
            throw error;
        }
    };
    onProgress({ stage: "Reading repository details…" });
    // GitLab discovery and contents share one GraphQL URL, so token loads need a single CORS preflight and few requests overall.
    const discovered = source.kind === "gitlab" ? await discoverGitLab(source, (body, label) => request("/api/graphql", remoteLimits.listing, body, label), (page) => onProgress({ stage: `Listing repository files · page ${page}…` })) : undefined;
    if (discovered) base = `${source.origin}/api/v4/projects/${discovered.id}`;
    const discoverRest = async () => {
        const repository = await json("");
        if (source.kind === "gitlab" && Number.isSafeInteger(repository.id) && repository.id > 0) base = `${source.origin}/api/v4/projects/${repository.id}`;
        const ref = source.ref || repository.default_branch;
        if (!ref) throw new Error("This repository has no default branch.");
        onProgress({ stage: "Resolving the loaded revision…" });
        const commit = await json(`${source.kind === "github" ? "/commits/" : "/repository/commits/"}${encodeURIComponent(ref)}`);
        const revision = source.kind === "github" ? commit.sha : commit.id;
        if (!/^[a-f0-9]{40,64}$/i.test(revision || "")) throw new Error("Repository returned an invalid revision.");
        let entries = [];
        onProgress({ stage: "Listing repository files…" });
        if (source.kind === "github") {
            const tree = await json(`/git/trees/${revision}?recursive=1`);
            if (tree.truncated || !Array.isArray(tree.tree) || tree.tree.length > remoteLimits.entries) throw new Error("Repository listing is too large. Load a smaller repository or a local folder.");
            entries = tree.tree;
        } else if (source.file) {
            entries = [{ path: source.path, type: "blob" }];
        } else {
            let pageToken = "";
            const pages = Math.ceil(remoteLimits.entries / 100) + 1;
            for (let page = 1; page <= pages; page += 1) {
                onProgress({ stage: `Listing repository files · page ${page}…` });
                const cursor = pageToken ? `&page_token=${encodeURIComponent(pageToken)}` : "";
                let listing;
                try { listing = await request(`/repository/tree?recursive=true&pagination=keyset&per_page=100&ref=${revision}&path=${encodeURIComponent(source.path)}${cursor}`); }
                catch (error) {
                    if (error instanceof RemoteTransportError) throw new RemoteTransportError(`${error.message} Listing page ${page}.`, error.diagnostic);
                    throw error;
                }
                const batch = JSON.parse(new TextDecoder("utf-8", { fatal: true }).decode(listing.bytes));
                if (!Array.isArray(batch)) throw new Error("Invalid repository listing.");
                entries.push(...batch);
                if (entries.length > remoteLimits.entries) throw new Error("Folder contains too many entries. Choose a smaller folder.");
                const next = nextGitLabPageToken(listing.link, source.origin);
                if (!next) break;
                if (page === pages || next === pageToken) throw new Error("Repository listing exceeds the page limit or returned a repeated cursor.");
                pageToken = next;
            }
        }
        return { entries, revision };
    };
    const { entries, revision } = discovered || await discoverRest();
    const inside = (path) => !source.path || path === source.path || (!source.file && path.startsWith(source.path + "/"));
    const candidates = entries.filter((entry) => entry.type === "blob" && entry.mode !== "120000" && typeof entry.path === "string" && inside(entry.path));
    const reasons = { unsupported: 0, fileLimit: 0, invalidContent: 0, unavailable: 0, totalLimit: 0 };
    const rejected = [];
    const accepted = candidates.filter((entry) => {
        if (!source.acre && !window.acornWorkspace.validPath(entry.path)) { reasons.unsupported += 1; return false; }
        if (entry.size !== undefined && entry.size > remoteLimits.file) { reasons.fileLimit += 1; rejected.push({ path: entry.path, reason: "larger than 16 MiB" }); return false; }
        return true;
    }).sort((a, b) => a.path.localeCompare(b.path));
    if (accepted.length > remoteLimits.files) throw new Error(`More than ${remoteLimits.files.toLocaleString("en-US")} supported files. Choose a smaller folder.`);
    const slots = Array.from({ length: accepted.length });
    let skipped = candidates.length - accepted.length;
    let unavailable = 0;
    let failedRequest;
    let total = 0;
    let completed = 0;
    const report = () => onProgress({ stage: "Downloading research files", completed, total: accepted.length, bytes: total });
    const reject = (path, error) => {
        skipped += 1;
        if (error instanceof RemoteTransportError) { unavailable += 1; reasons.unavailable += 1; failedRequest ??= error; rejected.push({ path, reason: "download unavailable" }); }
        else if (error.message.includes("stored total")) { reasons.totalLimit += 1; rejected.push({ path, reason: "exceeds the 256 MiB stored total" }); }
        else { reasons.fileLimit += 1; rejected.push({ path, reason: "larger than 16 MiB" }); }
    };
    const store = (entry, index, bytes) => {
        if (bytes.byteLength > remoteLimits.file) throw new RemoteSizeError("Repository file exceeds the size limit.");
        const binary = window.acornWorkspace.assetMime(entry.path);
        let content;
        try { content = binary ? window.acornWorkspace.assetContent(entry.path, bytes) : new TextDecoder("utf-8", { fatal: true }).decode(bytes); }
        catch {
            skipped += 1;
            reasons.invalidContent += 1;
            rejected.push({ path: entry.path, reason: binary === "application/pdf" ? "not a PDF document" : binary ? "not a PNG, JPEG or WebP image" : "not UTF-8 text" });
        }
        if (content !== undefined) {
            const storedBytes = binary ? content.length : bytes.byteLength;
            if (total + storedBytes > remoteLimits.total) throw new RemoteSizeError("Repository exceeds the stored total size limit.");
            total += storedBytes;
            slots[index] = { path: entry.path, content };
        }
    };
    report();
    const batched = source.kind === "gitlab" ? await readGitLabBatches(accepted.map((entry) => entry.path), source.project, revision, (body, maximum) => request("/api/graphql", maximum, body), (batch, batches) => onProgress({ stage: `Downloading research files · batch ${batch} of ${batches}`, completed, total: accepted.length, bytes: total })) : { contents: new Map(), oversized: new Set() };
    failedRequest = batched.failure;
    const download = async (entry, index) => {
        let bytes = batched.contents.get(entry.path);
        if (!bytes && source.kind === "github") {
            if (!/^[a-f0-9]{40,64}$/i.test(entry.sha || "")) throw new Error("Invalid repository file identity.");
            const blob = JSON.parse(new TextDecoder().decode((await request(`/git/blobs/${entry.sha}`, remoteLimits.file * 2)).bytes));
            if (blob.encoding !== "base64" || typeof blob.content !== "string") throw new Error("Unsupported repository file encoding.");
            bytes = Uint8Array.from(atob(blob.content.replace(/\s/g, "")), (char) => char.charCodeAt(0));
        } else if (!bytes) {
            try {
                bytes = (await request(`/repository/files/${encodeURIComponent(entry.path)}/raw?ref=${revision}&lfs=true`, remoteLimits.file)).bytes;
            } catch (error) {
                if (error instanceof RemoteTransportError && /^[a-f0-9]{40,64}$/i.test(entry.id || "")) bytes = (await request(`/repository/blobs/${entry.id}/raw`, remoteLimits.file)).bytes;
                else throw error;
            }
        }
        store(entry, index, bytes);
    };
    // Once a request fails before a response is visible, later files are reported unavailable instead of requested, so a blocking gateway is not hit again.
    const settle = async (entry, index) => {
        try {
            if (batched.oversized.has(entry.path)) throw new RemoteSizeError("Repository file exceeds the size limit.");
            if (failedRequest && !batched.contents.has(entry.path)) throw failedRequest;
            await download(entry, index);
        } catch (error) {
            if (error instanceof RemoteSizeError || error instanceof RemoteTransportError) reject(entry.path, error);
            else throw error;
        } finally {
            completed += 1;
            if (!signal.aborted) report();
        }
    };
    // A small worker pool keeps large buckets fast without flooding the repository API.
    let cursor = 0;
    const worker = async () => {
        while (cursor < accepted.length) {
            signal.throwIfAborted();
            const index = cursor;
            cursor += 1;
            await settle(accepted[index], index);
        }
    };
    const concurrency = source.kind === "gitlab" ? remoteLimits.gitlabConcurrency : remoteLimits.concurrency;
    await Promise.all(Array.from({ length: Math.min(concurrency, accepted.length) }, worker));
    const files = slots.filter(Boolean);
    rejected.sort((a, b) => a.path.localeCompare(b.path));
    signal.throwIfAborted();
    if (!files.length) throw failedRequest || new Error("No supported research files found at this location.");
    return { files, skipped, unavailable, reasons, rejected, reference: source.ref, file: source.file, source: { kind: source.kind, host: new URL(source.origin).host, project: source.project, path: source.path, revision } };
}
async function loadRemoteFile(input, maximum, signal, fetcher = fetch, workspaceFile = false) {
    const url = parseFileUrl(input);
    if (!Number.isSafeInteger(maximum) || maximum < 1 || maximum > remoteLimits.file) throw new Error("Invalid file size limit.");
    signal.throwIfAborted();
    const response = await fetcher(url.href, { signal, credentials: "omit", redirect: "follow", referrerPolicy: "no-referrer" });
    if (!response.ok) throw new Error(`Could not load this file (HTTP ${response.status}). Check the URL and access permissions.`);
    if (response.url) parseFileUrl(response.url);
    const bytes = await readRemoteBytes(response, maximum);
    signal.throwIfAborted();
    const name = decodeURIComponent(url.pathname.split("/").pop() || "download.txt");
    // oxlint-disable-next-line no-control-regex -- Remote file names must reject control characters.
    const path = !name || name === "." || name === ".." || /[\\/\x00-\x1f\x7f]/.test(name) ? "download.txt" : name;
    const extension = /json/i.test(response.headers.get("content-type") || "") ? ".json" : /yaml/i.test(response.headers.get("content-type") || "") ? ".yaml" : ".txt";
    const resolved = path.includes(".") ? path : path + extension;
    let content;
    if (workspaceFile && window.acornWorkspace.imageMime(resolved)) content = window.acornWorkspace.imageContent(resolved, bytes);
    else {
        try { content = new TextDecoder("utf-8", { fatal: true }).decode(bytes); }
        catch { throw new Error("Choose a UTF-8 text file."); }
    }
    return { path: resolved, content };
}
function nextGitLabPageToken(link, origin) {
    const next = link?.split(",").find((part) => /;\s*rel\s*=\s*(?:"next"|next)(?:\s*;|\s*$)/i.test(part));
    const address = next?.match(/<([^>]+)>/)?.[1];
    let url;
    try { url = address && new URL(address, origin); } catch { throw new Error("Repository returned an invalid listing cursor."); }
    const token = url?.searchParams.get("page_token");
    if (next && (!url || url.origin !== origin || !url.pathname.endsWith("/repository/tree") || !token || token.length > 4096)) throw new Error("Repository returned an invalid listing cursor.");
    return token || "";
}
function parseFileUrl(input) {
    let url;
    try { url = new URL(input.trim()); } catch { throw new Error("Enter a complete HTTPS file URL."); }
    if (url.protocol !== "https:" || url.username || url.password) throw new Error("Use an HTTPS file URL without embedded credentials.");
    url.hash = "";
    if (["github.com", "www.github.com"].includes(url.hostname)) {
        const parts = url.pathname.split("/");
        if (parts[3] !== "blob" || parts.length < 6) throw new Error("Use a GitHub file link containing /blob/ or a raw file URL.");
        url.hostname = "raw.githubusercontent.com";
        parts.splice(3, 1);
        url.pathname = parts.join("/");
    } else if (url.pathname.includes("/-/blob/")) {
        url.pathname = url.pathname.replace("/-/blob/", "/-/raw/");
    }
    return url;
}
function parseRemoteBucket(input, branch = "") {
    const value = input.trim();
    const url = new URL(/^[\w.-]+\/[\w.-]+$/.test(value) ? `https://github.com/${value}` : value);
    if (url.protocol !== "https:" || url.username || url.password || url.search || url.hash || url.port || !url.hostname.includes(".") || /^(localhost|127\.|10\.|192\.168\.|169\.254\.|172\.(1[6-9]|2\d|3[01])\.)/.test(url.hostname) || url.hostname.startsWith("[")) throw new Error("Use a public HTTPS GitHub or GitLab repository URL without credentials or query parameters.");
    const parts = url.pathname.split("/").filter(Boolean).map(decodeURIComponent);
    // oxlint-disable-next-line no-control-regex -- Remote repository paths must reject control characters.
    if (parts.some((part) => !part || part === "." || part === ".." || /[\\\x00-\x1f\x7f]/.test(part))) throw new Error("Invalid repository path.");
    const github = url.hostname === "github.com" || url.hostname === "www.github.com";
    const marker = github ? 2 : parts.indexOf("-");
    const project = (marker < 0 ? parts : parts.slice(0, marker)).join("/").replace(/\.git$/, "");
    if ((github && parts.length < 2) || (!github && project.split("/").length < 2)) throw new Error("Include the repository owner or GitLab group and project.");
    const route = marker < 0 ? [] : parts.slice(marker);
    if (!github && route[0] === "-") route.shift();
    if (route.length && !["tree", "blob", "raw"].includes(route[0])) throw new Error("Use a repository, folder (tree), or file (blob) URL.");
    const tail = route.slice(1);
    const requested = branch.trim();
    const refParts = requested.split("/");
    const consumed = requested && refParts.every((part, i) => tail[i] === part) ? refParts.length : 1;
    const ref = requested || tail[0] || "";
    const path = tail.slice(consumed).join("/");
    if (route.length && !tail.length) throw new Error("The URL is missing its branch or revision.");
    return { kind: github ? "github" : "gitlab", credentialHost: github ? "github.com" : url.host.toLowerCase(), origin: github ? "https://api.github.com" : url.origin, project, ref, path, file: ["blob", "raw"].includes(route[0]) };
}
// ACRE scope reads one configuration file, whose buckets the workspace previews before loading any of them.
function acreBucketSource(source) {
    if (!source.file) throw new Error("ACRE needs a file URL (…/blob/… or …/-/blob/…), not a repository or folder URL.");
    if (!/\.(json|jsonc|ya?ml|toml|ron)$/i.test(source.path)) throw new Error("Choose an ACRE configuration file ending in .json, .jsonc, .yaml, .yml, .toml or .ron.");
    return { ...source, acre: true };
}
// Wiki scope loads only the `.wiki` folder at the target, so the bucket records it as its path and a refresh keeps the scope.
function wikiBucketSource(source) {
    if (source.file) throw new Error("Wiki only needs a repository or folder URL, not a file URL.");
    const parts = source.path.split("/").filter(Boolean);
    return parts.at(-1) === ".wiki" ? source : { ...source, path: [...parts, ".wiki"].join("/") };
}
async function readRemoteBytes(response, maximum) {
    if (!response.ok) throw new Error(response.status === 429 || response.status === 403 ? "Access denied or API rate limit reached. Try later or choose a smaller public folder." : response.status === 404 ? "Repository, branch or path not found. If it is private, save a repository token." : `Repository request failed (${response.status}).`);
    if (Number(response.headers.get("content-length")) > maximum) throw new RemoteSizeError("Remote response exceeds the size limit. Choose a smaller folder or file.");
    const reader = response.body.getReader();
    const chunks = [];
    let size = 0;
    try {
        while (true) {
            const { done, value } = await reader.read();
            if (done) break;
            size += value.byteLength;
            if (size > maximum) throw new RemoteSizeError("Remote response exceeds the size limit. Choose a smaller folder or file.");
            chunks.push(value);
        }
    } finally { await reader.cancel(); }
    const bytes = new Uint8Array(size);
    let offset = 0;
    for (const chunk of chunks) { bytes.set(chunk, offset); offset += chunk.byteLength; }
    return bytes;
}
// Reads the project, pinned commit and recursive listing through GraphQL, or returns undefined so REST discovery runs when GraphQL cannot answer.
async function discoverGitLab(source, post, onPage = () => {}) {
    const query = "query($project: ID!, $ref: String!, $path: String, $after: String, $listing: Boolean!) { project(fullPath: $project) { id repository { rootRef commit(ref: $ref) { sha } tree(ref: $ref, path: $path, recursive: true) @include(if: $listing) { blobs(first: 100, after: $after) { pageInfo { hasNextPage endCursor } nodes { path mode type } } } } } }";
    const read = async (ref, after, label) => {
        const body = JSON.stringify({ query, variables: { project: source.project, ref, path: source.path || null, after, listing: !source.file } });
        return JSON.parse(new TextDecoder("utf-8", { fatal: true }).decode((await post(body, label)).bytes))?.data?.project;
    };
    let discovered;
    try {
        const head = await read(source.ref || "HEAD", null, "project details");
        // Older GitLab versions may not resolve HEAD, so retry once with the reported default branch.
        const retry = !source.ref && !head?.repository?.commit && head?.repository?.rootRef;
        const first = retry ? await read(head.repository.rootRef, null, "project details") : head;
        const id = Number(/\/(\d+)$/.exec(first?.id || "")?.[1]);
        const revision = first?.repository?.commit?.sha;
        if (Number.isSafeInteger(id) && id > 0 && /^[a-f0-9]{40,64}$/i.test(revision || "")) {
            const entries = source.file ? [{ path: source.path, type: "blob" }] : [...(first.repository.tree?.blobs?.nodes || [])];
            let pageInfo = first.repository.tree?.blobs?.pageInfo;
            let page = 1;
            let stalled = false;
            while (pageInfo?.hasNextPage && !stalled && entries.length <= remoteLimits.entries) {
                page += 1;
                onPage(page);
                const next = await read(revision, pageInfo.endCursor, "the file listing");
                const following = next?.repository?.tree?.blobs?.pageInfo;
                entries.push(...(next?.repository?.tree?.blobs?.nodes || []));
                stalled = !following || following.endCursor === pageInfo.endCursor;
                pageInfo = following;
            }
            discovered = stalled ? undefined : { entries, id, revision };
        }
    } catch (error) {
        if (error instanceof RemoteTransportError || error instanceof RemoteAccessError || error?.name === "AbortError") throw error;
    }
    if (discovered && discovered.entries.length > remoteLimits.entries) throw new Error("Folder contains too many entries. Choose a smaller folder.");
    return discovered;
}
// GitLab returns many blobs per GraphQL request, so a gateway that rate-limits bursts sees a few requests instead of one per file.
async function readGitLabBatches(paths, project, revision, post, onProgress = () => {}) {
    const query = "query($project: ID!, $ref: String!, $text: [String!]!, $images: [String!]!) { project(fullPath: $project) { repository { text: blobs(ref: $ref, paths: $text) { nodes { path rawSize rawTextBlob } } images: blobs(ref: $ref, paths: $images) { nodes { path rawSize base64EncodedBlob } } } } }";
    const groups = Array.from({ length: Math.ceil(paths.length / remoteLimits.batch) }, (_, index) => paths.slice(index * remoteLimits.batch, (index + 1) * remoteLimits.batch));
    const decode = (node) => typeof node.rawTextBlob === "string" ? new TextEncoder().encode(node.rawTextBlob) : typeof node.base64EncodedBlob === "string" ? Uint8Array.from(atob(node.base64EncodedBlob), (char) => char.charCodeAt(0)) : undefined;
    const contents = new Map();
    const oversized = new Set();
    let failure;
    for (const [index, group] of groups.entries()) {
        if (!failure) {
            onProgress(index + 1, groups.length);
            const images = group.filter((path) => window.acornWorkspace.assetMime(path));
            const text = group.filter((path) => !window.acornWorkspace.assetMime(path));
            try {
                const body = JSON.stringify({ query, variables: { project, ref: revision, text, images } });
                const result = JSON.parse(new TextDecoder("utf-8", { fatal: true }).decode((await post(body, remoteLimits.listing)).bytes));
                const repository = result?.data?.project?.repository;
                // GitLab serializes sizes as BigInt strings.
                const nodes = [...(repository?.text?.nodes || []), ...(repository?.images?.nodes || [])].filter((node) => group.includes(node?.path)).map((node) => ({ ...node, rawSize: Number(node.rawSize) }));
                nodes.filter((node) => node.rawSize > remoteLimits.file).forEach((node) => oversized.add(node.path));
                // A size mismatch means truncated content or an LFS pointer, so those files download individually.
                nodes.map((node) => ({ path: node.path, size: node.rawSize, bytes: node.rawSize > remoteLimits.file ? undefined : decode(node) }))
                    .filter((node) => node.bytes?.byteLength === node.size)
                    .forEach((node) => contents.set(node.path, node.bytes));
            } catch (error) {
                if (error instanceof RemoteTransportError) failure = error;
                else if (error?.name === "AbortError") throw error;
            }
        }
    }
    return { contents, failure, oversized };
}
window.acornRemote = createRemoteLoader();
window.dispatchEvent?.(new Event("acorn-remote-ready"));

function createBotObserver(fetcher = fetch) {
    let controller;
    let status = { active: false, message: "Not connected", snapshot: null };
    const stop = () => {
        controller?.abort();
        controller = undefined;
        status = { ...status, active: false, message: "Disconnected. Reconnect for a fresh snapshot." };
        return status;
    };
    const project = (value) => {
        const count = (value) => Number.isSafeInteger(value) && value >= 0;
        if (typeof value?.after !== "string" || value.after.length > 128 || !count(value.poll_count) || !count(value.processed_count) ||
            typeof value.webhook?.ready !== "boolean" || typeof value.webhook?.accepting !== "boolean" || !count(value.webhook?.active_claims)) {
            throw new Error("Bot state does not match the supported observation contract.");
        }
        return { after: value.after, poll_count: value.poll_count, processed_count: value.processed_count,
            last_error: value.last_error == null ? null : "Bot operation failed; inspect bot logs",
            webhook: { ready: value.webhook.ready, accepting: value.webhook.accepting, active_claims: value.webhook.active_claims } };
    };
    const pump = async (response, current) => {
        const reader = response.body.getReader();
        const decoder = new TextDecoder("utf-8", { fatal: true });
        let buffer = "";
        let timeout;
        try {
            while (!current.signal.aborted) {
                timeout = setTimeout(() => current.abort(), 45000);
                const { done, value } = await reader.read();
                clearTimeout(timeout);
                if (done) break;
                if (value.byteLength + new TextEncoder().encode(buffer).byteLength > 65536) throw new Error("Bot stream exceeded its buffer limit.");
                buffer += decoder.decode(value, { stream: true });
                let boundary;
                while ((boundary = /\r?\n\r?\n/.exec(buffer))) {
                    const frame = buffer.slice(0, boundary.index);
                    buffer = buffer.slice(boundary.index + boundary[0].length);
                    if (new TextEncoder().encode(frame).byteLength > 16384) throw new Error("Bot event exceeded its size limit.");
                    const lines = frame.split(/\r?\n/);
                    if (lines.includes("event: state")) {
                        const snapshot = project(JSON.parse(lines.filter((line) => line.startsWith("data:")).map((line) => line.slice(5).trimStart()).join("\n")));
                        if (controller === current) status = { ...status, active: true, message: "Connected", snapshot, received_at: Date.now() };
                    }
                }
                if (new TextEncoder().encode(buffer).byteLength > 16384) throw new Error("Bot event exceeded its size limit.");
            }
            if (controller === current) status = { ...status, active: false, message: "Stream ended. Reconnect for a fresh snapshot." };
        } catch {
            if (controller === current) status = { ...status, active: false, message: "Bot stream stopped, became stale or returned invalid data. Reconnect for a fresh snapshot." };
        } finally {
            clearTimeout(timeout);
            await reader.cancel().catch(() => {});
            if (controller === current) controller = undefined;
        }
    };
    return {
        async control(request) {
            let result;
            if (window.__TAURI__?.core?.invoke) result = await window.__TAURI__.core.invoke("control_bot", { request });
            else if (request.kind === "status") result = status;
            else if (request.kind === "disconnect") result = stop();
            else {
                if (request.kind !== "connect" || request.consent !== true) throw new Error("Confirm connecting to this bot origin.");
                const origin = new URL(request.origin);
                if (request.origin !== origin.origin || !(origin.protocol === "https:" || (origin.protocol === "http:" && ["localhost", "127.0.0.1", "[::1]"].includes(origin.hostname)))) {
                    throw new Error("Use an exact HTTPS origin or HTTP loopback origin, without credentials, a path or query.");
                }
                if (typeof request.token !== "string" || request.token.length < 32 || request.token.length > 4096 || !/^[\x21-\x7e]+$/.test(request.token)) {
                    throw new Error("Enter the dedicated bot observation bearer (32–4096 non-whitespace ASCII characters).");
                }
                stop();
                const current = new AbortController();
                controller = current;
                status = { active: true, origin: origin.origin, message: "Connecting…", snapshot: null };
                const timeout = setTimeout(() => current.abort(), 15000);
                let failure = "Connection failed. Verify the credential, origin, network and bot browser-origin allowlist.";
                try {
                    const response = await fetcher(`${origin.origin}/events`, { headers: { Authorization: `Bearer ${request.token}`, Accept: "text/event-stream" },
                        signal: current.signal, redirect: "error", credentials: "omit", cache: "no-store", referrerPolicy: "no-referrer" });
                    clearTimeout(timeout);
                    if (response.status === 401) { failure = "Bot rejected the observation credential. Update it and reconnect."; throw new Error(failure); }
                    if (!response.ok || !response.headers.get("content-type")?.startsWith("text/event-stream")) throw new Error("Bot refused the observation stream.");
                    void pump(response, current);
                    result = status;
                } catch {
                    if (controller === current) { current.abort(); controller = undefined; status = { ...status, active: false, message: failure }; }
                    throw new Error(status.message);
                } finally { clearTimeout(timeout); }
            }
            return result;
        },
        stop,
    };
}
window.acornBot = createBotObserver();
window.addEventListener?.("pagehide", () => window.acornBot.stop());
