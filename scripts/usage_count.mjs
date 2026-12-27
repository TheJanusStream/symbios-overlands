#!/usr/bin/env node
// Count Overlands' users from public records (#1964).
//
// For every collection Overlands writes, the number of accounts holding at
// least one record in it, and the number of accounts holding any - read from a
// relay's com.atproto.sync.listReposByCollection. Public data only, read by
// hand: nothing here runs always-on, and the app itself reports nothing (no
// telemetry). A world record is keyed `self` and carries no time, so a single
// run cannot say when anyone saved; run it now and then and read the trend in
// the dated rows it appends.
//
// Usage: node scripts/usage_count.mjs [--relay URL] [--out FILE] [--exclude FILE] [--list]
//   --relay    a relay that serves listReposByCollection (default below). The
//              Bluesky relay serves it through its collection index; a relay
//              that does not answers 404 or 501 (named in the error).
//   --out      a CSV that gets one dated row per run (default
//              exports/usage/counts.csv in the repository, gitignored). A file
//              whose header no longer matches the collections is refused:
//              name a new one.
//   --exclude  accounts not to count as others: one DID per line, `#` starts
//              a comment (default exports/usage/exclude.txt in the
//              repository, when it exists).
//              The owner's own accounts and the agent accounts belong there,
//              so the `others` column counts everyone else.
//   --list     also print the accounts (DIDs). Off by default: the counts are
//              the point, and a terminal log is easy to share by mistake.
//
// Exit status: 0 with the counts, 1 when any collection could not be read
// (nothing is written then, so a row never mixes complete and partial counts).

import { appendFileSync, existsSync, mkdirSync, readFileSync } from 'node:fs';
import { dirname } from 'node:path';
import { fileURLToPath } from 'node:url';

// The defaults live in the repository's own gitignored exports/, wherever the
// script is run from.
const REPO = fileURLToPath(new URL('../', import.meta.url));
const DEFAULT_RELAY = 'https://relay1.us-east.bsky.network';
const DEFAULT_OUT = `${REPO}exports/usage/counts.csv`;
const DEFAULT_EXCLUDE = `${REPO}exports/usage/exclude.txt`;

// Every collection the app writes: `WRITTEN_COLLECTIONS` in crates/records/src/pds/mod.rs,
// held in step by `pds::tests::the_usage_count_reads_every_written_collection`.
// The CSV columns follow this order, so append new ones at the end.
const COLLECTIONS = [
  'network.symbios.overlands.room',
  'network.symbios.overlands.room.generator',
  'network.symbios.overlands.room.copies',
  'network.symbios.overlands.avatar',
  'network.symbios.overlands.inventory',
  'network.symbios.overlands.inventory.item',
  'network.symbios.overlands.inventory.part',
  'network.symbios.avatar.avatar',
  'network.symbios.avatar.profile',
  'network.symbios.overlands.avatar.attachment',
];

// The lexicon's own ceiling for one page.
const PAGE_LIMIT = 2000;
// Attempts at one page when the relay or the network fails rather than
// answers (5xx other than 501, 408, 429, or no answer), the waits doubling
// from 1 s.
const PAGE_ATTEMPTS = 4;
// How long one request may take before it counts as no answer.
const REQUEST_TIMEOUT_MS = 30_000;

function parseArgs(argv) {
  const args = { relay: DEFAULT_RELAY, out: DEFAULT_OUT, exclude: null, list: false };
  for (let i = 0; i < argv.length; i++) {
    const flag = argv[i];
    if (flag === '--list') {
      args.list = true;
    } else if (flag === '--relay' || flag === '--out' || flag === '--exclude') {
      const value = argv[++i];
      if (!value) throw new Error(`${flag} needs a value`);
      args[flag.slice(2)] = value;
    } else {
      throw new Error(
        `unknown argument ${flag} (try --relay URL, --out FILE, --exclude FILE, --list)`,
      );
    }
  }
  args.relay = args.relay.replace(/\/+$/, '');
  return args;
}

