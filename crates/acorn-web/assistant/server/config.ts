// Service configuration from environment variables. Secrets may come from files.
import { readFileSync } from "node:fs";
import type { Provider } from "./contract.ts";

export type Config = {
  host: string;
  port: number;
  access: string;
  origins: Set<string>;
  provider: Provider;
  model: string;
  dataHandling: string;
  baseUrl: string | null;
  key: string | null;
  sessionSeconds: number;
  deadlineMs: number;
  maxSessions: number;
  sessionRate: number;
  accessRate: number;
};

const LOOPBACK = new Set(["127.0.0.1", "[::1]", "localhost"]);
const ACCESS = /^[\x21-\x7e]{32,4096}$/;
// oxlint-disable-next-line no-control-regex -- the contract forbids control characters in model names
const MODEL = /^[^\u0000-\u001f\u007f]{1,256}$/u;

/** An exact origin: HTTPS, or HTTP on loopback, with no credentials, path, query or fragment. */
export const exactOrigin = (value: string): boolean => {
  const url = URL.canParse(value) ? new URL(value) : null;
  return (
    url !== null &&
    url.origin === value &&
    (url.protocol === "https:" || (url.protocol === "http:" && LOOPBACK.has(url.hostname)))
  );
};

/** A provider base URL: HTTPS, or HTTP on loopback, without credentials, query or fragment. */
export const providerBase = (value: string): string | null => {
  const url = URL.canParse(value) ? new URL(value) : null;
  const allowed =
    url !== null &&
    !url.username &&
    !url.password &&
    !url.search &&
    !url.hash &&
    (url.protocol === "https:" || (url.protocol === "http:" && LOOPBACK.has(url.hostname)));
  return allowed ? url.href.replace(/\/+$/u, "") : null;
};

const secret = (env: NodeJS.ProcessEnv, name: string): string | null => {
  const file = env[`${name}_FILE`];
  const value = file ? readFileSync(file, "utf8").trim() : env[name];
  return value ? value : null;
};

const fail = (message: string): never => {
  throw new Error(`assistant configuration: ${message}`);
};

const number = (
  env: NodeJS.ProcessEnv,
  name: string,
  fallback: number,
  min: number,
  max: number,
): number => {
  const value = env[name] === undefined ? fallback : Number(env[name]);
  return Number.isSafeInteger(value) && value >= min && value <= max
    ? value
    : fail(`${name} must be an integer from ${min} to ${max}`);
};

/** Reads and checks every setting; throws with the setting name (never its value) on error. */
export const loadConfig = (env: NodeJS.ProcessEnv): Config => {
  const access =
    secret(env, "ACORN_ASSISTANT_ACCESS") ??
    fail("ACORN_ASSISTANT_ACCESS or ACORN_ASSISTANT_ACCESS_FILE is required");
  const origins = (env.ACORN_ASSISTANT_ORIGINS ?? "")
    .split(",")
    .map((item) => item.trim())
    .filter(Boolean);
  const provider = env.ACORN_ASSISTANT_PROVIDER ?? "fixture";
  const model = env.ACORN_ASSISTANT_MODEL ?? (provider === "fixture" ? "fixture-1" : "");
  const baseUrl =
    provider === "openai-compatible"
      ? (providerBase(env.ACORN_ASSISTANT_BASE_URL ?? "") ??
        fail("ACORN_ASSISTANT_BASE_URL must be HTTPS, or HTTP on loopback"))
      : null;
  const dataHandling =
    env.ACORN_ASSISTANT_DATA_HANDLING ??
    (provider === "fixture"
      ? "Deterministic test replies. Nothing leaves the service and nothing is stored."
      : "");
  const checks: [boolean, string][] = [
    [ACCESS.test(access), "the access bearer must be 32-4096 printable ASCII characters"],
    [
      origins.length > 0 && origins.every(exactOrigin),
      "ACORN_ASSISTANT_ORIGINS must list exact HTTPS (or loopback HTTP) origins",
    ],
    [
      provider === "fixture" || provider === "openai-compatible",
      "ACORN_ASSISTANT_PROVIDER must be fixture or openai-compatible",
    ],
    [
      MODEL.test(model),
      "ACORN_ASSISTANT_MODEL must be 1-256 characters without control characters",
    ],
    [
      dataHandling.length > 0 && [...dataHandling].length <= 512,
      "ACORN_ASSISTANT_DATA_HANDLING must be 1-512 characters",
    ],
  ];
  checks.filter(([ok]) => !ok).forEach(([, message]) => fail(message));
  return {
    host: env.ACORN_ASSISTANT_HOST ?? "127.0.0.1",
    port: number(env, "ACORN_ASSISTANT_PORT", 8787, 0, 65535),
    access,
    origins: new Set(origins),
    provider: provider as Provider,
    model,
    dataHandling,
    baseUrl,
    key: provider === "openai-compatible" ? secret(env, "ACORN_ASSISTANT_PROVIDER_KEY") : null,
    sessionSeconds: number(env, "ACORN_ASSISTANT_SESSION_SECONDS", 1800, 60, 1800),
    deadlineMs: number(env, "ACORN_ASSISTANT_DEADLINE_MS", 60_000, 100, 60_000),
    maxSessions: number(env, "ACORN_ASSISTANT_MAX_SESSIONS", 256, 1, 10_000),
    sessionRate: number(env, "ACORN_ASSISTANT_SESSION_RATE", 20, 1, 1000),
    accessRate: number(env, "ACORN_ASSISTANT_ACCESS_RATE", 30, 1, 1000),
  };
};
