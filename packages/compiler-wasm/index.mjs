// Loader for the plain-wasm build: no WASI, no threads, no imports. Runs in Bun, Node and browsers.
import { readFileSync } from 'node:fs';

const wasm = new WebAssembly.Instance(
  new WebAssembly.Module(readFileSync(new URL('./solid-1x-compiler.wasm', import.meta.url))),
  {},
).exports;
const encoder = new TextEncoder();
const decoder = new TextDecoder();

function write(text) {
  // encodeInto needs at most 3 bytes for each UTF-16 unit.
  const capacity = text.length * 3 + 1;
  const pointer = wasm.alloc(capacity);
  const { written } = encoder.encodeInto(text, new Uint8Array(wasm.memory.buffer, pointer, capacity));
  return { pointer, written, capacity };
}

/**
 * @param {string} source
 * @param {{ filename?: string, moduleName?: string, builtIns?: string[], contextToCustomElements?: boolean,
 *   wrapConditionals?: boolean, delegateEvents?: boolean, hydratable?: boolean, sourceMap?: boolean }} [options]
 * @returns {{ code: string, map: string | null }}
 */
export function transform(source, options = {}) {
  const lines = Object.entries(options)
    .filter(([, value]) => value !== undefined)
    .map(([key, value]) => `${key}=${Array.isArray(value) ? value.join(',') : value}`)
    .join('\n');
  const input = write(source);
  const settings = write(lines);
  const result = wasm.transform(input.pointer, input.written, settings.pointer, settings.written);
  const bytes = new Uint8Array(wasm.memory.buffer, result, wasm.result_len());
  const status = bytes[0];
  const text = decoder.decode(bytes.subarray(1));
  wasm.dealloc(input.pointer, input.capacity);
  wasm.dealloc(settings.pointer, settings.capacity);
  if (status === 1) throw new Error(text);
  if (status === 2) {
    const split = text.indexOf('\0');
    return { code: text.slice(split + 1), map: text.slice(0, split) };
  }
  return { code: text, map: null };
}
