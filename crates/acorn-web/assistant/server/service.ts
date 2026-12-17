// HTTP boundary for the Oakley assistant: exact-origin CORS, bearer sessions, bounds and cancellation.
import { createHash, randomBytes, timingSafeEqual } from "node:crypto";
import { createServer, type IncomingMessage, type Server, type ServerResponse } from "node:http";
import type { Config } from "./config.ts";
import { BODY_LIMIT, parseChatRequest, type Answer, type ChatRequest } from "./contract.ts";
import { checkProposals } from "./fixes.ts";
import { fixtureAnswer } from "./fixture.ts";
import { openAiAnswer } from "./openai.ts";

export type Answerer = (request: ChatRequest, signal: AbortSignal) => Promise<Answer>;
export type Log = (line: string) => void;
type Session = { expires: number; busy: boolean; hits: number[] };
type Reply = { status: number; body: unknown; headers?: Record<string, string> };

const ROUTES = new Set(["/v1/sessions", "/v1/chat"]);
const BUSY_RETRY = 5;
const WINDOW_MS = 60_000;
const BEARER = /^Bearer ([\x21-\x7e]{1,4096})$/;

const digest = (value: string): Buffer => createHash("sha256").update(value).digest();
const error = (status: number, code: string, retryAfter?: number): Reply => ({
  status,
  body: retryAfter === undefined ? { error: code } : { error: code, retry_after: retryAfter },
  headers: retryAfter === undefined ? {} : { "retry-after": String(retryAfter) },
});

/** Keeps at most `limit` hits inside the last minute; returns seconds to wait, or 0 when the hit was recorded. */
const admit = (hits: number[], limit: number, now: number): number => {
  const recent = hits.filter((time) => now - time < WINDOW_MS);
  hits.splice(0, hits.length, ...recent);
  const wait =
    recent.length >= limit
      ? Math.min(3600, Math.max(1, Math.ceil((recent[0] + WINDOW_MS - now) / 1000)))
      : 0;
  if (wait === 0) hits.push(now);
  return wait;
};

/** Selects the configured provider. Callers cannot pick another. */
export const providerFor = (config: Config): Answerer =>
  config.provider === "fixture"
    ? fixtureAnswer
    : (request, signal) =>
        openAiAnswer(
          { baseUrl: config.baseUrl ?? "", model: config.model, key: config.key },
          request,
          signal,
        );

const readBody = (request: IncomingMessage): Promise<string | null> =>
  new Promise((resolve) => {
    const chunks: Buffer[] = [];
    let size = 0;
    request.on("data", (chunk: Buffer) => {
      size += chunk.length;
      if (size <= BODY_LIMIT) chunks.push(chunk);
    });
    request.on("end", () =>
      resolve(size <= BODY_LIMIT ? Buffer.concat(chunks).toString("utf8") : null),
    );
    request.on("error", () => resolve(null));
  });

const parseJson = (text: string): unknown => {
  try {
    return JSON.parse(text);
  } catch {
    return undefined;
  }
};

