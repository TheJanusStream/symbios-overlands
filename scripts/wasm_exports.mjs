#!/usr/bin/env node
// Check that a built program runs its constructors once, not on every call
// from JavaScript (#2064).
//
//   node scripts/wasm_exports.mjs dist/symbios-overlands_bg.wasm ...
//
// wasm-ld takes a module that never calls `__wasm_call_ctors` for a "command",
// one that is started afresh by each call, and puts that call in front of every
// function the module exports. `inventory`, which our dependencies register
// their types with, is a page of constructors: from #1576, when Bevy's own call
// went with a feature we did not use, until 2026-12-24 each frame, each event
// and each closure ran all of them, and a frame of a planted world cost 90 ms
// in the place of 20. `crates/programs/src/main.rs` calls them once now, which is also what
// tells wasm-ld to leave the exports alone. Nothing shows when that stops
// working, except time - so this reads the file: exports whose bodies all begin
// with a call to the same function are wrapped.
//
// Plain node, no dependencies: a few hundredths of a second for 80 MB.

import { readFileSync } from 'node:fs';
import { basename } from 'node:path';

// Two or three exports may begin with the same call by themselves. A wrapped
// program had 13 of its 44.
const SHARED = 5;

const IMPORT = 2;
const EXPORT = 7;
const CODE = 10;
const CALL = 0x10;

/** A cursor over the module's bytes. */
class Reader {
  constructor(bytes, at) {
    this.bytes = bytes;
    this.at = at;
  }
  byte() {
    return this.bytes[this.at++];
  }
  /** An unsigned LEB128 number. */
  number() {
    let value = 0;
    let factor = 1;
    for (;;) {
      const b = this.byte();
      value += (b & 127) * factor;
      if (b < 128) return value;
      factor *= 128;
    }
  }
  name() {
    const length = this.number();
    this.at += length;
    return this.bytes.toString('utf8', this.at - length, this.at);
  }
  /** Skip a table's or a memory's limits. */
  limits() {
    const flags = this.byte();
    this.number();
    if (flags & 1) this.number();
  }
}

/** The exported functions and the start of every function body. */
function read(bytes) {
  if (bytes.toString('latin1', 0, 4) !== '\0asm') throw new Error('not a wasm module');
  let imported = 0;
  const exported = [];
  const bodies = [];
  let at = 8;
  while (at < bytes.length) {
    const section = new Reader(bytes, at);
    const id = section.byte();
    const size = section.number();
    at = section.at + size;
    if (id !== IMPORT && id !== EXPORT && id !== CODE) continue;
    for (let left = section.number(); left > 0; left--) {
      if (id === IMPORT) {
        section.name();
        section.name();
        const kind = section.byte();
        if (kind === 0) {
          imported++;
          section.number();
        } else if (kind === 1) {
          section.byte();
          section.limits();
        } else if (kind === 2) {
          section.limits();
        } else if (kind === 3) {
          section.at += 2;
        } else {
          throw new Error(`an import of kind ${kind}, which this script does not know`);
        }
      } else if (id === EXPORT) {
        const name = section.name();
        const kind = section.byte();
        const index = section.number();
        if (kind === 0) exported.push({ name, index });
      } else {
        const length = section.number();
        bodies.push(section.at);
        section.at += length;
      }
    }
  }
  return { imported, exported, bodies };
}

/** The function a body calls first, or null if it begins with anything else. */
function firstCall(bytes, start) {
  const body = new Reader(bytes, start);
  for (let groups = body.number(); groups > 0; groups--) {
    body.number();
    body.byte();
  }
  return body.byte() === CALL ? body.number() : null;
}

const files = process.argv.slice(2);
if (files.length === 0) {
  console.error('usage: wasm_exports.mjs <file.wasm> ...');
  process.exit(2);
}

let failed = false;
for (const file of files) {
  const bytes = readFileSync(file);
  const { imported, exported, bodies } = read(bytes);
  if (exported.length === 0) throw new Error(`${file} exports no function`);
  const callers = new Map();
  for (const { name, index } of exported) {
    // An import handed straight out again has no body here.
    if (index < imported) continue;
    const called = firstCall(bytes, bodies[index - imported]);
    if (called === null) continue;
    callers.set(called, [...(callers.get(called) ?? []), name]);
  }
  const most = [...callers.values()].reduce((a, b) => (b.length > a.length ? b : a), []);
  const said = `${basename(file)}: ${exported.length} exports, ${most.length} beginning with one shared call`;
  if (most.length >= SHARED) {
    failed = true;
    console.log(
      `::error::${said} (${most.slice(0, 5).join(', ')}, ...): ` +
        'its constructors run on every call from JavaScript (#2064)',
    );
  } else {
    console.log(said);
  }
}
process.exit(failed ? 1 : 0);
