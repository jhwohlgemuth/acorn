/**
 * Deterministic ustar archives for the design-system distribution: sorted entries, fixed owner,
 * mode and modification time, and no platform metadata. Shared by package.mjs and check-package.mjs.
 */
import { gunzipSync, gzipSync } from "node:zlib";

const BLOCK = 512;
const encoder = new TextEncoder();

/** Splits a path into ustar `name` (<= 100 bytes) and `prefix` (<= 155 bytes) fields. */
const splitPath = (path) => {
  const fits = encoder.encode(path).length <= 100;
  const index = [...path.matchAll(/\//g)]
    .map(({ index }) => index)
    .find((at) => encoder.encode(path.slice(at + 1)).length <= 100 && at <= 155);
  if (!fits && index === undefined) throw new Error(`path too long for ustar: ${path}`);
  return fits
    ? { name: path, prefix: "" }
    : { name: path.slice(index + 1), prefix: path.slice(0, index) };
};

const field = (header, offset, length, value) =>
  header.set(encoder.encode(value).subarray(0, length), offset);
const octal = (value, length) => `${value.toString(8).padStart(length - 1, "0")}\0`;

function header(path, size, mtime) {
  const block = new Uint8Array(BLOCK);
  const { name, prefix } = splitPath(path);
  field(block, 0, 100, name);
  field(block, 100, 8, octal(0o644, 8));
  field(block, 108, 8, octal(0, 8));
  field(block, 116, 8, octal(0, 8));
  field(block, 124, 12, octal(size, 12));
  field(block, 136, 12, octal(mtime, 12));
  field(block, 148, 8, "        ");
  field(block, 156, 1, "0");
  field(block, 257, 6, "ustar\0");
  field(block, 263, 2, "00");
  field(block, 345, 155, prefix);
  const checksum = block.reduce((sum, byte) => sum + byte, 0);
  field(block, 148, 8, `${checksum.toString(8).padStart(6, "0")}\0 `);
  return block;
}

/** Builds an uncompressed tar from a Map of path to bytes; entries are sorted by path. */
export function tar(files, mtime = 0) {
  const parts = [...files]
    .sort(([a], [b]) => (a < b ? -1 : a > b ? 1 : 0))
    .flatMap(([path, bytes]) => [
      header(path, bytes.length, mtime),
      bytes,
      new Uint8Array((BLOCK - (bytes.length % BLOCK)) % BLOCK),
    ]);
  return Buffer.concat([...parts, new Uint8Array(BLOCK * 2)]);
}

/** Gzip with a zero modification time, no file name and OS byte 255 (unknown), so output depends only on input bytes. */
export const gzip = (bytes) => {
  const out = gzipSync(bytes, { level: 9 });
  out[9] = 0xff;
  return out;
};

/** Reads a tar (optionally gzipped) back into a Map of path to bytes. */
export function untar(bytes) {
  const raw = bytes[0] === 0x1f && bytes[1] === 0x8b ? gunzipSync(bytes) : bytes;
  const files = new Map();
  const text = (offset, length) =>
    raw
      .subarray(offset, offset + length)
      .toString("utf8")
      .replace(/\0.*$/s, "");
  let offset = 0;
  while (offset + BLOCK <= raw.length && raw[offset] !== 0) {
    const name = text(offset, 100);
    const prefix = text(offset + 345, 155);
    const size = Number.parseInt(text(offset + 124, 12).trim() || "0", 8);
    const path = prefix ? `${prefix}/${name}` : name;
    files.set(path, Buffer.from(raw.subarray(offset + BLOCK, offset + BLOCK + size)));
    offset += BLOCK + Math.ceil(size / BLOCK) * BLOCK;
  }
  return files;
}
