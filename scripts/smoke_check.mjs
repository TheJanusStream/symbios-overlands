#!/usr/bin/env node
// Check the live site after a deploy (#1963).
//
// On 2026-11-22 the deployed world stopped drawing because GitHub Pages
// answered missing-file probes with random 503s (#1958), and nothing but the
// owner's eyes noticed. This loads the site in headless Chrome or Chromium over
// CDP - plain node, no npm dependencies, node's global WebSocket - in real time
// (never `--virtual-time-budget`: virtual time fires the page's timers long
// before a worker's real-time fetch and wasm compile end, #1918) and fails on:
//
//   - a response >= 400 or a failed load under the site's base URL (one from
//     another host, the login page's Bluesky feed among them, is logged and
//     counted in summary.txt, not failed: a shared CI address can be refused);
//   - a console error (an ERROR line of the app's log included) or an
//     uncaught exception, page or worker;
//   - a wasm panic ("panicked at");
//   - a wgpu or pipeline validation error, whatever its console level;
//   - a login backdrop that is not drawn (below);
//   - the WebGPU bundle's files not answering 200 at the page's ?v=: the
//     page draws WebGL2 here, so they are fetched, not run;
//   - a page that fetched the plain program: it takes the packed one first and
//     the plain one only when that failed (#2126);
//   - with --sha, a page that never carries that build, or loads another
//     build's bundle;
//   - with --expect-version, a request under assets/ without `?v=<that sha>`
//     (#1955; the CJK face keeps its bare name by decision).
//
// The backdrop is judged by pixels, because the log line the app prints when
// it starts seeding ("Attract backdrop: seeding ...") also
// appeared when #1958 left the world undrawn. After that line, screenshots
// are decoded (node:zlib), shrunk by averaging BLOCK x BLOCK pixel blocks, and
// their colours counted, quantised to QUANT_BITS a channel, in the parts of the
// screen that no login UI covers (BACKDROP_RECTS) - backdropScore.
//
// - The count is per row, averaged over the rows (rowColours): the clear
//   colour the world draws over can be a vertical gradient, a couple of dozen
//   colours top to bottom but about 1 in any row.
// - An undrawn world is a flat clear colour with a +-1 deband dither, e.g.
//   (82,105,123) beside (81,104,124). On a fixed 7-bit grid each channel's two
//   values fall into two buckets whenever the bucket edge lies between them,
//   so with all three split a flat colour counts 8 a row - and the clear
//   colour changes with the world. Two steps take that floor away:
//   - the block average removes most of the dither, but not all: a blocked
//     load's 4x4 means still came out 115 or 116 and 147 or 148, which a fixed
//     grid counted 4 a row;
//   - so in each row each channel's buckets are shifted by half a bucket when
//     that gives the channel fewer of them, which puts two neighbouring levels
//     in one bucket wherever the edge falls.
// - A colour counts in a row once it covers MIN_PIXELS of its (averaged)
//   pixels, so a stray edge cannot make up a count.
// The check passes on the first screenshot at the threshold (thresholdFor)
// or over.
//
// Calibration, 2026-12-01: local Chromium 149 headless on SwiftShader, the
// live site at build 5a3793c, every screenshot saved from nine loads (204).
// A blocked shot is scored at each of the 27 shifts of -1, 0 or +1 per channel
// of the whole picture and its worst kept, a healthy one at its lowest, so a
// clear colour or a world one level off cannot cross the threshold:
//   healthy, a dusk village (1280x713):     9.81 to 11.10 (lowest 9.61)
//   healthy, a dark smooth grassland:       9.17 to 10.40 (lowest 9.13)
//   healthy, a third world:                22.54 to 23.63 (lowest 22.45)
//   healthy, a fourth world:               23.87 to 25.80 (lowest 23.87)
//   healthy, a fifth world:                19.73 to 22.08 (lowest 19.59)
//   `*/assets/shaders/*` blocked, 300 s:    1.01 to 1.13 at the worst shift
//   blocked again, 300 s, a blue clear:     1.01 to 1.02 (4.01 on a fixed grid)
//   blocked a third time, 300 s:            1.01 to 1.04
//   blocked, 120 s, some props drawn:       1.01 to 1.14
//   any load, before the world builds:      1.01 to 1.11
// so the threshold of 3.2 is 2.8 times the blocked loads' worst and 2.85
// times under the plainest healthy shot.
//
// At device scale 0.5 (CI), the same probe on 640x400 shots, build 60e885d:
//   healthy, a world with wind turbines:    8.96 to 9.79 (lowest 8.81)
//   healthy, CPU throttled 4x:             10.38 to 11.95 (lowest 10.32)
//   healthy, 4 CPUs, throttled 6x:          6.90 to 7.22 (lowest 6.60)
//   `*/assets/shaders/*` blocked, 300 s:    1.00 at every shift (51 shots)
// Fewer pixels make a world read plainer (the scale-1 shots above, halved,
// put the grassland at 6.67), so scale 0.5 has its own threshold, 2.6: 2.6
// times the blocked load and 2.54 times under the plainest healthy shot,
// where 3.2 would leave that shot only 2.06 times over. The egui login UI does
// not keep its CSS layout at scale 0.5 - it draws at half its share of the
// screen, around the centre - so the counted parts stay clear of it. Both
// calibrations are of the margins that were counted then, round a card in the
// middle; the parts counted now read higher (BACKDROP_RECTS).
//
// The backdrop is a different world on every visit, so a red check on this
// line alone wants a look at last.png before anything else.
//
// Usage:
//   node scripts/smoke_check.mjs --chrome <binary> [options]
//   node scripts/smoke_check.mjs --self-test
//
//   --chrome <path>          Chrome or Chromium to run (required).
//   --url <base>             site to load (default: the live site, below).
//   --out <dir>              log.txt, summary.txt, chrome-stderr.txt and
//                            last.png go here (default exports/smoke).
//   --profile <dir>          the browser profile; must not exist yet
//                            (default: a temporary folder, removed after).
//   --sha <sha>              wait until the page's BUILD_SHA is a prefix of
//                            <sha> (the full sha is fine), then load it.
//   --wait-timeout <s>       how long to wait for that build (default 600).
//   --expect-version <sha>   every request under assets/ must carry ?v= with a
//                            prefix of <sha>.
//   --timeout <s>            fail if the backdrop is not drawn this long after
//                            the page starts loading (default 300).
//   --min-seconds <s>        watch the page at least this long (default 90).
//   --renderer <r>           webgl2 (default), webgpu or auto: auto lets the
//                            page choose; webgl2 is what a GPU-less runner can
//                            draw, and the same on every run.
//   --block <pattern>        block URLs matching the CDP pattern; repeatable.
//                            Loads blocked this way are logged, not failures.
//                            `--block '*/assets/shaders/*'` is the negative
//                            control: the world undrawn like #1958.
//   --no-sandbox             pass --no-sandbox to the browser (CI runners).
//   --keep-shots             keep every screenshot, not only the last.
//   --device-scale <f>       the page's devicePixelRatio (default 1). The page
//                            stays 1280x800 CSS px; the app renders, and the
//                            screenshot holds, f*f of the pixels. CI passes
//                            0.5: software rendering on 4 vCPUs could not draw
//                            and capture 1280x800 in time.
//   --shot-timeout <s>       how long one screenshot may take (default 30). A
//                            capture still running then is waited for, not
//                            asked for again, and counted as timed out.
//   --cpu-throttle <r>       slow the page's CPU r times (default 1): a local
//                            stand-in for a slow runner.
//
// Exit status: 0 when the page passed, 1 on any failure, one line printed per
// failure.