// The accounts not to count as others. A file named on the command line must
// exist; the default one is optional.
function excluded(path) {
  const file = path ?? DEFAULT_EXCLUDE;
  if (!path && !existsSync(file)) return { file: null, dids: new Set() };
  const dids = new Set();
  for (const line of readFileSync(file, 'utf8').split('\n')) {
    const did = line.replace(/#.*/, '').trim();
    if (did) dids.add(did);
  }
  return { file, dids };
}

const sleep = (ms) => new Promise((resolve) => setTimeout(resolve, ms));
// 501 is an answer: the relay does not implement the method.
const transient = (status) =>
  status === 408 || status === 429 || (status >= 500 && status !== 501);

// One page of accounts holding `collection`, asked again on a failure that
// says nothing about the question.
async function page(relay, collection, cursor) {
  const url = new URL(`${relay}/xrpc/com.atproto.sync.listReposByCollection`);
  url.searchParams.set('collection', collection);
  url.searchParams.set('limit', String(PAGE_LIMIT));
  if (cursor) url.searchParams.set('cursor', cursor);
  let last;
  for (let attempt = 1; attempt <= PAGE_ATTEMPTS; attempt++) {
    let response;
    try {
      response = await fetch(url, {
        headers: { accept: 'application/json' },
        signal: AbortSignal.timeout(REQUEST_TIMEOUT_MS),
      });
    } catch (error) {
      last = `no answer (${error.message})`;
      response = null;
    }
    if (response?.ok) return response.json();
    if (response && !transient(response.status)) {
      const hint =
        response.status === 404 || response.status === 501
          ? ': this relay does not serve listReposByCollection; name another with --relay'
          : '';
      throw new Error(`${collection}: HTTP ${response.status}${hint}`);
    }
    if (response) last = `HTTP ${response.status}`;
    if (attempt < PAGE_ATTEMPTS) await sleep(1000 * 2 ** (attempt - 1));
  }
  throw new Error(`${collection}: ${last} after ${PAGE_ATTEMPTS} attempts`);
}

// Every account holding at least one record in `collection`. A cursor the
// relay hands out twice would page forever or stop short, so it makes the
// collection unread rather than counted.
async function holders(relay, collection) {
  const dids = new Set();
  const seen = new Set();
  let cursor;
  do {
    const body = await page(relay, collection, cursor);
    for (const repo of body.repos ?? []) {
      if (typeof repo?.did === 'string') dids.add(repo.did);
    }
    cursor = typeof body.cursor === 'string' && body.cursor !== '' ? body.cursor : undefined;
    if (cursor !== undefined) {
      if (seen.has(cursor)) throw new Error(`${collection}: the relay repeated cursor ${cursor}`);
      seen.add(cursor);
    }
  } while (cursor !== undefined);
  return dids;
}

async function main() {
  const args = parseArgs(process.argv.slice(2));
  const exclude = excluded(args.exclude);
  const header = ['date', 'relay', 'any', 'others', ...COLLECTIONS].join(',');
  // Before asking the relay anything: a collection added or reordered since the
  // file began would shift every later row under the old header.
  if (existsSync(args.out) && readFileSync(args.out, 'utf8').split('\n', 1)[0] !== header) {
    console.error(`${args.out} was begun for other collections; name a new file with --out`);
    process.exit(1);
  }
  const counts = [];
  const any = new Set();
  const failures = [];
  for (const collection of COLLECTIONS) {
    try {
      const dids = await holders(args.relay, collection);
      counts.push(dids.size);
      for (const did of dids) any.add(did);
      console.log(`${String(dids.size).padStart(7)}  ${collection}`);
      if (args.list) for (const did of [...dids].sort()) console.log(`         ${did}`);
    } catch (error) {
      failures.push(error.message);
      counts.push('');
      console.log(`      ?  ${collection}`);
    }
  }
  const others = [...any].filter((did) => !exclude.dids.has(did)).length;
  console.log(`${String(any.size).padStart(7)}  accounts holding any of them (${args.relay})`);
  console.log(
    exclude.file
      ? `${String(others).padStart(7)}  of them not in ${exclude.file} (${exclude.dids.size} listed)`
      : `${String(others).padStart(7)}  of them others: no exclude list (${DEFAULT_EXCLUDE})`,
  );
  if (failures.length > 0) {
    for (const failure of failures) console.error(`error: ${failure}`);
    console.error(`nothing written to ${args.out}: ${failures.length} collection(s) unread`);
    process.exit(1);
  }
  const date = new Date().toISOString().slice(0, 10);
  if (!existsSync(args.out)) {
    mkdirSync(dirname(args.out), { recursive: true });
    appendFileSync(args.out, header + '\n');
  }
  appendFileSync(args.out, [date, args.relay, any.size, others, ...counts].join(',') + '\n');
  console.log(`appended a row for ${date} to ${args.out}`);
}

main().catch((error) => {
  console.error(`error: ${error.message}`);
  process.exit(1);
});