/** Creates the service. `answer` and `now` exist so tests can inject providers and clocks. */
export const createService = (
  config: Config,
  log: Log = console.log,
  answer: Answerer = providerFor(config),
  now: () => number = Date.now,
): Server => {
  const sessions = new Map<string, Session>();
  const accessHits: number[] = [];
  const access = digest(config.access);
  const bearer = (request: IncomingMessage): string | null =>
    BEARER.exec(request.headers.authorization ?? "")?.[1] ?? null;
  const prune = (time: number): void =>
    [...sessions]
      .filter(([, session]) => session.expires <= time && !session.busy)
      .forEach(([key]) => sessions.delete(key));

  const createSession = async (request: IncomingMessage): Promise<Reply> => {
    const token = bearer(request);
    const time = now();
    prune(time);
    const wait =
      token !== null && timingSafeEqual(digest(token), access)
        ? admit(accessHits, config.accessRate, time)
        : -1;
    const body = wait === 0 ? parseJson((await readBody(request)) ?? "") : undefined;
    const empty =
      typeof body === "object" &&
      body !== null &&
      !Array.isArray(body) &&
      Object.keys(body).length === 0;
    const idle = [...sessions]
      .filter(([, session]) => !session.busy)
      .sort(([, a], [, b]) => a.expires - b.expires);
    if (wait === 0 && empty && sessions.size >= config.maxSessions && idle.length > 0)
      sessions.delete(idle[0][0]);
    const session = randomBytes(32).toString("base64url");
    const full = sessions.size >= config.maxSessions;
    if (wait === 0 && empty && !full)
      sessions.set(session, {
        expires: time + config.sessionSeconds * 1000,
        busy: false,
        hits: [],
      });
    return wait < 0
      ? error(401, "unauthenticated")
      : wait > 0 || full
        ? error(429, "rate_limited", Math.max(wait, 1))
        : !empty
          ? error(422, "invalid_request")
          : {
              status: 201,
              body: {
                session,
                expires_in: config.sessionSeconds,
                service: {
                  provider: config.provider,
                  model: config.model,
                  data_handling: config.dataHandling,
                },
              },
            };
  };

  const chat = async (
    request: IncomingMessage,
    response: ServerResponse,
  ): Promise<Reply | null> => {
    const token = bearer(request);
    const time = now();
    prune(time);
    const session = token === null ? undefined : sessions.get(token);
    const live = session !== undefined && session.expires > time;
    const wait = live && !session.busy ? admit(session.hits, config.sessionRate, time) : 0;
    const gate = !live
      ? error(401, "unauthenticated")
      : session.busy
        ? error(429, "busy", BUSY_RETRY)
        : wait > 0
          ? error(429, "rate_limited", wait)
          : null;
    if (gate || !session) return gate;
    session.busy = true;
    const controller = new AbortController();
    const timer = setTimeout(() => controller.abort(new Error("timeout")), config.deadlineMs);
    response.on("close", () => {
      if (!response.writableFinished) controller.abort(new Error("cancelled"));
    });
    const parsed = parseChatRequest(parseJson((await readBody(request)) ?? ""));
    const reply: Reply | null = !parsed
      ? error(422, "invalid_request")
      : await answer(parsed, controller.signal).then(
          (result) => ({
            status: 200,
            body: {
              ...checkProposals(result, parsed),
              provenance: { provider: config.provider, model: config.model },
            },
          }),
          () =>
            controller.signal.aborted &&
            (controller.signal.reason as Error)?.message === "cancelled"
              ? null
              : controller.signal.aborted
                ? error(504, "timeout")
                : error(502, "provider_failed"),
        );
    clearTimeout(timer);
    session.busy = false;
    session.expires = now() + config.sessionSeconds * 1000;
    return reply;
  };

  const handle = async (request: IncomingMessage, response: ServerResponse): Promise<void> => {
    const started = now();
    const path = new URL(request.url ?? "/", "http://service").pathname;
    const route = ROUTES.has(path) ? path : "other";
    const origin = request.headers.origin;
    const allowed = origin === undefined || config.origins.has(origin);
    const length = Number(request.headers["content-length"] ?? 0);
    const json = /^application\/json\s*(;|$)/iu.test(request.headers["content-type"] ?? "");
    response.setHeader("vary", "Origin");
    response.setHeader("cache-control", "no-store");
    if (origin !== undefined && allowed) response.setHeader("access-control-allow-origin", origin);
    const preflight = request.method === "OPTIONS" && allowed && route !== "other";
    const reply: Reply | null = !allowed
      ? error(403, "origin_forbidden")
      : route === "other"
        ? error(404, "not_found")
        : preflight
          ? {
              status: 204,
              body: null,
              headers: {
                "access-control-allow-methods": "POST",
                "access-control-allow-headers": "authorization, content-type",
                "access-control-max-age": "600",
              },
            }
          : request.method !== "POST"
            ? { ...error(405, "method_not_allowed"), headers: { allow: "POST, OPTIONS" } }
            : !Number.isFinite(length) || length > BODY_LIMIT
              ? error(413, "payload_too_large")
              : !json
                ? error(415, "unsupported_media_type")
                : route === "/v1/sessions"
                  ? await createSession(request)
                  : await chat(request, response);
    const status = reply?.status ?? 499;
    if (reply && !response.destroyed) {
      Object.entries(reply.headers ?? {}).forEach(([name, value]) =>
        response.setHeader(name, value),
      );
      if (reply.body !== null) response.setHeader("content-type", "application/json");
      response
        .writeHead(reply.status)
        .end(reply.body === null ? undefined : JSON.stringify(reply.body));
    }
    log(
      `${request.method ?? "-"} ${route} ${status}${reply ? "" : " cancelled"} ${now() - started}ms`,
    );
  };

  return createServer((request, response) => {
    handle(request, response).catch(() => {
      if (!response.headersSent) response.writeHead(500).end();
      log(`${request.method ?? "-"} error 500`);
    });
  });
};
