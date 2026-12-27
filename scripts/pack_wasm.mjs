#!/usr/bin/env node
// Pack the web build's programs with brotli, and check what came of it (#2126).
//
//   node scripts/pack_wasm.mjs dist/symbios-overlands_bg.wasm ...
//   node scripts/pack_wasm.mjs --check dist/unpacker.wasm dist/symbios-overlands_bg.wasm ...
//
// The first writes `<file>.br` beside each file, in two minutes or so for the
// app's 86 MB: the strongest packing, and the longest look back that every
// reader of brotli knows, 16 MB. The second unpacks each `<file>.br` as the page
// does, with the unpacker the page will use, and fails unless the bytes are the
// file's own. The page falls back on the plain file when a packed one fails, so
// nobody would notice a broken one but by the longer wait.
//
// Plain node, no dependencies.

import { readFileSync, writeFileSync } from 'node:fs';
import { basename } from 'node:path';
import { brotliCompressSync, constants } from 'node:zlib';
import { unpacking } from '../crates/unpacker/unpack.js';

/** As parts of a size a download arrives in. */
async function* arriving(bytes) {
  for (let at = 0; at < bytes.length; at += 100_000) yield bytes.subarray(at, at + 100_000);
}

function pack(file) {
  const plain = readFileSync(file);
  const from = performance.now();
  const packed = brotliCompressSync(plain, {
    params: {
      [constants.BROTLI_PARAM_QUALITY]: constants.BROTLI_MAX_QUALITY,
      [constants.BROTLI_PARAM_LGWIN]: constants.BROTLI_MAX_WINDOW_BITS,
    },
  });
  writeFileSync(`${file}.br`, packed);
  const seconds = ((performance.now() - from) / 1000).toFixed(0);
  console.log(`${basename(file)}: ${plain.length} B, packed ${packed.length} B in ${seconds} s`);
}

async function check(unpacker, file) {
  const plain = readFileSync(file);
  const from = performance.now();
  let at = 0;
  for await (const part of ReadableStream.from(arriving(readFileSync(`${file}.br`))).pipeThrough(unpacking(unpacker))) {
    if (Buffer.compare(part, plain.subarray(at, at + part.length)) !== 0) {
      throw new Error(`${file}.br holds something else than ${file} from byte ${at} on`);
    }
    at += part.length;
  }
  if (at !== plain.length) throw new Error(`${file}.br holds ${at} B, ${file} ${plain.length} B`);
  console.log(`${basename(file)}.br: unpacks to the same ${at} B in ${(performance.now() - from).toFixed(0)} ms`);
}

const args = process.argv.slice(2);
const unpacker = args[0] === '--check' ? args.splice(0, 2)[1] : null;
if (args.length === 0) {
  console.error('usage: pack_wasm.mjs [--check UNPACKER.wasm] FILE.wasm ...');
  process.exit(2);
}
if (unpacker === null) {
  args.forEach(pack);
} else {
  const compiled = await WebAssembly.compile(readFileSync(unpacker));
  for (const file of args) await check(compiled, file);
}