import { spawn } from 'node:child_process';
import { appendFileSync, existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { pathToFileURL } from 'node:url';
import { parseArgs } from 'node:util';
import { crc32, deflateSync, inflateSync } from 'node:zlib';

const LIVE_URL = 'https://thejanusstream.github.io/symbios-overlands/';
const CJK_FACE = 'fonts/NotoSansCJKsc-Regular.otf';
const SEEDING_LINE = 'Attract backdrop: seeding';
const WIDTH = 1280;
const HEIGHT = 800;
// Screenshots are averaged in blocks of this many pixels each way first.
const BLOCK = 4;
// Quantisation: the top 7 bits of each channel.
const QUANT_BITS = 7;
// A colour counts in a row once it covers this many of the row's pixels.
const MIN_PIXELS = 2;
// Colours a row, on average, that mean "drawn", at device scale 1 and below
// it: see the calibration above. Only scales 1 and 0.5 are calibrated.
const COLOUR_THRESHOLD = 3.2;
const COLOUR_THRESHOLD_SMALL = 2.6;
const SHOT_EVERY_MS = 5000;

// ---------------------------------------------------------------------------
// Pure parts, covered by --self-test.

/** Decode an 8-bit, non-interlaced RGB or RGBA PNG to { width, height, rgba }. */
export function decodePng(buf) {
  const SIG = [137, 80, 78, 71, 13, 10, 26, 10];
  if (buf.length < 8 || SIG.some((b, i) => buf[i] !== b)) throw new Error('not a PNG');
  let pos = 8;
  let width = 0;
  let height = 0;
  let colourType = -1;
  const idat = [];
  while (pos + 8 <= buf.length) {
    const len = buf.readUInt32BE(pos);
    const type = buf.toString('latin1', pos + 4, pos + 8);
    const data = buf.subarray(pos + 8, pos + 8 + len);
    pos += 12 + len;
    if (type === 'IHDR') {
      width = data.readUInt32BE(0);
      height = data.readUInt32BE(4);
      const depth = data[8];
      colourType = data[9];
      const interlace = data[12];
      if (depth !== 8 || (colourType !== 2 && colourType !== 6) || interlace !== 0) {
        throw new Error(`unsupported PNG: depth ${depth}, colour type ${colourType}, interlace ${interlace}`);
      }
    } else if (type === 'IDAT') {
      idat.push(data);
    } else if (type === 'IEND') {
      break;
    }
  }
  if (colourType < 0) throw new Error('PNG without IHDR');
  const bpp = colourType === 6 ? 4 : 3;
  const stride = width * bpp;
  const raw = inflateSync(Buffer.concat(idat));
  if (raw.length < height * (stride + 1)) throw new Error('PNG data too short');
  const px = Buffer.alloc(height * stride);
  for (let y = 0; y < height; y += 1) {
    const filter = raw[y * (stride + 1)];
    const src = y * (stride + 1) + 1;
    const dst = y * stride;
    for (let x = 0; x < stride; x += 1) {
      const a = x >= bpp ? px[dst + x - bpp] : 0;
      const b = y > 0 ? px[dst - stride + x] : 0;
      const c = x >= bpp && y > 0 ? px[dst - stride + x - bpp] : 0;
      let pred;
      switch (filter) {
        case 0: pred = 0; break;
        case 1: pred = a; break;
        case 2: pred = b; break;
        case 3: pred = (a + b) >> 1; break;
        case 4: {
          const p = a + b - c;
          const pa = Math.abs(p - a);
          const pb = Math.abs(p - b);
          const pc = Math.abs(p - c);
          pred = pa <= pb && pa <= pc ? a : pb <= pc ? b : c;
          break;
        }
        default: throw new Error(`bad PNG filter ${filter} on row ${y}`);
      }
      px[dst + x] = (raw[src + x] + pred) & 0xff;
    }
  }
  if (bpp === 4) return { width, height, rgba: px };
  const rgba = Buffer.alloc(width * height * 4);
  for (let i = 0, j = 0; i < px.length; i += 3, j += 4) {
    rgba[j] = px[i];
    rgba[j + 1] = px[i + 1];
    rgba[j + 2] = px[i + 2];
    rgba[j + 3] = 255;
  }
  return { width, height, rgba };
}

/**
 * The image shrunk by `k` each way, each pixel the mean (rounded) of a k x k
 * block; a partial block at the right or bottom edge is dropped.
 */
export function blockAverage({ width, height, rgba }, k) {
  const w = Math.floor(width / k);
  const h = Math.floor(height / k);
  const out = Buffer.alloc(w * h * 4);
  const n = k * k;
  for (let y = 0; y < h; y += 1) {
    for (let x = 0; x < w; x += 1) {
      let r = 0;
      let g = 0;
      let b = 0;
      for (let dy = 0; dy < k; dy += 1) {
        for (let dx = 0; dx < k; dx += 1) {
          const i = ((y * k + dy) * width + x * k + dx) * 4;
          r += rgba[i];
          g += rgba[i + 1];
          b += rgba[i + 2];
        }
      }
      const o = (y * w + x) * 4;
      out[o] = Math.round(r / n);
      out[o + 1] = Math.round(g / n);
      out[o + 2] = Math.round(b / n);
      out[o + 3] = 255;
    }
  }
  return { width: w, height: h, rgba: out };
}

/**
 * Distinct colours a pixel row, averaged over the rows: in each row, the
 * colours, quantised to `bits` a channel, of its pixels inside any of `rects`
 * ({ x0, y0, x1, y1 }, fractions of the image, end exclusive), a colour
 * counting once it covers at least `minPixels` of them; then the mean over the
 * rows that any rect crosses. A row at a time, so a vertical gradient - the
 * clear colour a world draws over - counts about 1 however many colours it
 * spans top to bottom.
 *
 * With `adaptive` (the default) each channel's buckets are shifted by half a
 * bucket, row by row, when that gives the channel fewer distinct buckets in
 * the row: a flat colour dithered between two neighbouring levels then lands in
 * one bucket wherever the bucket edge falls, where a fixed grid splits it
 * whenever the edge lies between the two levels.
 */
export function rowColours({ width, height, rgba }, rects, bits = QUANT_BITS, minPixels = MIN_PIXELS, adaptive = true) {
  const shift = 8 - bits;
  const half = shift > 0 ? 1 << (shift - 1) : 0;
  const spans = rects.map((r) => ({
    x0: Math.max(0, Math.floor(r.x0 * width)),
    x1: Math.min(width, Math.floor(r.x1 * width)),
    y0: Math.max(0, Math.floor(r.y0 * height)),
    y1: Math.min(height, Math.floor(r.y1 * height)),
  }));
  // Each row's pixels inside the rects, each pixel once.
  const rowPixels = [];
  for (let y = 0; y < height; y += 1) {
    const inRow = spans.filter((r) => y >= r.y0 && y < r.y1 && r.x1 > r.x0);
    if (!inRow.length) continue;
    const xs = [];
    for (let x = 0; x < width; x += 1) if (inRow.some((r) => x >= r.x0 && x < r.x1)) xs.push(x);
    rowPixels.push([y, xs]);
  }
  const bucket = (v, o) => Math.min(255, v + o) >> shift;
  const counts = new Map();
  const plain = new Set();
  const moved = new Set();
  let total = 0;
  for (const [y, xs] of rowPixels) {
    const offsets = [0, 0, 0];
    if (adaptive && half) {
      for (let c = 0; c < 3; c += 1) {
        plain.clear();
        moved.clear();
        for (const x of xs) {
          const v = rgba[(y * width + x) * 4 + c];
          plain.add(bucket(v, 0));
          moved.add(bucket(v, half));
        }
        if (moved.size < plain.size) offsets[c] = half;
      }
    }
    counts.clear();
    for (const x of xs) {
      const i = (y * width + x) * 4;
      const key =
        (bucket(rgba[i], offsets[0]) << (2 * bits)) | (bucket(rgba[i + 1], offsets[1]) << bits) | bucket(rgba[i + 2], offsets[2]);
      counts.set(key, (counts.get(key) ?? 0) + 1);
    }
    for (const n of counts.values()) if (n >= minPixels) total += 1;
  }
  return rowPixels.length ? total / rowPixels.length : 0;
}

/**
 * The screen outside the login UI at 1280x800 CSS px, as fractions of the
 * screenshot so they hold at any device scale: left and right of the hero
 * (437-842 x 16-124 px), above the door's card (15-1264 x 388-784 px), which
 * holds seven coloured pictures. Anything of either in here and an undrawn
 * world counts as drawn. At scale 0.5 the login UI is half as wide and as
 * high, in the middle of the same two edges.
 *
 * Checked 2026-12-25 on five loads of the door: healthy worlds 16 to 33
 * colours a row at scale 1, 16 and 19 at 0.5; the same shots with the world
 * painted flat 1.0.
 */
export const BACKDROP_RECTS = [
  { x0: 0.0, y0: 0.0, x1: 0.32, y1: 0.47 },
  { x0: 0.68, y0: 0.0, x1: 1.0, y1: 0.47 },
];

/** The backdrop threshold at a device scale (calibrated at 1 and 0.5). */
export function thresholdFor(scale) {
  return scale < 1 ? COLOUR_THRESHOLD_SMALL : COLOUR_THRESHOLD;
}

/** The backdrop measure: colours a row in `rects` after a BLOCK x BLOCK average. */
export function backdropScore(img, rects = BACKDROP_RECTS) {
  return rowColours(blockAverage(img, BLOCK), rects);
}

/** Whether two git shas name the same commit: one a prefix of the other, both 7 or more hex digits. */
export function shaMatches(a, b) {
  const x = String(a ?? '').toLowerCase();
  const y = String(b ?? '').toLowerCase();
  if (!/^[0-9a-f]{7,40}$/.test(x) || !/^[0-9a-f]{7,40}$/.test(y)) return false;
  return x.startsWith(y) || y.startsWith(x);
}

/** The BUILD_SHA a page's HTML carries: a string, '' when unstamped, null when absent. */
export function buildShaOf(html) {
  const m = /^[ \t]*const BUILD_SHA = '([0-9a-fA-F]*)';[ \t]*$/m.exec(html);
  return m ? m[1] : null;
}

/**
 * The version check on one request URL (#1955): null when it passes, or why it
 * does not. Only URLs under `<base>assets/` are checked; the CJK face keeps
 * its bare name by decision (src/web_assets/version.rs).
 */
export function versionProblem(url, base, sha) {
  let u;
  try {
    u = new URL(url);
  } catch {
    return null;
  }
  const assets = new URL('assets/', base);
  if (u.origin !== assets.origin || !u.pathname.startsWith(assets.pathname)) return null;
  if (u.pathname === new URL(CJK_FACE, assets).pathname) return null;
  const v = u.searchParams.get('v');
  if (v === null) return 'no ?v=';
  if (!shaMatches(v, sha)) return `?v=${v} is not ${sha}`;
  return null;
}

// ---------------------------------------------------------------------------
// --self-test

function encodePng(width, height, rgba, alpha) {
  const bpp = alpha ? 4 : 3;
  const stride = width * bpp;
  const px = Buffer.alloc(height * stride);
  for (let p = 0; p < width * height; p += 1) {
    for (let k = 0; k < bpp; k += 1) px[p * bpp + k] = rgba[p * 4 + k];
  }
  // Every filter type in turn, so the decoder's five are all exercised.
  const raw = Buffer.alloc(height * (stride + 1));
  for (let y = 0; y < height; y += 1) {
    const filter = y % 5;
    raw[y * (stride + 1)] = filter;
    for (let x = 0; x < stride; x += 1) {
      const cur = px[y * stride + x];
      const a = x >= bpp ? px[y * stride + x - bpp] : 0;
      const b = y > 0 ? px[(y - 1) * stride + x] : 0;
      const c = x >= bpp && y > 0 ? px[(y - 1) * stride + x - bpp] : 0;
      let pred = 0;
      if (filter === 1) pred = a;
      else if (filter === 2) pred = b;
      else if (filter === 3) pred = (a + b) >> 1;
      else if (filter === 4) {
        const p = a + b - c;
        const pa = Math.abs(p - a);
        const pb = Math.abs(p - b);
        const pc = Math.abs(p - c);
        pred = pa <= pb && pa <= pc ? a : pb <= pc ? b : c;
      }
      raw[y * (stride + 1) + 1 + x] = (cur - pred) & 0xff;
    }
  }
  const chunk = (type, data) => {
    const len = Buffer.alloc(4);
    len.writeUInt32BE(data.length);
    const body = Buffer.concat([Buffer.from(type, 'latin1'), data]);
    const crc = Buffer.alloc(4);
    crc.writeUInt32BE(crc32(body));
    return Buffer.concat([len, body, crc]);
  };
  const ihdr = Buffer.alloc(13);
  ihdr.writeUInt32BE(width, 0);
  ihdr.writeUInt32BE(height, 4);
  ihdr[8] = 8;
  ihdr[9] = alpha ? 6 : 2;
  const z = deflateSync(raw);
  // Two IDAT chunks, as a large PNG has.
  const half = z.length >> 1;
  return Buffer.concat([
    Buffer.from([137, 80, 78, 71, 13, 10, 26, 10]),
    chunk('IHDR', ihdr),
    chunk('IDAT', z.subarray(0, half)),
    chunk('IDAT', z.subarray(half)),
    chunk('IEND', Buffer.alloc(0)),
  ]);
}

function selfTest() {
  let failed = 0;
  const check = (name, ok) => {
    console.log(`${ok ? 'ok  ' : 'FAIL'} ${name}`);
    if (!ok) failed += 1;
  };

  // A noisy picture that makes every filter's predictor matter.
  const w = 37;
  const h = 23;
  const rgba = Buffer.alloc(w * h * 4);
  let s = 12345;
  for (let i = 0; i < rgba.length; i += 1) {
    s = (s * 1103515245 + 12345) >>> 0;
    rgba[i] = (s >>> 16) & 0xff;
  }
  for (const alpha of [false, true]) {
    const img = decodePng(encodePng(w, h, rgba, alpha));
    let same = img.width === w && img.height === h;
    for (let i = 0; same && i < rgba.length; i += 1) {
      const want = !alpha && i % 4 === 3 ? 255 : rgba[i];
      if (img.rgba[i] !== want) same = false;
    }
    check(`PNG round trip, ${alpha ? 'RGBA' : 'RGB'}, all five filters`, same);
  }
  let threw = false;
  try {
    decodePng(Buffer.from('not a png at all'));
  } catch {
    threw = true;
  }
  check('PNG decode refuses a non-PNG', threw);

  // Colour counting on a 100x100 picture. Left half: a vertical gradient, a
  // new 5-bit colour every row. Right half: 5 stripes 10 px wide in colours
  // distinct at 5 bits, and in row 0 a single stray pixel of a sixth colour.
  const W = 100;
  const H = 100;
  const pic = Buffer.alloc(W * H * 4, 255);
  for (let y = 0; y < H; y += 1) {
    for (let x = 0; x < W; x += 1) {
      const i = (y * W + x) * 4;
      if (x < 50) {
        pic.set([(y * 8) & 0xff, (y * 8) >> 8 << 6, 40], i);
      } else {
        const stripe = Math.floor((x - 50) / 10);
        pic.set([stripe * 48, 255 - stripe * 48, 128], i);
      }
    }
  }
  pic.set([7, 200, 7], 75 * 4);
  const img = { width: W, height: H, rgba: pic };
  const left = [{ x0: 0, y0: 0, x1: 0.5, y1: 1 }];
  const right = [{ x0: 0.5, y0: 0, x1: 1, y1: 1 }];
  check('a vertical gradient counts 1 a row', rowColours(img, left) === 1);
  check('five stripes count 5 a row, a stray pixel below MIN_PIXELS does not', rowColours(img, right) === 5);
  check('the stray pixel counts with minPixels 1', rowColours(img, right, 5, 1) === 5 + 1 / H);
  check('both halves count 6 a row', rowColours(img, [...left, ...right]) === 6);
  check('only rows a rect crosses are averaged', rowColours(img, [{ x0: 0.5, y0: 0.5, x1: 1, y1: 0.6 }]) === 5);
  // Two rects overlapping by 4 px inside the first 10 px stripe: counted
  // twice, its pixels would reach minPixels 11 and count beside the gradient.
  const overlap = [{ x0: 0, y0: 0, x1: 0.55, y1: 1 }, { x0: 0.51, y0: 0, x1: 1, y1: 1 }];
  check('overlapping rects count a pixel once', rowColours(img, overlap, 5, 11) === 1);
  const near = { width: 2, height: 1, rgba: Buffer.from([16, 16, 16, 255, 23, 23, 23, 255]) };
  check('colours in one 5-bit bucket count once', rowColours(near, [{ x0: 0, y0: 0, x1: 1, y1: 1 }], 5, 1) === 1);
  // An undrawn world: one flat colour with a +-1 dither on each channel, red
  // and blue alternating along the row, green down the column, every pair
  // split across 7-bit buckets (81|82, 103|104, 121|122).
  const DW = 16;
  const DH = 16;
  const dither = Buffer.alloc(DW * DH * 4, 255);
  for (let y = 0; y < DH; y += 1) {
    for (let x = 0; x < DW; x += 1) {
      dither.set([81 + (x % 2), 103 + (y % 2), 121 + ((x >> 1) % 2)], (y * DW + x) * 4);
    }
  }
  const flat = { width: DW, height: DH, rgba: dither };
  const all = [{ x0: 0, y0: 0, x1: 1, y1: 1 }];
  check('a dithered flat colour counts 4 a row on a fixed grid', rowColours(flat, all, 7, 2, false) === 4);
  check('and 1 a row with the buckets shifted', rowColours(flat, all) === 1);
  check('and 1 a row after the block average', backdropScore(flat, all) === 1);
  const avg = blockAverage(flat, 4);
  check('the block average shrinks by 4 and means each block',
    avg.width === 4 && avg.height === 4 && avg.rgba[0] === 82 && avg.rgba[1] === 104 && avg.rgba[2] === 122);
  check('a partial block at the edge is dropped', blockAverage({ width: 9, height: 5, rgba: Buffer.alloc(180) }, 4).width === 2);
  // A dither the block average leaves behind: blocks whose means round to
  // 115 or 116 and 147 or 148, as a blocked load measured on 2026-12-01.
  const lumpy = Buffer.alloc(DW * DH * 4, 255);
  for (let y = 0; y < DH; y += 1) {
    for (let x = 0; x < DW; x += 1) {
      const bx = x >> 2;
      lumpy.set([115 + (bx % 2), 147 + ((bx >> 1) % 2), 169], (y * DW + x) * 4);
    }
  }
  const lumps = { width: DW, height: DH, rgba: lumpy };
  check('block means split by a fixed grid count 4 a row', rowColours(blockAverage(lumps, 4), all, 7, 1, false) === 4);
  check('and 1 a row with the buckets shifted', backdropScore(lumps, all) === 1);
  // The shift is chosen per channel: a wide spread keeps its count.
  check('a channel the shift cannot merge keeps its colours', rowColours(img, right, 7, 5) === 5);
  check('scale 1 keeps the threshold of 3.2, scale 0.5 takes 2.6', thresholdFor(1) === 3.2 && thresholdFor(0.5) === 2.6);
  check('a picture no rect crosses counts 0', rowColours(img, [{ x0: 0, y0: 0, x1: 0, y1: 1 }]) === 0);

  // The sha prefix match.
  const full = '5a3793c0d1e2f3a4b5c6d7e8f9a0b1c2d3e4f5a6';
  check('a short sha matches its full sha', shaMatches('5a3793c', full));
  check('a longer abbreviation matches too', shaMatches('5a3793c0d1', full));
  check('the full sha matches a short one', shaMatches(full, '5A3793C'));
  check('another commit does not match', !shaMatches('5a3793d', full));
  check('an empty BUILD_SHA does not match', !shaMatches('', full));
  check('a 6-digit prefix is too short', !shaMatches('5a3793', full));
  check('BUILD_SHA read from the page', buildShaOf("<script>\n        const BUILD_SHA = '5a3793c';\n") === '5a3793c');
  check('an unstamped page reads empty', buildShaOf("    const BUILD_SHA = '';\n") === '');
  check('a page without the line reads null', buildShaOf('// const BUILD_SHA = \'5a3793c\'; in a comment') === null);

  // The version check on URLs.
  const base = 'https://example.github.io/site/';
  check('a versioned shader passes', versionProblem(`${base}assets/shaders/sky.wesl?v=5a3793c`, base, full) === null);
  check('a bare shader fails', versionProblem(`${base}assets/shaders/sky.wesl`, base, full) === 'no ?v=');
  check('another build\'s shader fails', versionProblem(`${base}assets/shaders/sky.wesl?v=0000000`, base, full) !== null);
  check('the CJK face is exempt', versionProblem(`${base}assets/fonts/NotoSansCJKsc-Regular.otf`, base, full) === null);
  check('another file under fonts/ is not', versionProblem(`${base}assets/fonts/Other.otf`, base, full) === 'no ?v=');
  check('the page itself is not checked', versionProblem(`${base}index.html`, base, full) === null);
  check('another site is not checked', versionProblem('https://example.org/site/assets/x.wesl', base, full) === null);
  check('a sibling path is not checked', versionProblem('https://example.github.io/site/assetsx/a', base, full) === null);

  console.log(failed ? `${failed} self-test check(s) failed` : 'self-test passed');
  return failed ? 1 : 0;
}

// ---------------------------------------------------------------------------
// The live check.

const sleep = (ms) => new Promise((r) => setTimeout(r, ms));

async function main() {
  const { values: opt } = parseArgs({
    options: {
      'self-test': { type: 'boolean', default: false },
      chrome: { type: 'string' },
      url: { type: 'string', default: LIVE_URL },
      out: { type: 'string', default: 'exports/smoke' },
      profile: { type: 'string' },
      sha: { type: 'string' },
      'wait-timeout': { type: 'string', default: '600' },
      'expect-version': { type: 'string' },
      timeout: { type: 'string', default: '300' },
      'min-seconds': { type: 'string', default: '90' },
      renderer: { type: 'string', default: 'webgl2' },
      block: { type: 'string', multiple: true, default: [] },
      'no-sandbox': { type: 'boolean', default: false },
      'keep-shots': { type: 'boolean', default: false },
      'device-scale': { type: 'string', default: '1' },
      'shot-timeout': { type: 'string', default: '30' },
      'cpu-throttle': { type: 'string', default: '1' },
    },
  });
  if (opt['self-test']) return selfTest();
  if (!opt.chrome) {
    console.error('smoke_check: --chrome <binary> is required (or --self-test)');
    return 1;
  }
  for (const [name, v] of [['--sha', opt.sha], ['--expect-version', opt['expect-version']]]) {
    if (v !== undefined && !/^[0-9a-fA-F]{7,40}$/.test(v)) {
      console.error(`smoke_check: ${name} '${v}' is not a git sha`);
      return 1;
    }
  }
  if (!['webgl2', 'webgpu', 'auto'].includes(opt.renderer)) {
    console.error(`smoke_check: --renderer '${opt.renderer}' is not webgl2, webgpu or auto`);
    return 1;
  }
  const base = new URL(opt.url.endsWith('/') ? opt.url : `${opt.url}/`).href;
  const scale = Number(opt['device-scale']);
  const shotTimeout = Number(opt['shot-timeout']) * 1000;
  const throttle = Number(opt['cpu-throttle']);
  if (!(scale > 0 && scale <= 4) || !(shotTimeout > 0) || !(throttle >= 1)) {
    console.error('smoke_check: --device-scale must be in (0, 4], --shot-timeout over 0, --cpu-throttle 1 or more');
    return 1;
  }
  const threshold = thresholdFor(scale);
  const waitTimeout = Number(opt['wait-timeout']) * 1000;
  const timeout = Number(opt.timeout) * 1000;
  const minMs = Number(opt['min-seconds']) * 1000;

  mkdirSync(opt.out, { recursive: true });
  const logFile = join(opt.out, 'log.txt');
  writeFileSync(logFile, '');
  const t0 = Date.now();
  const stamp = () => ((Date.now() - t0) / 1000).toFixed(1).padStart(7);
  const log = (line) => appendFileSync(logFile, `${stamp()} ${line}\n`);
  const failures = [];
  const fail = (kind, detail) => {
    const line = `FAIL ${kind}: ${detail}`;
    failures.push(line);
    log(line);
  };
  const summary = [];
  const note = (line) => {
    summary.push(line);
    log(`[summary] ${line}`);
  };
  note(`site ${base}`);

  note(`--sha: ${opt.sha ? `${opt.sha}, waited for` : 'off, whatever build is live'}`);
  note(`--expect-version: ${opt['expect-version'] ? `${opt['expect-version']}, every assets/ request checked` : 'off, assets/ ?v= not checked'}`);

  // 1. The live page's build: with --sha, wait until it is that one. Every
  // fetch, and the browser's load below, carries a smoke=<ms> query no edge
  // cache has seen (Pages caches for about 10 minutes; the app ignores keys
  // it does not know, src/boot_params.rs).
  const fresh = () => `smoke=${Date.now()}`;
  let liveSha = null;
  {
    const deadline = Date.now() + (opt.sha ? waitTimeout : 0);
    let seen;
    for (;;) {
      try {
        const res = await fetch(`${base}?${fresh()}`, { cache: 'no-store', headers: { 'cache-control': 'no-cache' } });
        const html = await res.text();
        const live = res.ok ? buildShaOf(html) : null;
        if (live !== seen) log(`[page] HTTP ${res.status}, BUILD_SHA '${live}'`);
        seen = live;
        if (opt.sha ? shaMatches(live, opt.sha) : live !== null) {
          liveSha = live;
          break;
        }
      } catch (e) {
        log(`[page] ${e.message}`);
      }
      if (Date.now() >= deadline) {
        if (opt.sha) {
          fail('build', `the page still carries BUILD_SHA '${seen}', not ${opt.sha}, after ${opt['wait-timeout']} s`);
        } else {
          fail('build', `could not read the page's BUILD_SHA (last seen: '${seen}')`);
        }
        return finish();
      }
      await sleep(15000);
    }
    note(`live BUILD_SHA '${liveSha}'${opt.sha ? `, matched after ${((Date.now() - t0) / 1000).toFixed(0)} s` : ''}`);
  }

  // The WebGPU bundle is never run here (the runner draws WebGL2), so its
  // files are only asked for, at the version the page would ask for. The
  // packed program is the deploy's: a local site has none.
  const webgpu = ['symbios-overlands-webgpu.js', 'symbios-overlands-webgpu_bg.wasm'];
  if (liveSha) webgpu.push('symbios-overlands-webgpu_bg.wasm.br');
  for (const file of webgpu) {
    const url = `${base}${file}${liveSha ? `?v=${liveSha}` : ''}`;
    try {
      const res = await fetch(url, { cache: 'no-store' });
      await res.body?.cancel();
      log(`[webgpu] HTTP ${res.status} ${url}`);
      if (res.status !== 200) fail('webgpu bundle', `${res.status} ${url}`);
    } catch (e) {
      fail('webgpu bundle', `${e.message} ${url}`);
    }
  }
  note(`WebGPU bundle: ${webgpu.length} files fetched, not run`);

  // 2. The browser: a fresh profile, a debugging port of its own choosing,
  // WebGL2 on SwiftShader since a runner has no GPU.
  const ownProfile = !opt.profile;
  const profile = opt.profile ?? mkdtempSync(join(tmpdir(), 'smoke-check-'));
  if (!ownProfile) {
    if (existsSync(profile)) {
      console.error(`smoke_check: --profile ${profile} exists; a check needs a fresh profile`);
      return 1;
    }
    mkdirSync(profile, { recursive: true });
  }
  const args = [
    '--headless=new',
    `--user-data-dir=${profile}`,
    '--remote-debugging-port=0',
    '--remote-allow-origins=*',
    '--no-first-run',
    '--no-default-browser-check',
    `--window-size=${WIDTH},${HEIGHT}`,
    '--use-angle=swiftshader',
    '--enable-unsafe-swiftshader',
    '--ignore-gpu-blocklist',
    '--disable-background-timer-throttling',
    '--disable-renderer-backgrounding',
    '--disable-backgrounding-occluded-windows',
    '--mute-audio',
  ];
  if (opt['no-sandbox']) args.push('--no-sandbox');
  args.push('about:blank');
  log(`[chrome] ${opt.chrome} ${args.join(' ')}`);
  const chromeErr = join(opt.out, 'chrome-stderr.txt');
  writeFileSync(chromeErr, '');
  const chrome = spawn(opt.chrome, args, { stdio: ['ignore', 'ignore', 'pipe'] });
  chrome.stderr.on('data', (d) => appendFileSync(chromeErr, d));
  let chromeExited = false;
  chrome.on('exit', (code, sig) => {
    chromeExited = true;
    log(`[chrome] exited ${code ?? sig}`);
  });
  chrome.on('error', (e) => {
    chromeExited = true;
    log(`[chrome] ${e.message}`);
  });
  const stopChrome = async () => {
    if (!chromeExited) {
      chrome.kill('SIGTERM');
      for (let i = 0; i < 50 && !chromeExited; i += 1) await sleep(100);
      if (!chromeExited) chrome.kill('SIGKILL');
    }
    if (ownProfile) {
      try {
        rmSync(profile, { recursive: true, force: true });
      } catch { /* a temp folder left behind is harmless */ }
    }
  };
  process.on('exit', () => {
    if (!chromeExited) chrome.kill('SIGKILL');
  });

  let ws;
  try {
    const portFile = join(profile, 'DevToolsActivePort');
    let port = null;
    for (let i = 0; i < 300 && port === null && !chromeExited; i += 1) {
      if (existsSync(portFile)) {
        const first = readFileSync(portFile, 'utf8').split('\n')[0];
        if (/^\d+$/.test(first)) port = first;
      }
      if (port === null) await sleep(100);
    }
    if (port === null) throw new Error('the browser did not open a debugging port within 30 s (see chrome-stderr.txt)');
    let page = null;
    for (let i = 0; i < 50 && !page; i += 1) {
      try {
        const targets = await (await fetch(`http://127.0.0.1:${port}/json/list`)).json();
        page = targets.find((t) => t.type === 'page');
      } catch { /* not ready yet */ }
      if (!page) await sleep(100);
    }
    if (!page) throw new Error('no page target');
    const version = await (await fetch(`http://127.0.0.1:${port}/json/version`)).json();
    note(`browser ${version.Browser}`);
    ws = new WebSocket(page.webSocketDebuggerUrl);
    await new Promise((resolve, reject) => {
      ws.onopen = resolve;
      ws.onerror = () => reject(new Error('the debugging socket did not open'));
    });
  } catch (e) {
    fail('browser', e.message);
    await stopChrome();
    return finish();
  }

  // 3. CDP plumbing.
  let nextId = 1;
  const pending = new Map();
  const send = (method, params = {}, sessionId) =>
    new Promise((resolve) => {
      const id = nextId++;
      pending.set(id, resolve);
      const msg = { id, method, params };
      if (sessionId) msg.sessionId = sessionId;
      ws.send(JSON.stringify(msg));
    });
  const strip = (cdpArgs) =>
    cdpArgs
      .map((a) => (a.value !== undefined ? String(a.value) : a.description ?? a.type))
      .filter((s) => !/^(color|font|background|padding)[-:]/.test(s) && !/^\s*$/.test(s))
      .join(' ')
      .replace(/%c/g, '');

  const PANIC = /panicked at/;
  const PIPELINE = new RegExp(
    [
      'validation error',
      'wgpu error',
      'create_(render|compute)_pipeline',
      'pipeline.*(error|failed|invalid)',
      'shader.*(compilation|validation).*(error|failed)',
      'GL_INVALID',
      'WebGL: INVALID',
      'CONTEXT_LOST',
    ].join('|'),
    'i',
  );
  const urls = new Map();
  const sessions = new Map();
  const blocked = opt.block;
  let seedingAt = null;
  let navAt = null;
  let bundle = null;
  let requests = 0;
  const failCounts = new Map();
  // One failure line per kind and detail; repeats are counted in the log only.
  const failOnce = (kind, detail) => {
    const key = `${kind}|${detail}`;
    const n = (failCounts.get(key) ?? 0) + 1;
    failCounts.set(key, n);
    if (n === 1) fail(kind, detail);
  };
  // The site is its base URL and below; anything else (the login page's
  // Bluesky feed, public.api.bsky.app) is another host's answer to a shared CI
  // address, logged and counted but not failed.
  const underSite = (url) => (url ?? '').startsWith(base) || url === base.slice(0, -1);
  const thirdParty = [];
  const otherHost = (what) => {
    thirdParty.push(what);
    log(`[other host] ${what}`);
  };

  const textCheck = (where, text, isError) => {
    if (PANIC.test(text)) failOnce('panic', `[${where}] ${text.slice(0, 300)}`);
    else if (PIPELINE.test(text)) failOnce('pipeline', `[${where}] ${text.slice(0, 300)}`);
    else if (isError) failOnce('console error', `[${where}] ${text.slice(0, 300)}`);
  };

  const enableTarget = async (sessionId) => {
    await send('Runtime.enable', {}, sessionId);
    await send('Log.enable', {}, sessionId);
    await send('Network.enable', {}, sessionId);
    await send('Network.setCacheDisabled', { cacheDisabled: true }, sessionId);
    if (blocked.length) await send('Network.setBlockedURLs', { urls: blocked }, sessionId);
  };

  ws.onmessage = (ev) => {
    onEvent(JSON.parse(ev.data)).catch((e) => log(`[cdp] handling an event: ${e.stack ?? e}`));
  };
  const onEvent = async (msg) => {
    if (msg.id && pending.has(msg.id)) {
      pending.get(msg.id)(msg.result ?? { error: msg.error });
      pending.delete(msg.id);
      return;
    }
    const where = msg.sessionId ? sessions.get(msg.sessionId) ?? 'worker' : 'page';
    const p = msg.params ?? {};
    switch (msg.method) {
      case 'Target.attachedToTarget': {
        sessions.set(p.sessionId, p.targetInfo.type);
        log(`[attach] ${p.targetInfo.type} ${p.targetInfo.url}`);
        await enableTarget(p.sessionId);
        await send('Runtime.runIfWaitingForDebugger', {}, p.sessionId);
        break;
      }
      case 'Runtime.consoleAPICalled': {
        const text = strip(p.args);
        log(`[${where}] console.${p.type}: ${text.slice(0, 600)}`);
        if (seedingAt === null && text.includes(SEEDING_LINE)) {
          seedingAt = Date.now();
          note(`seeding started ${((seedingAt - navAt) / 1000).toFixed(1)} s after navigation`);
        }
        // Bevy's wasm log writes every level through console.log, the level
        // as the line's first word.
        textCheck(where, text, p.type === 'error' || p.type === 'assert' || /^ERROR\b/.test(text));
        break;
      }
      case 'Runtime.exceptionThrown': {
        const d = p.exceptionDetails;
        const text = d.exception?.description ?? d.text;
        log(`[${where}] EXCEPTION: ${text.slice(0, 800)}`);
        if (PANIC.test(text)) failOnce('panic', `[${where}] ${text.slice(0, 300)}`);
        else failOnce('exception', `[${where}] ${text.slice(0, 300)}`);
        break;
      }
      case 'Log.entryAdded': {
        const e = p.entry;
        log(`[${where}] log.${e.level} ${e.source}: ${e.text.slice(0, 400)} ${e.url ?? ''}`);
        // Network errors arrive here as well as through Network.*; those are
        // judged there, with blocked and other hosts' URLs set aside.
        if (e.source === 'network') break;
        // Another host's refusal the browser reports as text ("Access to fetch
        // at '<url>' ... blocked by CORS policy") is that host's, as above.
        {
          const target = /^Access to \w+ at '([^']+)'/.exec(e.text)?.[1] ?? e.url;
          if (e.level === 'error' && target && /^https?:/.test(target) && !underSite(target)) {
            otherHost(`${e.text.slice(0, 200)}`);
            break;
          }
        }
        textCheck(where, e.text, e.level === 'error');
        break;
      }
      case 'Network.requestWillBeSent': {
        const url = p.request.url;
        urls.set(p.requestId, url);
        requests += 1;
        if (/\/symbios-overlands(-webgpu)?\.js(\?|$)/.test(url)) {
          bundle = url;
          log(`[bundle] ${url}`);
          if (opt.sha) {
            const v = new URL(url).searchParams.get('v');
            if (!shaMatches(v, opt.sha)) failOnce('build', `the page loaded ${url}, not build ${opt.sha}`);
          }
        }
        if (liveSha && underSite(url) && /\/symbios-overlands(-webgpu)?_bg\.wasm(\?|$)/.test(url)) {
          failOnce('packed program', `the page took the plain ${url}: its log says why`);
        }
        if (opt['expect-version']) {
          const why = versionProblem(url, base, opt['expect-version']);
          if (why) failOnce('version', `${url}: ${why}`);
        }
        break;
      }
      case 'Network.responseReceived': {
        const { status, url } = p.response;
        if (status >= 400) {
          log(`[${where}] HTTP ${status} ${url}`);
          if (underSite(url)) failOnce('http', `${status} ${url}`);
          else otherHost(`${status} ${url}`);
        }
        break;
      }
      case 'Network.loadingFailed': {
        const url = urls.get(p.requestId) ?? '(unknown url)';
        log(`[${where}] FAILED ${p.errorText} ${p.type ?? ''} ${p.blockedReason ?? ''} ${url}`);
        if (p.blockedReason === 'inspector') break; // our own --block
        if (underSite(url)) failOnce('load', `${p.errorText} ${url}`);
        else otherHost(`${p.errorText}${p.canceled ? ' (cancelled)' : ''} ${url}`);
        break;
      }
      default:
        break;
    }
  };

  await send('Page.enable');
  await enableTarget(undefined);
  // The viewport, exactly: a headless window's chrome eats into its size, by
  // an amount that differs between builds.
  await send('Emulation.setDeviceMetricsOverride', { width: WIDTH, height: HEIGHT, deviceScaleFactor: scale, mobile: false });
  if (throttle > 1) await send('Emulation.setCPUThrottlingRate', { rate: throttle });
  note(`device scale ${scale} (screenshots ${Math.round(WIDTH * scale)}x${Math.round(HEIGHT * scale)}), threshold ${threshold}, shot timeout ${opt['shot-timeout']} s${throttle > 1 ? `, CPU throttled ${throttle}x` : ''}`);
  await send('Target.setAutoAttach', { autoAttach: true, waitForDebuggerOnStart: true, flatten: true });
  if (blocked.length) note(`blocked: ${blocked.join(' ')}`);
  const pageUrl = new URL(`${base}?${fresh()}`);
  if (opt.renderer !== 'auto') pageUrl.searchParams.set('renderer', opt.renderer);
  navAt = Date.now();
  log(`[nav] ${pageUrl.href}`);
  const nav = await send('Page.navigate', { url: pageUrl.href });
  if (nav.errorText || nav.error) fail('load', `navigation: ${nav.errorText ?? JSON.stringify(nav.error)}`);

  // 4. Watch: screenshots once seeding has started, until the backdrop counts
  // as drawn and min-seconds have passed, or the timeout. One capture at a
  // time: one that outlives --shot-timeout is counted and waited for further,
  // since asking again would only queue behind it, and its picture is used
  // whenever it arrives.
  let drawnAt = null;
  let best = 0;
  let shots = 0;
  let lastShot = null;
  let capture = null; // { promise, startedAt }
  let shotTimeouts = 0;
  const shotMs = [];
  const counts = [];
  while (!chromeExited) {
    const now = Date.now();
    if (drawnAt !== null && now - navAt >= minMs) break;
    if (drawnAt === null && now - navAt >= timeout) break;
    if (seedingAt === null) {
      await sleep(1000);
      continue;
    }
    if (!capture) {
      await sleep(SHOT_EVERY_MS);
      capture = { promise: send('Page.captureScreenshot', { format: 'png', optimizeForSpeed: true }), startedAt: Date.now() };
    }
    const left = Math.max(1000, Math.min(shotTimeout, timeout - (Date.now() - navAt) + 1000));
    const res = await Promise.race([capture.promise, sleep(left).then(() => undefined)]);
    if (res === undefined) {
      shotTimeouts += 1;
      log(`[shot] still capturing after ${((Date.now() - capture.startedAt) / 1000).toFixed(1)} s (timeout ${shotTimeouts})`);
      continue;
    }
    const took = Date.now() - capture.startedAt;
    capture = null;
    if (!res?.data) {
      log(`[shot] capture failed after ${(took / 1000).toFixed(1)} s: ${JSON.stringify(res?.error ?? res)}`);
      continue;
    }
    shotMs.push(took);
    shots += 1;
    lastShot = Buffer.from(res.data, 'base64');
    if (opt['keep-shots']) writeFileSync(join(opt.out, `shot-${String(shots).padStart(3, '0')}.png`), lastShot);
    let n = -1;
    try {
      n = Number(backdropScore(decodePng(lastShot)).toFixed(2));
    } catch (e) {
      log(`[shot] ${e.message}`);
    }
    counts.push(n);
    best = Math.max(best, n);
    log(`[shot] ${shots}: ${n} colours a row outside the login UI, captured in ${(took / 1000).toFixed(1)} s`);
    if (drawnAt === null && n >= threshold) {
      drawnAt = Date.now();
      note(`backdrop drawn ${((drawnAt - navAt) / 1000).toFixed(1)} s after navigation (${n} colours a row, threshold ${threshold})`);
    }
  }
  const secs = (ms) => (ms / 1000).toFixed(1);
  note(
    `captures: ${shots} done, ${shotTimeouts} timed out (${opt['shot-timeout']} s)` +
      (shotMs.length ? `; took ${shotMs.map(secs).join(' ')} s` : ''),
  );
  if (chromeExited) fail('browser', 'the browser exited during the check');
  if (seedingAt === null) fail('backdrop', `the app never logged "${SEEDING_LINE}" within ${opt.timeout} s`);
  else if (drawnAt === null) {
    fail(
      'backdrop',
      `not drawn within ${opt.timeout} s: at most ${best} colours a row outside the login UI, threshold ` +
        `${threshold}; look at last.png in ${opt.out} (on CI: the smoke-<attempt> artifact)`,
    );
  }
  if (lastShot) writeFileSync(join(opt.out, 'last.png'), lastShot);
  note(`colours a row, per screenshot: ${counts.join(' ') || '(none)'}`);
  note(`bundle ${bundle ?? '(none loaded)'}; ${requests} requests`);
  note(`other hosts: ${thirdParty.length ? `${thirdParty.length} failed, not counted: ${thirdParty.slice(0, 5).join('; ')}` : 'no failures'}`);
  note(`watched ${((Date.now() - navAt) / 1000).toFixed(1)} s after navigation`);
  try {
    ws.close();
  } catch { /* closing anyway */ }
  await stopChrome();
  return finish();

  function finish() {
    note(`took ${((Date.now() - t0) / 1000).toFixed(1)} s in all`);
    const verdict = failures.length ? `FAILED: ${failures.length} failure(s)` : 'PASSED';
    writeFileSync(join(opt.out, 'summary.txt'), [verdict, ...summary, ...failures].join('\n') + '\n');
    for (const f of failures) console.log(f);
    console.log(`smoke_check ${verdict} - ${opt.out}/summary.txt`);
    return failures.length ? 1 : 0;
  }
}

// Run only as a script, so the pure parts can be imported.
if (import.meta.url === pathToFileURL(process.argv[1]).href) {
  // Exit at once: the fetch keep-alive sockets would hold node for seconds.
  process.exit(await main());
}
