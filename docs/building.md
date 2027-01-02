# Building & running

How to run Symbios Overlands natively, build the WebAssembly bundle, and use
the developer tooling. For what the project *is*, see the [README](../README.md);
for how it's put together, see [architecture.md](architecture.md).

To meet other players the client connects to a `bevy_symbios_multiuser` relay;
the login UI pre-fills a default public instance (editable in the login form).

## Native

```bash
cargo run --profile test-release        # the dev loop - use this one
cargo run --release                     # the shipping build; see the cost below
```

`--profile test-release` is the native dev loop and `--release` is not, which
is the opposite of the usual advice and worth a sentence. `[profile.release]`
here is tuned for exactly one artifact - the wasm bundle `wasm-bindgen` ships -
and carries `lto = "fat"` with `codegen-units = 1`. Measured on this codebase
that is **644 s and 7.97 GB peak RSS** for a link, against **4.75 s and
1.67 GB** for `test-release` ([the table below](#tests-and-quality-gates)).
`test-release` optimises - the terrain and avatar builds are genuinely
unbearable in debug - and drops the whole-program link, so it relinks in
seconds. Everything this crate leans on is optimised in full, the crate itself
lightly and in many small units, so that an edit builds little anew (#2110).
Reach for `--release` when you want
the artifact, not while you are iterating.

(No `--bin` needed - `default-run` names the app. The crate ships a second
binary, the headless [render tool](#developer-tooling), which still wants
`--bin render`.)

The two profiles also differ in what a Bevy **command error** does, which is
deliberate (#1412). Bevy routes an error nothing else handled - a command whose
target was despawned before the queue applied, a system missing a required
parameter - to a fallback handler that panics by default, and that is how a
player's session ended in #1410. The shipped build (`--release`, and the
deployed wasm bundle) installs a handler that logs at `error` instead, so one
stray command cannot abort somebody's session. The dev loop
(`--profile test-release`, which turns `debug_assertions` back on) and the whole
test suite keep the panicking default, because that is where such a failure
should be impossible to walk past. `run()` is the only place allowed to install
the handler, and `gate_contract::only_the_shipped_build_stops_panicking_on_a_command_error`
fails if that stops being true - a handler reachable from a test would leave the
regression tests for #1410 / #1411 asserting nothing.

On Linux the build links Bevy's audio and windowing backends, so their dev
packages have to be present first - ALSA for `bevy_audio`, and Wayland plus
libxkbcommon for `winit`. udev went with gamepad support in the feature trim
(#1576):

```bash
sudo apt-get install -y libasound2-dev libwayland-dev libxkbcommon-dev
```

That is the same set [`ci.yml`](../.github/workflows/ci.yml) installs before it
can build the tests; use your distribution's equivalents elsewhere.

The native build also accepts the same parameters a landmark link encodes:

```bash
cargo run --profile test-release -- \
    --did=did:plc:example \
    --pos=10,5,-3 \
    --rot=90 \
    --pds=https://bsky.social \
    --relay=relay.example.com
```

`--pos` takes `x,z` - height resolved from the heightmap at spawn - or `x,y,z`
for a drop at that height, raised to what the arriving body needs where it would
sink into the ground; `--rot` is the spawn yaw in degrees. `--pds` wants a URL and
`--relay` a bare host. `--did` alone is enough to drop into someone else's
overland.

`--guest` visits the `--did` world without signing in, as a guest, and needs
`--did`:

```bash
cargo run --profile test-release -- --did=alice.bsky.social --guest
```

A guest walks alone and nothing they build or change is saved; a world whose
owner asked apps not to show their account to logged-out users stays closed.
Pictures and sounds a world takes from other websites stay off until switched
on in Settings, for that visit only. Like `--did` alone, the flag enters by
itself only on a fresh start without `--pds` or `--relay`; with either, or
back on the sign-in screen after leaving, the card asks first. A web link has
no such key: a link's card always waits for a click.

## WebAssembly

```bash
rustup target add wasm32-unknown-unknown
# Pin the CLI to the `wasm-bindgen` crate version in Cargo.lock (0.2.128) -
# the CLI refuses a `.wasm` built against a different crate version, so a
# skew between the two breaks the deploy. Bump both together.
cargo install wasm-bindgen-cli --version 0.2.128

# Two builds, two profiles, as deploy.yml (#1665): the off-thread generation
# Web Worker (the slim, no-Bevy `gen-worker`) under `release`'s fat LTO, and
# the app under `deploy`'s thin LTO - its fat link needs 19.4 GB of RAM, more
# than the 16 GB CI runner has (Cargo.toml's [profile.deploy] has the numbers).
cargo build -p gen-worker --release --target wasm32-unknown-unknown
cargo build -p overlands-programs --bin symbios-overlands --profile deploy \
    --target wasm32-unknown-unknown

# Two wasm-bindgen passes: the app, then the worker the app spawns as
# `./gen-worker.js` (both land beside each other in ./dist).
wasm-bindgen --out-dir ./dist --target web --no-typescript \
    --out-name symbios-overlands \
    target/wasm32-unknown-unknown/deploy/symbios-overlands.wasm
wasm-bindgen --out-dir ./dist --target web --no-typescript \
    --out-name gen-worker \
    target/wasm32-unknown-unknown/release/gen-worker.wasm

# The WebGPU bundle (#1670): the app again with Bevy's `webgpu` feature, which
# overrides its default `webgl2` - one binary is one or the other. index.html
# loads it where the browser offers a WebGPU adapter; `?renderer=webgl2` or
# `?renderer=webgpu` picks one and the page remembers it, `?renderer=auto`
# forgets it, and a WebGPU start that fails sends the next week's loads to
# WebGL2. Build it second: it writes the same target/.../deploy path the
# WebGL2 app did, so bind that one first.
cargo build -p overlands-programs --bin symbios-overlands --profile deploy \
    --target wasm32-unknown-unknown --features webgpu
wasm-bindgen --out-dir ./dist --target web --no-typescript \
    --out-name symbios-overlands-webgpu \
    target/wasm32-unknown-unknown/deploy/symbios-overlands.wasm

# index.html imports its bundle's JS relative to itself, so assemble a flat
# site directory (mirrors .github/workflows/deploy.yml):
cp index.html dist/
cp -r assets dist/
cp assets/client-metadata.json dist/   # OAuth client metadata sits at the site root
```

The deploy adds a packed copy of each program (#2126). GitHub Pages sends the
plain one with gzip, some 23 MB; packed with brotli it is about 14, because much
of the program is the same functions built again and again for other types, and
gzip looks back only 32 KB for something it has seen. Few browsers unpack brotli
for a page that asks, so the site carries an unpacker of its own,
[`crates/unpacker`](../crates/unpacker/) (some 90 KB) with `unpack.js` beside it,
and the program is unpacked and compiled while it arrives. `index.html` asks for
the packed copy only where the deploy has written its `BUILD_SHA`, and takes the
plain one when anything goes wrong with the other. To try it on a local site,
write any hex digits into `BUILD_SHA` in `dist/index.html`, and:

```bash
cargo build -p unpacker --release --target wasm32-unknown-unknown
cp target/wasm32-unknown-unknown/release/unpacker.wasm crates/unpacker/unpack.js dist/
node scripts/pack_wasm.mjs dist/symbios-overlands_bg.wasm     # two minutes; writes the .br
node scripts/pack_wasm.mjs --check dist/unpacker.wasm dist/symbios-overlands_bg.wasm
```

Serve `./dist` with any static web server (e.g. `python -m http.server -d dist`).

Note that OAuth sign-in can't complete from a locally served bundle: the OAuth
client metadata pins the redirect URI to the public deployment
(`https://thejanusstream.github.io/symbios-overlands`), so the login
round-trip lands there rather than back on `localhost`. The native build
sidesteps this entirely - it registers the loopback-client `client_id` pattern
instead of the hosted document, opens your system browser, and catches the
redirect on a local listener at `http://127.0.0.1:3456/callback` - so native
sign-in works from a checkout as long as port 3456 is free.

[`deploy.yml`](../.github/workflows/deploy.yml) pins the same version.
Unpinned, the workflow would sit one upstream release away from the CLI being
*newer* than the crate. Note what the pin does and does not buy, because
`Cargo.lock` is git-ignored: the CI checkout has no
lockfile, so `cargo build` there resolves `wasm-bindgen` fresh to the newest
semver-compatible release, while the CLI version is a hand-maintained literal
in the workflow. The two are pinned together *today* (both 0.2.128) and drift
apart on the next upstream release. Patch-level skew has been tolerated in
practice across several deploys, so this is a latent risk rather than a
standing breakage - but if a deploy starts producing glue that fails at
`init`, check that pair first, and bump the workflow literal to whatever a
fresh local resolve puts in `Cargo.lock`.

### Checking the live site after a deploy

The `smoke` job in `deploy.yml` runs after every deploy (#1963): on 2026-11-22
the live world stopped drawing and only a person looking noticed (#1958).
`scripts/smoke_check.mjs` (plain node 24, no npm packages) waits until the live
`index.html` carries the commit's `BUILD_SHA`, then loads the site in headless
Chrome over CDP, WebGL2 on SwiftShader, in real time. It fails on an HTTP
status of 400 or more or a failed load under the site, a console error or an
`ERROR` log line, a wasm panic, a wgpu or pipeline validation error, an
`assets/` request without the build's `?v=` (#1955), or a login backdrop that
is not drawn, or a page that had to take the plain program because the packed
one failed it (#2126). Another host's failure - the login page's Bluesky feed - is
counted in the summary, not failed. The backdrop is judged by pixels: distinct
colours a row in the screen's margins around the login UI, after averaging
4x4 blocks, against a threshold calibrated on separate loads of the healthy
site and of the site with its shaders blocked; the script's header has the
numbers. WebGPU rendering is not covered: the WebGPU bundle's files are
only fetched and must answer 200. What the run wrote (`log.txt`,
`summary.txt`, `chrome-stderr.txt` and the last screenshot) is the run's
`smoke-<attempt>` artifact. CI passes `--device-scale 0.5 --shot-timeout 120
--timeout 900`: the runner renders in software on 4 vCPUs, and at full size
it never finished a screenshot once the world began to build. Re-running a
smoke job after a newer deploy has landed waits for the old build and fails on
it, by design. By hand, against any base URL:

```bash
node scripts/smoke_check.mjs --self-test   # PNG decode, colour count, sha and ?v= checks
node scripts/smoke_check.mjs --chrome /usr/bin/chromium --out exports/smoke
#   --url <base>                  another site than the live one
#   --sha <sha>                   wait until that build is live first
#   --expect-version <sha>        every assets/ request must carry ?v=<sha>
#   --block '*/assets/shaders/*'  the negative control: the world undrawn, so the check fails
```

## Working against a sibling crate

Every `symbios-*` dependency is a published crates.io version, the avatar pair
(`symbios-avatar`, `bevy_symbios_avatar`) included. Overlands tracks whatever
version `Cargo.toml` pins - read it there, not here, so this page cannot go
stale against it.

To develop one of them against overlands without publishing, add a temporary
override to the workspace root `Cargo.toml` rather than editing the dependency
tables:

```toml
[patch.crates-io]
symbios-avatar = { path = "../symbios-avatar" }
bevy_symbios_avatar = { path = "../bevy_symbios_avatar" }
```

**A patch whose version does not match what the graph asks for is silently
ignored.** Cargo does not error on it - it quietly uses the registry crate
instead, so a green run can be testing against a sibling that is not in the
build at all. Check `Cargo.lock` names the path override before believing a
result that depends on it.

Keep the patch out of any commit that is going to be deployed - it is invisible
in the dependency list, and a build that resolves it will not reproduce
anywhere else. `crates/gen-jobs` depends on `symbios-avatar` too (with the
`serde-avatar` feature, for `GenJob::AvatarBuild`); a root `[patch.crates-io]`
covers the whole workspace, so it needs no separate override.

## Tests and quality gates

`scripts/gate.sh` runs every line below, `cargo test --lib` under `--profile
test-release` so that it shares the suite's build. Steps that share no build lock run
side by side, in lanes (tests, the debug profile's checks, the wasm checks), and a step
that passed is not run again while everything that can decide it is the same: every file
git would see, `Cargo.lock`, the toolchain, the command and the flags. It keeps that
record in `target/gate/`, so losing `target/` only costs the time, and CI still runs
fresh on every push. `cargo deny` always runs, as what decides it is an advisory
database that moves overnight.

The library is tested by one program for each crate, and cargo runs them one after another.
The gate runs them at the same time, through
[`scripts/side_by_side.sh`](../scripts/side_by_side.sh): cargo still builds them and says in which folder and with
which environment each runs, and a crate's tests still share one process. All of them took 86 to 101 s so,
beside the doctests, where it took 183 (December 2026, 24 cores, at most 9 GB). By hand, for the whole library:
`scripts/side_by_side.sh cargo test --profile test-release --lib`.

`--patched` runs against `../symbios-avatar` and `../bevy_symbios_avatar` and puts
`Cargo.lock` back, on everything but `cargo deny`, which cannot see a patch and would pin
the lockfile back on the registry. It builds them from read-only copies in
`target/gate/siblings/` holding what `cargo package --list` names, so a test cannot read a
file the published crate leaves out (#1830); edits go to the checkouts. It hands the
patches to the tests in `GATE_CARGO_CONFIG`, one per line, for `tests/shader_compose.rs`,
which runs `cargo metadata --locked` itself and fails without them; until #2003 that call
resolved the lockfile afresh and wrote the registry crates back mid-run. Tests run by hand
with a `--config` patch need the same values in `GATE_CARGO_CONFIG`. `--worker` also
builds the worker and checks it against its budget in `deploy.yml`; `--force` runs
everything; `--isolated` runs the library's tests under nextest as well. After a bump
to crates that have just been published, `--published` compares
their packages with the siblings file for file and, where a `--patched` run passed on that
very source and this tree, runs the checks but not the tests or the doc gate again;
anywhere else it runs the lot.

It says `gate: passed` only when every step it owes has reported a pass and nothing it
read has changed under it, so a lane that dies or an edit during a run reads as a
failure. [`scripts/gate_test.sh`](../scripts/gate_test.sh) holds it to all of that on a
stub toolchain, and runs as a step of the gate whenever a script has changed.

After a pass it sweeps `target/`: incremental folders, and this crate's own results, that
were last written a day or more before the newest of their name beside them. cargo starts
a new one whenever a dependency or a flag changes and never removes the old one; without
the sweep they came to 190 GB in six days. The lines themselves:

```bash
cargo fmt --all -- --check                             # formatting (CI blocks on it)
cargo clippy --all-targets -- -D warnings              # lint, exactly as CI runs it
cargo test --profile test-release --lib                # the library's tests, once (see below)
cargo nextest run --cargo-profile test-release -E 'not kind(lib)'  # all the others
cargo test --profile test-release --doc                # doctests: nextest cannot run them
cargo clean --doc && cargo doc --no-deps --document-private-items  # docs (kept warning-free; see below)
# app + worker still build for web. CI's toolchain action exports this
# RUSTFLAGS, so a warning there is an error; the env replaces
# .cargo/config.toml's per-target rustflags, exactly as it does on CI (#1321)
RUSTFLAGS='-D warnings' cargo check --workspace --target wasm32-unknown-unknown
# and the WebGPU bundle (#1670), whose `webgpu` feature moves code between the
# arms of the `webgl2` cfg build.rs sets
RUSTFLAGS='-D warnings' cargo check -p overlands-programs --target wasm32-unknown-unknown --features webgpu
cargo deny check                                       # advisories and licences
```

While working, build and test the part that was edited ([Project layout](architecture.md#project-layout)
says which is which); the gate runs everything before a commit:

```bash
# a vehicle (crates/vehicles): its own tests, then draw one
cargo test --profile test-release --lib -p overlands-vehicles -p overlands-programs
cargo run --profile test-release --bin render -- --avatar 13
# a piece of the catalogue (crates/catalogue): its own tests, then draw it
cargo test --profile test-release --lib -p overlands-catalogue -p overlands-programs
cargo run --profile test-release --bin render -- --catalogue villa
# a seeded world (crates/worlds): its own tests, then draw one
cargo test --profile test-release --lib -p overlands-worlds -p overlands-programs
cargo run --profile test-release --bin render -- --world 3
# a record, or what is worked out of one (crates/records): its own tests, then everybody's who reads it
cargo test --profile test-release --lib -p overlands-records -p overlands-programs
cargo test --profile test-release --lib
# the drawing tool (crates/render): its own tests, then draw something
cargo test --profile test-release --lib -p overlands-render -p overlands-programs
cargo run --profile test-release --bin render -- --room 3
# the agent client (crates/agent): its own tests, then the program
cargo test --profile test-release --lib -p overlands-agent -p overlands-programs
cargo build --profile test-release --bin agent
# the game (src/): its tests, by name while it is one thing
cargo test --profile test-release --lib -p symbios-overlands weather::
```

`overlands-programs` has no tests. It stands there because cargo turns on what the named packages ask of Bevy
and no more: without it the first run builds a second Bevy.

**The library's tests run with `cargo test --lib`, not with nextest.**
nextest forks a process per test, so every process-global - the panic shadow,
the allocation counters, the offload census, Bevy's task pools - gets a fresh
copy, and a test that depends on one passes there unconditionally. CI runs
`cargo test`, which threads the whole lib through a single process, and
that is the only runner able to see a test reading state another test wrote.
It is also the quick one where tests share what is costly: a fleet of seeded
craft is built once for all of its guards there, and once a guard under nextest.
After touching anything process-global, run it more than once. The gate ran the
library under both until December 2026 (#2110). What only nextest sees is a test
that passes because another ran before it, and running one test alone, as one does
while working, shows that too; `scripts/gate.sh --isolated` runs all of them so.

Every one of those bare invocations covers the crates under `crates/` as well as
the game, because `[workspace] default-members` names them. Without it a
non-virtual workspace selects the root package alone, and the tests of the records,
the vehicles and gen-jobs - the determinism and worker-wire round trips that are
the *only* check of the native/wasm byte-identical claim in `src/offload.rs` - run
in neither the local gate nor CI. If you add a crate under `crates/` and it has tests, add it
to `default-members` or it is untested by default; `tests/layers.rs` says so for
the crates the game was cut into, and that nothing but tests asks for `test-kit`,
the feature behind which the records, the vehicles and the game keep what tests
above them need. So the tests and the programs are built from two sets of those crates.

One check is not a cargo subcommand:

```bash
cargo tree -i openssl   # must report only what proto-blue drags in, and no more
```

Overlands declares reqwest with `default-features = false, features =
["rustls-tls"]`, but `proto-blue-common`/`-oauth`/`-xrpc` declare it *with*
defaults, which unifies `default-tls` back into the graph - and reqwest picks
native-tls whenever `default-tls` is present. So OpenSSL is linked, and
without care it is the backend every native PDS and OAuth request uses.
`default_client` calls `.use_rustls_tls()` explicitly, which fixes the runtime
choice but not the graph: getting OpenSSL out needs proto-blue to declare
`default-features = false` upstream. Run the line above after a
dependency bump so a *new* path to native-tls is noticed rather than
inherited. On wasm none of this applies - reqwest ignores TLS features there,
which is why it went unseen for so long.

The gate profile runs `debug-assertions` and `overflow-checks` **on**, and
must keep doing so. A bare `inherits = "release"` turns both off, which would
leave the `debug_assert!` sites in the crate silent, here and on CI, which tests
under the same profile: unoptimised, the suite took seven to eight times as long
there, and past four hours once the seeded vehicles were drawn in full (#2049).

**Never run the full suite under plain `--release`.** `[profile.release]` is
tuned for one artifact - the wasm bundle `wasm-bindgen` ships - and carries
`lto = "fat"` with `codegen-units = 1`. `cargo test --release` inherits that,
so every test binary pays a whole-program LTO link of the entire Bevy engine.
Measured on one binary, same machine, same relink:

| profile | wall | peak RSS |
| --- | --- | --- |
| `release` (fat LTO) | 644 s | 7.97 GB |
| `test-release` | 4.75 s | 1.67 GB |

At `build.jobs = 6` that is six concurrent 8 GB links - which is what the jobs
pin below is really protecting against. `[profile.test-release]` drops the
whole-program link and optimises by where the time goes: what the crate leans on
in full, the crate itself lightly, in 256 units and incrementally. After a
one-line edit the library's tests build in 90 to 112 s and 8 GB, where `"s"` in
16 units took 149 to 195 s and up to 12 GB, and all of them run in 3,255 CPU
seconds against 4,149 (#2110, 2026-12-26). Note that `[profile.bench]` does **not** work
as an override here: despite the folklore, cargo builds `--release` test targets
with `profile.release`.

**The doc gate starts from an empty `target/doc`.** rustdoc does not write a
crate's documentation in isolation: it merges each run into the cross-crate
files in `target/doc` - `trait.impl/` (every trait's implementors, the auto
traits' among them), `type.impl/` and `search.index/` - reading back what
earlier runs wrote. When the crate's items have changed since the last run it
keeps the crate's old entry beside the new one (a rerun with nothing changed
adds none), so during active work every gate run leaves one more copy for every
later run to read, merge and write out again. Measured on 2026-10-17 (#1689),
same machine, same code:

| `target/doc` | wall | peak RSS |
| --- | --- | --- |
| 77 copies of the crate's entries, 1.4 GB on disk | killed at 183 s | > 49 GB |
| empty | 44 s | 4.4 GB |

The killed run took the desktop's free memory with it, and the slow passes
before it (300 s and more) were the same growth, swapping. `cargo clean --doc`
removes `target/doc` and nothing else - unlike a plain `cargo clean`, or one
with only `--target`, which both remove the whole target directory. CI never
accumulates: `Swatinem/rust-cache` deletes every file outside the build
artifacts before it saves the cache.

`cargo nextest run` does not run doctests - that is a known upstream limitation,
not a configuration gap - so the separate `--doc` line above is part of the gate,
not optional. Without it the single live doctest in `src/diagnostics/anomaly/`
stops being covered.

[`.github/workflows/ci.yml`](../.github/workflows/ci.yml) runs `cargo fmt --all
-- --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test --profile
test-release` and the doc gate on every push and pull request - a stray blank
line fails the build before a single test runs - plus a separate `wasm` job
running the wasm32 check. The doc gate is where link rot gets caught, and the
wasm check is the cheap half of the deploy - both are enforced rather than left
as local conventions, because a local convention is the first step skipped on a
busy day.

The wasm check is deliberately `--workspace` rather than riding on
`default-members`: `--lib` alone would skip `gen-worker`'s binary target, and
a break there surfaces only when the Pages deploy runs `wasm-bindgen` over a
`.wasm` that was never built.

CI does **not** pass `--locked`, and should not: `Cargo.lock` is untracked by
decision (see `.gitignore`), so `--locked` would fail outright for want of a
lockfile to honour.

**The build does not compile a shader; a test composes them.** The WESL
under `assets/shaders/` is composed into WGSL by Bevy's WESL compiler when a
pipeline is first made, at run time - once for each set of shader defs a
pipeline asks for, so every `@if(..)` variant (the prepass, the shadow pass,
the WebGL2 bundle's) fails or passes on its own - and a shader the build
accepts can still fail on screen. [`tests/shader_compose.rs`](../tests/shader_compose.rs)
does at `cargo test` what the game does at run time (#1893): it composes
every shader the way Bevy 0.20's `ShaderCache` does, against the Bevy shader
sources the build resolved (found with `cargo metadata`), under the def sets
the game's pipelines ask for on the desktop and on both web bundles - the
forward pass through the game camera and a bare one, the depth prepass,
shadow maps with and without clipped-depth emulation, deferred, our
`WEATHERED`, `DUSK_TO_DAWN` and `ROOMS` - and validates each composition with naga
as wgpu would, with no GPU. A WESL syntax error, an import that names no
module, a type error or missing field only naga sees, a pipeline stage left
without its entry point, a breakage only the WebGL2 defs reach, and a prepass
or shadow pass reading a view binding the prepass layout lacks (the
`mesh_view_bindings::globals` trap) each fail it. Every def it pushes cites
the Bevy source it comes from; after a Bevy bump, re-derive them there.
[`tests/shader_guards.rs`](../tests/shader_guards.rs) checks that every
file there is WESL and catches the two failures that cost the visual
fidelity epic (#1668) the most time: a WGSL reserved word used as a name
(`patch`, twice), and the terrain or the grass binding more textures than
the WebGL2 build's 16 GLES slots or WebGPU's 16 a stage allow - the WebGPU
terrain uses all 16. What still shows only when the shader draws: a
main-pass binding the pipeline layout lacks (the test checks the prepass
layout only), a uniform whose WGSL layout drifted from its Rust mirror (each
material's own mirror test covers that), GPU limits beyond the bind-group
count and the texture slots above, the GLSL naga writes for the WebGL2
bundle, driver and browser behaviour, and whether it looks right. For those,
render the change and read the render tool's log - a `failed to process
shader` error is the composer's, `failed to create shader module` is naga
refusing the WGSL it composed, and an import that names no module is only a
warning (`has an unresolved import`), after which the pipeline waits for it
for ever and the material never draws; `VERBOSE_SHADER_ERROR=1` names the
pipeline beside an error - and open both web bundles.

### The dependency-bump checklist

Two things the eight-command gate does not cover.

**Read a red `freeze_rigid_body` test after an avian bump as the game's
freeze breaking.** `plain_rigid_body_disabled_cycle` in
[`tests/freeze_rigid_body.rs`](../tests/freeze_rigid_body.rs) inserts and
then removes `RigidBodyDisabled` on a body resting on the ground, asserting a
live ground contact on both sides. Through avian 0.7.0 that cycle corrupted
the physics islands (#740), so it was `#[ignore]`d and fired by hand while
the avatar visuals-edit freeze routed around it; since #1894 the freeze
disables the chassis with it, and the test runs in every gate. Beside it,
`a_re_enabled_body_needs_the_broad_phase_to_find_the_ground_at_once` pins
an avian gap the freeze's release works around: if it fails because avian
now finds a re-enabled body's contact by itself,
`player::rejoin_broad_phase` can go. The file's module docs say what avian
changed in 0.8.0.

**Re-read the doc prose.** `cargo doc` checks that links resolve, not that
sentences are true, so a bump that changes a version literal or an upstream
file path leaves the `//!` headers and this file describing the old world.
Nothing in the gate can catch that.

**Refresh the hosted-editor glyph list on a `bevy_symbios_avatar` bump.**
The Body tab draws sculpting sections it does not own, from
`bevy_symbios_avatar::editor`. The tofu guard
(`every_ui_label_glyph_is_in_the_base_font_set`) walks `src/ui` plus a list of
paths under this crate, so it structurally cannot see that editor's string
literals - and a glyph the bundled faces cannot draw ships as an empty box
that looks like a styled button until someone renders it (#861, #1105, #1257).
`HOSTED_EDITOR_GLYPHS` in [`src/ui/fonts.rs`](../src/ui/fonts.rs) is the
hand-kept floor that IS checked. After a bump, re-scan the dependency's
`src/editor.rs` for non-ASCII characters in string literals and add any that
are new:

```bash
grep -oP '"(?:[^"\\]|\\.)*"' \
    ~/.cargo/registry/src/*/bevy_symbios_avatar-*/src/editor.rs \
    | grep -P '[^\x00-\x7F]'
```

Mind the multi-line literals: a `\`-continued string spans lines, so a
line-oriented scan misses its tail - which is exactly how the `⚠` at
`editor.rs:606` was nearly left out.

**Refresh the hosted audio-editor glyph list on a `bevy_symbios_audio` bump.**
The same law, for the Audio Editor pop-out the room editor hosts from
`bevy_symbios_audio::ui` (#1318: its instrument-selector pencil shipped as an
empty box, and four more of its symbols turned out to be tofu on inspection).
`HOSTED_AUDIO_EDITOR_GLYPHS`, beside `HOSTED_EDITOR_GLYPHS`, is the floor that
IS checked.

**Ask the crate, not a regex.** Since 0.4.9 the dependency ships the report
itself - `print_editor_glyph_inventory`, an `#[ignore]`d test that lexes the
string literals of its own `src/ui`, decoding `\u{…}` escapes (which is how
that editor writes most of its symbols, and how the pencil hid from a
raw-glyph grep). Run it against the **packaged** bytes of the version being
adopted, so what is scanned is what publishes:

```bash
cd /path/to/bevy_symbios_audio && cargo package
cd target/package/bevy_symbios_audio-<version>
cargo test --jobs 6 --features egui --lib print_editor_glyph_inventory \
    -- --nocapture --ignored
```

It prints one `GLYPH <c> U+XXXX <files>` line per code point. **A regex gets
both directions wrong**, which is why this recipe used to be one and is not
any more. Measured on 0.4.10's packaged `src/ui`:

* a raw-glyph scan reads comments as well as literals, so it adds `–`, `→`
  and `✓` - code points that only ever appear in prose *about* glyphs. Two
  of those three do not even draw in the bundled faces (see below), so the
  list would have gained the tofu it exists to prevent;
* it also *misses* every `\u{…}` escape, which is how most of that editor's
  symbols are written - the die `🎲` does not appear in a raw scan at all;
* and a regex that does decode escapes then picks up `⬅` and `✎` from
  test assertions and doc comments, neither of which anything draws.

Three of the code points the lexer itself finds are test FIXTURES and must
NOT be copied into the hosted list: `é` U+00E9, the die `🎲` U+1F3B2, and
U+270E, which the crate's own font tests assert is *not* drawable.
Everything else it prints belongs on the list; 0.4.10 draws thirteen.

Do not guess coverage from the glyph's looks: the bundled Noto Sans is a
Latin/Greek/Cyrillic face and egui's tail is emoji plus a few icons, so `✔`
draws and `✓` does not, `↔` draws and `←` does not. The test is the probe.

The other three `#[ignore]`d tests are probes rather than canaries - they
assert nothing and print measurements - so nothing is owed for them.

### One integration target

Every file in `tests/` is a `mod` of [`tests/main.rs`](../tests/main.rs), which
is the only `[[test]]` target the package declares, and both binaries carry
`test = false`. Each integration target statically links the whole engine, so a
target per file would mean two dozen Bevy links on any `cargo test` that
touches the lib; one target links once. Measured at `build.jobs = 6`, `touch
src/lib.rs && cargo test --no-run` costs **39 s** rather than **1 m 56 s**, and
1 m 34 s of CPU rather than 7 m 45 s.

Because there is one target, targeting a single file's tests is a name filter
rather than a target flag - the module path is part of every test's name:

```bash
cargo test --test integration pds_sanitize
cargo nextest run -E 'test(publish_snapshot::)'
```

`tests/main.rs` carries the rule for what may be added there: one target means
one process under `cargo test`, so a test that needs a private copy of a
process-global - the panic shadow, the allocation counters, the offload census -
is not safe as a module and needs its own target with the reason written
down. nextest still runs each test in its own process either way.

Note: [`.cargo/config.toml`](../.cargo/config.toml) pins `build.jobs = 6` -
each target links a full Bevy binary, and an uncapped parallel link can exhaust
RAM on smaller machines. With one integration target the suite itself is cheap,
but the app and the render bin still link full engines beside it. The same file
carries the `getrandom_backend="wasm_js"` rustflag for local wasm builds:
`symbios-avatar` pulls `getrandom` 0.3 transitively, early 0.3 refused to build
for `wasm32-unknown-unknown` without a cfg naming its backend, and cargo
configs do not propagate from a dependency to its dependents (#1055). Since
0.3.4 the `wasm_js` feature alone selects that backend, which is why the gate's
wasm line and both CI workflows build without the cfg: their `RUSTFLAGS`
replaces the per-target rustflags, and the graph no longer needs them. A wasm
build run from outside the repo root will not see either setting.

## Cargo features

The crate ships one optional feature, `alloc-trace` (native only). It wraps the
global allocator and prints a backtrace for every allocation of 16 MiB or more -
the first 24 in full, then a one-line size report every 128th, so a per-frame
churn doesn't drown stderr:

```bash
cargo run --release --bin symbios-overlands --features alloc-trace 2>/tmp/alloc.log
```

It exists to put names to the giant-buffer churn the wasm allocation tracker can
only count: wasm cannot produce a callstack, and the same code runs natively. No
`RUST_BACKTRACE` needed - the tracer force-captures. Off by default and
zero-cost in ordinary builds; see [diagnostics.md](diagnostics.md) for the
memory metrics it complements.

## Developer tooling

**Headless render tool** - renders any avatar / catalogue entry / primitive /
room / dumped generator JSON through the real spawn path into a multi-angle
contact-sheet PNG, or the whole compiled world through the game's own
pipeline into a still or an animated clip, so geometry, materials and the
world itself can be validated without in-game screenshots:

```bash
cargo run --bin render -- --catalogue medieval_castle
cargo run --bin render -- --avatar did:plc:example
cargo run --bin render -- --prim cuboid
cargo run --bin render -- --room 3            # whole seeded room, by seed or DID
cargo run --bin render -- --world 3           # the seeded WORLD as the game builds it
cargo run --bin render -- --world did:plc:x --world-record room.json   # ...or an edited record
cargo run --bin render -- --terrain 3        # the room's GROUND: heightmap + splat
cargo run --bin render -- --wear satchel      # a wearable, actually worn
cargo run --bin render -- --rigged avatar.json # a rigged body from its record, dressed
cargo run --bin render -- --figures 0..8      # eight avatars as the game pictures them to choose from
cargo run --bin render -- --generator /tmp/x.json  # a dumped + edited Generator,
#                                              # drawn as a room record keeps it
cargo run --bin render -- --play-view --lineup 12,40,7 --reference-figure
#                                              # several subjects at the
#                                              # chase camera's own range
```

A `--generator` file is sanitised as a room record's generator is before it
is drawn (a body's with `--body`, below) (#1486): the sanitiser keeps a
`BlobGroup`'s first 16 elements, and a 34-element animal drew whole here
while the world drew it without legs. Each place the file is not drawn as
written is printed before its size, one line a place - a list cut short as
one line (`/elements: 40 items, a record keeps 16 - /elements/16..39 are
dropped and not drawn`), a value pulled into range with what is drawn, a
key this build does not read. A value an open union reads as its stand-in
(a prop mapping `"Needle"`, which is a texture and not a prop shape; a blob
shape from a newer engine) cannot be written back, so the file is drawn as
the stand-in with one line naming it, and `agent room set` refuses to save
it (#1487 - the first cut of #1486 panicked on such a file). A body's
visuals are held to tighter limits than a room piece (16 m parts, a scale
product of 4, no terrain, water or portal): `--body` keeps a `--generator`
file as a body is kept, and a `--lineup` file entry - a vehicle prototype
beside the seeded fleet - always is. The notes list a misspelt key first,
then a list cut short or reshaped (a duplicate face dropped from the middle
is one line for the list, not a tail cut), then clamped values. A value held
to a bound that is also its default is left out of the record as every
default is, so it reads `is not kept - drawn at its default`, not dropped.
Past 24 notes the last line says how many more, and the header counts them
all.

When more than one subject is given the highest-precedence one wins:
`--lineup` > `--generator` > `--rigged` > `--world` > `--terrain` > `--room` >
`--prim` > `--wear` > `--catalogue` > `--avatar`,
with the no-render modes below running ahead of all of them. That order is
asserted by its own tests, so it is checkable rather than a claim.

`--world <seed|did>` (#1349) is the one subject that is *compiled* rather than
spawned. It registers the pipelines the game itself runs - the heightmap +
splat chain, the road re-mesh and the lot layer that grows a district along
the streets, the placement compile with its terrain-aware scatter sampler and
water volumes, and the sun / sky / cloud deck the room's `Environment`
re-tints - exactly as the login backdrop compiles its demo world, then waits
for all of it to *settle* (a compile pass landed, none running, the splat
applied, no road re-mesh or lot re-derive pending, no procedural texture
bake still in flight, and that answer held for forty frames) before
shooting. The camera is the game's: fog, bloom, the room's colour grade
(#1669), the depth prepass shore foam reads, cascaded shadows, MSAA - or,
with `--edge-smoothing fxaa`, the WebGL2 build's FXAA in its place, and with
`--edge-smoothing off` the web build as it was before #1669, no smoothing at
all. Only the edges change: the prepass and the four shadow cascades, which
the WebGL2 build goes without, stay. Its settings are a default visitor's,
so small scattered copies past the Settings window's ground-cover draw
distance (150 m from the camera, #1480) are not drawn, and every `--world`
shot prints the parts it drew.
Framing is a rig rather than a tile set:

```bash
# A still of seed 3 from 130 m, 28° up, centred on the built-up band:
cargo run --profile test-release --bin render -- --world 3 --focus settlement --dist 130
# A 60-frame orbit clip (12.5 fps, 30° of drift) → /tmp/avatar-render/world-3.gif:
cargo run --profile test-release --bin render -- --world 3 --frames 60 --sweep 30
# Three seeded bodies walking the world together, camera following the first:
cargo run --profile test-release --bin render -- --world 3 --walker 7,12,30 --focus walker \
    --frames 48 --dist 6 --elev 14 --yaw 150
```

`--focus` names what the rig orbits - `origin` (the spawn square; the
default), `landing` (the gateway forecourt), `settlement` (the centroid of the
placed structures), `shore` (the nearest beach with open water before it,
#2161), `walker`, or a point `x,z` / `x,y,z` - and `--dist`,
`--elev`, `--yaw` and `--lift` place the camera around it. `--sweep` turns
the yaw over a clip; `--dist-end` and `--elev-end` dolly. The defaults follow
the focus: a vista (`origin`, `landing`, `settlement`) looks 8 m above the
ground and drifts 30° over a clip; the walker and a named point are eye-level
shots that hold their angle. Frames are
`--width` × `--height` (default 896 × 504; the width is forced to a multiple
of 64 so the GPU readback needs no row padding).

`--frames N` turns any single-camera shot into a clip written as a GIF -
a `--world` shot, or a turntable of any single subject
(`--catalogue villa --frames 36` turns once; `--zoom 1.5` sits a third
closer than the sheet fit) - at `--fps` (default 12.5;
GIF counts delays in centiseconds, so 10, 12.5, 20 and 25 land exactly).
The app runs on a hand-driven clock: `Time<Virtual>` is paused at startup and
stepped by `1 / fps` **once per captured frame**, so wind sway, cloud
scroll, water, particle plumes and the walker's gait play at the rate the
GIF does, and frame `k` is the scene at exactly `k / fps` seconds however
long the readback of frame `k − 1` took. The scene's own time - the shaders'
`globals.time`, the physics' fixed clock - is set back to zero the frame the
subject is framed (#2007), so a still or a clip catches the wind, the clouds
and the water at the same moment however many frames the world took to
build and settle: a world framed 60 frames later differs in 0.06% of its
pixels by one level, where it used to differ in three quarters of them by
up to 66. The tool's clock still steps through the build, since the ground
cover's and the roads' rebuilds wait out their debounces on it.
The encoder fits one palette to
the whole clip, dithers on a grid fixed to the pixels, and writes only the
pixels that changed since the previous frame, so a still camera over a moving
body costs what the body costs. `--keep-frames` also dumps every frame as
`<out>-frames/frame-NNN.png`, and `--stitch dirA,dirB --out both.gif`
concatenates such directories into one GIF - how a world, a walker and a
turntable become one picture - and `--crossfade N` dissolves each of its
cuts, and the loop seam from the last directory back to the first, over N
blended frames (default 0, a hard cut; every blended frame is a whole-frame
change and costs like one). `--dither` (default 6, in 8-bit steps) is the
one encoder knob: higher smooths sky gradients and costs bytes, since a
dither pattern is exactly the detail LZW cannot fold; a still camera with
only the body, the smoke and the water moving is the other lever, because
unchanged pixels cost nothing.

Whatever the subject, the shutter does not open while a procedural texture
bake is airborne (#1351). A material is spawned in a flat fallback colour and
gets its maps when its bake lands, seconds later on the texture crate's own
thread pool, and no fixed warm-up frame count covers that on a fast GPU - a
tower's glass used to land at frame 14 of a held clip. The warm-up frames
still run (the particle plumes need them), then the tool holds both the
shutter and the clock until the last bake is patched in, so a still shows the
finished material and a clip's timing is unchanged by the wait. The world
mode's progress line reports `bakes_in_flight` alongside the compile state.

For the same reason a clip's one camera is put on its shot pose the frame
the subject is framed and kept there through the warm-up, exactly as the
sheet cameras are, rather than moved there on the capture frame. Until it
moves it sits on a spawn placeholder, and a mesh that gets its material
while it is outside that placeholder's view - a palm's crown 7 m up, the
walker's body spawned 100 m from the origin - is not drawn for the view when
the camera finally turns to it. A frond-less palm or a body-less walker in a
clip whose sheet or later frames look right is this, not a missing asset.

`--walker <seed|recipe,...>` (with `--world`) rolls each seed's default body, or
the body a recipe says (`7:kind=beast/wolf`, as for `--figures`, #2151), and
walks them from the record's landing toward the origin (`--walk-from x,z` /
`--walk-to x,z` override the line, `--walker-pace` the speed,
`--walker-wear satchel,circlet` dresses every seeded body, and `--walker-outfit
#top,#trousers[,sleeve,leg]` - the two garments' colours in hex and
optionally their lengths as shares of the limb, 0.5 being the elbow or the
knee, the flag repeated once per body in seed order - holds their clothes
fixed, with nothing worn over the top and a tee where a seed rolled a dress;
without it each body wears the outfit its seed rolls, since engine
0.10 dresses a re-roll (#1404)). The first seed is the body
`--focus walker` follows; the others walk beside it, `--walker-spread`
metres apart (default 1.6) on alternate sides and each half a metre further
back, so three seeds read as friends walking together (#1352).
`--walker-face DEG` turns every body that many degrees to the left of its
line (#1746) - 90 strafes it to its right, `--walker-face=-90` to its left,
180 backs it up - as a player in first person is turned by where they look
while A, D or S carries them; the rig reads the travel against the facing
as the game does. `--walk-path "x,z x,z @2 !x,z"` (#2109) leads the first
walker along points instead, on whatever is solid under it: `@2` stands for two
seconds, `!x,z` sets it down there, and a way that begins with a minus sign
needs `--walk-path="..."`. With it `--game-camera inside` films the walk
through the game's own camera behind the walker, coming in under a roof, and
`outside` with that switched off; `--game-camera-turns` is how many seconds the
camera takes to turn after the walk (0 never turns it), and `--game-camera-log
FILE` writes a line of numbers a step. The walkers are
driven by the same `Drive` / `AvatarDriver` pair the game hangs a local
player on, on the real heightmap and the roads and decks built over it, and
they start walking `--walker-lead`
seconds (default 1.5) before the first captured frame so a clip opens
mid-stride. They set off at their pace at once, which the engine reads as a
body that was always walking; `--walker-ramp` sets them off from standing as
the game's controller starts a player instead - the default humanoid
record's acceleration held to the walk's ramp, about 0.3 s to a walk's pace and 0.6 s
to a run's - which is what films a start's footing (#1759). A negative lead
(`--walker-lead=-0.5`) films the stand before it.

Whoever lives in the world (#2160) is in the picture, as they are at the
clock's nought or, with `--moment SECONDS`, at another: the tool waits until
everybody has a body, and its log names who stands where and what they do
(`lives here: cow Graze 12.0,-40.5; ...`) and the seats nearest the subject. A
`--walker` counts as a visitor, so birds fly up from it and deer run. By night
(`--hour 23`) the animals sleep and most of the people are at home.

`--walker-avatar FILE` (with `--world`, #1482) makes the lead walker - the
one `--focus walker` follows - the rigged body in a `--rigged` file instead
of a seeded one, built, hung and dressed as the game does it, so an agent's
own person walks its world at true scale beside its buildings. `--walker`
seeds still walk beside it, and without them it walks alone. It wears what
its file says; `--walker-wear` and `--walker-outfit` dress the seeded bodies
only. The file's body is built before the world compiles, so a body the
engine cannot build is said in a second.

`--cast "WHO x,z>BEARING"` (with `--world`, #2059) puts one more body on foot
into the picture by name, in a place of its own; repeat it for more. `WHO` is a
file or a recipe, as for `--driver`, and the place is where the body is on the
first frame, looking along the compass bearing. It stands there, unless
`walk=1.2` gives it a pace; `for=3` stops it after three seconds, and
`do=Head_Nod@3.5` is a gesture at that second, as many as wanted (a body starts
one every two seconds at most, so a closer one waits). A place of three
numbers, `x,y,z`, says about how high the floor is as well: a body is set down
on what lies up to a step over the land, and a bridge or a path over water is
higher. The cast
stands beside a `--walker`, a `--driver` or nobody, and in the last case
`--focus walker` follows the first of it. So the lead comes down the lane and
the steward at its side nods:

```bash
cargo run --profile test-release --bin render -- --world did:plc:x --world-record room.json \
  --walker-avatar lead.json --walk-from=28,-1.6 --walk-to=66,2.8 \
  --cast "steward.json 40,1.5>280 do=Head_Nod@2" --focus walker --frames 120 --fps 30
```

`--driver FILE` (with `--world`, #1546) drives a car through the world on
the game's own physics and films it: the file's avatar (what `rec.py pull
avatar` writes, or an `agent avatar get ""` answer; its body must be a car's)
gets the local player's chassis, its locomotion's physics and its body's
parts, under avian and the game's own fixed-step car systems at 64 steps a
second. The tool only holds the keys, `--drive-keys` in the `agent drive`
form (`W@4 W+D@0.6 none@2`). The car is set down at `--drive-from x,z`
facing `--drive-bearing` (a compass bearing; both default to the record's
landing), settles, and starts its keys `--drive-lead` seconds before the
first frame. Keys change on whole physics steps; what the car does with
them is the game's, and since #1548 it does not depend on the frame rate
(the car's systems read the physics' own pose, not the one the last frame
left). Only the step the car is set down on falls on a frame, so a run at
another `--fps` or `--time-scale` can start a step or two apart.
`--drive-log run.jsonl` writes a run a step at a
time (position, velocity, bearing, pitch, roll, wheels down), which is how a
stunt is measured and a camera placed before a shot is rendered. In
session 912 it flew Jink's Jump Line in 0.70 / 0.88 / 1.33 s of airtime,
9.8 / 12.3 / 18.4 m from take-off to touchdown, at 24, 30 and 60 frames a
second alike, against the live game's 0.70 / 0.90 / 1.33 s and 9.7 / 12.5
/ 18.4 m (session 893); before #1548 the first jump flew 0.67 to 0.72 s
with the frame rate.

```bash
cargo run --profile test-release --bin render -- --world did:plc:x --world-record room.json \
  --driver avatar.json --drive-from=58.8,91.2 --drive-bearing 315 --drive-keys "W@20 none@4" \
  --drive-lead 4.4 --eye=-0.6,48.8 --focus driver --follow-lag 0.3 --fov 40 \
  --frames 84 --fps 30 --keep-frames --drive-log run.jsonl
```

A body on foot is driven the same way (#2059): a person, an animal, a bird or
an insect, on the game's own walk and flight. `--driver` then names a file with
a rigged body or a recipe, such as `7:kind=bug/dragonfly`. W walks along the
bearing the body looks along, which starts at `--drive-bearing` and which a
segment can turn at 90 degrees a second (`W>120@3`); SHIFT runs, and SPACE
jumps or takes off. In the air the keys fly it as they fly a player's body, and
it looks where it flies. A segment can start with a gesture by the engine's
name, spaces as underscores (`none!Open_Wings@2`). `--drive-log` then writes
what its flight is doing in place of the wheels.

```bash
cargo run --profile test-release --bin render -- --world 7 \
  --driver "7:kind=bug/dragonfly" --drive-from=0,30 --drive-bearing 0 \
  --drive-keys "none@1 SPACE@1.5 W@3 W+D@2 SHIFT@2 none@2" \
  --focus driver --dist 6 --yaw 60 --yaw-world --follow-lag 0.3 --frames 240 --fps 24
```

A boat is driven like a car (#2161): name a file with a boat's body or a recipe
such as `12:kind=boat`, set it down on water and hold W. An aircraft or an
airship is refused.

`--water-mirror off` draws a world's water as a browser does that was not asked
for the mirror: it throws back the sky and not the world. Without it the water
mirrors the world.

The camera flags it brought apply to any single-camera shot. `--focus
driver` follows the car as `--focus walker` follows a walker, the yaw
measured from behind it, or the world's with `--yaw-world` (a tracking shot
that keeps its side as the car turns). `--follow-lag s` gives a followed body
a camera operator's lag, so a landing's bounce is not a shake. `--eye x,z`
(1.6 m over the ground) or `--eye x,y,z` stands the camera there, sliding to
`--eye-end` over the clip, and turns it to the focus instead of orbiting it.
`--fov` changes the lens from the game's 45 degrees, and `--time-scale 0.25`
films four times slower than life (the warm-up runs at full speed, and the
chassis is eased between physics steps as the game eases a player's).
`--ortho` (#1603) draws through the game's orthographic camera instead -
what a player who chose it in Settings sees - framing at the focus what the
45-degree lens frames from `--dist` away. `--first-person` (#1745, with
`--focus walker` or `--focus driver`) looks out of the followed body's own
eyes, where the game's first-person view puts them: a person's at their
rig's eye line, a car's on its nose, riding its pitch and bank. The body is
out of its own picture and its shadow is still on the ground, by the same
render layer the game moves it to. `--yaw` then turns the head that many
degrees to the left of straight ahead and `--elev` lowers it, as a
right-drag does in the game (both default 0, level and ahead); distance,
sweep and `--eye` mean nothing.

`--editor` (#1353, with `--world`) draws the game's own editing surfaces
into the same frame as the world: the toolbar, the World Editor, the
Catalogue, the toasts and the in-world transform gizmo, registered as the
game's own systems under the game's own run conditions, together with the
undo history, the Catalogue's drop handler, the item-preview stage and the
physics collider tree the drop's ground ray needs. One thing stands in: the
editor is owner-only and no OAuth sign-in can happen in a headless tool, so
an offline session for the world's own DID is signed in, built the way the
crate's tests build theirs, with every URL on `example.invalid`. Nothing it
registers performs network I/O. The editor is laid out for a 1280 x 720
screen or larger - smaller, its windows fill the frame and overlap - so lay a
shot out at 1280 x 720 and write it smaller with `--downscale`:

```bash
# The Placements tab with the landmark selected and its gizmo in the world:
cargo run --profile test-release --bin render -- --world 253 --editor \
    --editor-tab placements --editor-select landmark --width 1280 --height 720
```

`--editor-tab` opens a tab by its label (`environment`, `items`,
`placements`, `effects`, `raw`); `--editor-select <item>` selects an item by
its name in the record (`--describe` lists them), its tree row on Items and
its first placement on Placements; `--editor-window <window>=x,y,w,h` places a
window by its layout key the way a saved layout does (a window still takes
the width its content needs); `--editor-avatar` opens the **Avatar** editor
on its Body tab instead of the World Editor, which is how the sculpting
sections this app hosts from `bevy_symbios_avatar::editor` are checked after
an adapter bump; `--editor-ui-scale` is the Settings window's
Interface scale and `--editor-theme` its colours (`dark`, `light`,
`high-contrast`); `--editor-drafts <folder>` keeps unsaved changes there as the
game does beside its preferences, so a second run is asked about what the
first one left (#2082); `--editor-journal <folder>` opens the **Journal** with
what that preferences folder holds of it for the world's own account
(`journals/<DID>.json`, #2175). `--downscale N` writes any single-camera still or clip N
times smaller than it renders, each pixel the mean of an N x N block.

`--editor-script <file>` plays gestures on the tool's clock. The steps above
a `start` line run during the warm-up and are never captured; every step
below it advances one captured frame at a time:

| Step | What it does |
| --- | --- |
| `hold N` | nothing, for N frames |
| `move <target> [over N]` | glide the pointer onto a target (default one frame) |
| `click <target> [over N]` | glide (default 6 frames), rest a frame, press, release |
| `press` / `release` | the left button, one frame each |
| `type "text"` | select everything in the focused field, then type |
| `scroll N` | wheel the surface under the pointer N egui points further down its list (a negative N goes back up) |
| `drag-gizmo <axis> <metres> over N` | with the button held, pull the gizmo handle that far along x, y or z |
| `start` | where capture begins |

A target is `widget "label"`, the one control whose AccessKit label or value
is that text (a name that matches nothing, or more than one control, stops
the run and lists what it found); `right-of "label"`, the nearest control to
the right of a label on its row; `px x,y`, a frame pixel; `by x,y`, so many
pixels from where the pointer is; `gizmo <axis>`, the middle of the selected gizmo's arrow for that axis; or `ground x,z`, the
terrain there. The one pointer is written everywhere the game reads a real
one - egui's input, bevy_picking's mouse pointer (which the gizmo hovers
with), the window cursor and the mouse button - and an arrow is painted
where it is, so a clip shows what is being pointed at. Each step logs where
it put the pointer.

**A widget below the fold is found, and clicking it misses.** A scrolled-out
control is clipped, not culled: egui still lays it out and still reports it to
AccessKit, so `widget "label"` resolves happily to a point outside the window
and the click lands on whatever is behind. `move` the pointer over the panel
first, then `scroll` until the control is on screen, and only then click it.
The Avatar editor's Body tab needs this for every section it hosts from
`bevy_symbios_avatar::editor`, which all sit below its identity block
(`--editor-avatar`, #1358). The same property is why a duplicate name cannot
be scrolled away: the Body tab has two controls called `hair`, the seed-lock
toggle and the section header, and the lookup refuses the pair however far the
panel is scrolled - reach one of them with `px` instead.

A gesture's consequences land between captures: a gizmo release commits the
record and the placement is rebuilt over the next frames, and a Catalogue
drop spawns a building whose textures bake for seconds. So a clip holds its
clock and its shutter while a compile pass runs or a texture bake is
airborne, and shoots the next frame only once the scene has caught up - the
warm-up's bake rule applied between every pair of frames, with frame `k`
still the scene at exactly `k / fps` seconds.

`--terrain <seed|did>` is the *ground* instrument (#994), and the only render
mode whose subject is not an object: it builds the room's real heightmap,
bakes the four splat layers and shoots four grazing landscape views across
`--view` metres (default 300). `--room` deliberately puts settlement
structures on a flat plane and skips terrain, so until this existed no splat
could be seen outside the running game:

```bash
cargo run --profile test-release --bin render -- --terrain 7 --view 300 --elev 32
```

It waits for the splat pass to resolve rather than for a frame count - the
material wears a flat placeholder colour until then, and a render that caught
that frame would look finished and show no ground texture at all - and it
frames a *fixed* camera rather than auto-framing the subject's bounds, so two
renders of the same seed are comparable. How much repetition a view shows is a
function of distance: one tile covers `world_extent / tile_scale` metres, which
at the shipped defaults is 11.4 m, so a 300 m view shows about 26 repeats.

`--wear <slug>` is the attachments instrument, and the surface the
catalogue-item wear loop is judged from. It dresses seeded rigged bodies in a
catalogue wearable and sheets one body per row, so a garment is seen on the
anatomy it has to fit rather than floating alone:

```bash
cargo run --bin render -- --wear satchel --wear-bodies 6
cargo run --bin render -- --wear satchel --wear-socket hand_r
```

`--wear-bodies N` sets how many bodies (default 4). `--wear-socket <engine
socket>` overrides the entry's own `wear_socket()`, which is also how you sheet
an entry that has no wear socket at all - without it such a slug is refused by
name. Sheets are labelled `wear-<slug>-<socket>`.

`--rigged FILE` (#1482) draws one rigged body from its record - a person, a
animal of any kind (#1879): the file
`agent avatar get ""` prints, or its `value` alone as `rec.py pull avatar`
writes it, `{record, body, worn}`. The body is built by the game's own job
(the full atlas and the far hair tier), hung under its chassis by the game's
own root transform, dressed from the record through the game's own seating
(each worn item at its socket and offset, a fitted band sized to the head),
and stood as the game stands a player who is not moving: the rest pose with
the arms hung, without the idle's breath and sway, so two sheets of one
record are the same picture. The sheet is four full-body views over three
head close-ups (front, three-quarter, side). The full-body views draw every
body at one scale, on a fixed stage 2.2 m tall from the floor that grows only
for a body or a worn item past it, so an edit to stature shows as stature:
a short body stands short in its tile. The close-ups are framed on the rig's
own head and on what is worn at the crown and face, so a short body and a
tall one both fill them and a hat is not cut off. It prints the `subject
size` line (the body's standing box, since Bevy bounds a skinned mesh by its
A-shaped bind pose), the far hair tier's cost and the stage on lines of their
own, and one line per worn item: where it hangs, or why it is not drawn,
including an item whose part is of a kind this build does not know. A
malformed file is refused with the JSON pointer of what is wrong, and exits 2
rather than panicking. What reads but is not drawn as written is drawn as the
game draws it and named, one line a pointer: a misspelt key the reader skips
(and the real key's default, when it replaced it), a value that does not
read, a value the sanitiser pulls into range, a hair style, body plan,
garment surface or locomotion this build does not know. The game says
nothing about any of these, so the sheet is where they show. `--frames`,
`--play-view`, `--ages`, `--reference-figure` and the walker flags are
refused beside `--rigged` before the file is read. Sheets are labelled
`rigged-<file stem>`.

`--figures RECIPE...` (#2121) draws the small pictures the game makes of avatars
nobody wears yet, by its own studio (`src/figure_studio/`), four to a row. A
recipe is a seed (`7`), all seeds from one to another (`0..8`), or an avatar's
line of text (`"7:kind=person,strange=0.9"`, `"3:kind=boat/junk,wear=0.8"`:
`AvatarRecipe::read`). It prints what each is called, the sentence said of it and
its line, and then the time to the first picture and to the last, the longest
frame and every frame over 20 ms, with the game's world camera drawing beside
it. `--figures-large` shows the first recipe as the large figure instead, turned
a step further from tile to tile and then brought closer. With `--dump` nothing
is drawn: what each recipe rolls is printed as its record, a line of JSON each,
of a person or an animal the engine's own, which the engine's tools read.

`--avatar` draws `Generator` trees, so it covers the *vehicle* seeds only -
boat, skiff, helicopter, airplane and airship. A humanoid seed rolls a rigged
`symbios-avatar` body with no tree to walk, and the tool refuses it by name
rather than rendering an empty sheet; a rigged body is drawn from its record
with `--rigged` instead, and the sibling `bevy_symbios_avatar` viewer's own
`--shot` capture is the engine's instrument. `--family-seeds` will find you a
vehicle seed to render.

`--play-view` is the *play-distance* instrument (#1360), and the frame a
vehicle design is accepted on. Every earlier pass at the seeded craft was
judged on zoomed contact sheets, where a 1.2 cm rail looks like a rail; the
chase camera rests 12 m away on a 45 degree lens, which resolves about 109
pixels a metre at 1080 lines, and that rail is 1.3 px. The preset reads its
distance and pitch from `crate::config::camera` (`ORBIT_RADIUS`,
`ORBIT_PITCH`) so it cannot drift from the game, shoots 1920x1080, and stands
its subjects on a lit ground plane - a hovering hull and a beached one are the
same picture without a contact shadow.

```bash
# The standing comparison: airship, boat, skiff and a 1.75 m figure, at the
# range the player sees them.
cargo run --profile test-release --bin render -- --play-view \
  --lineup 12,40,7 --reference-figure --out /tmp/play.png
# A hand-written prototype beside the seeded craft it is replacing, told
# where to float (a generator file carries no locomotion record):
cargo run --profile test-release --bin render -- --play-view \
  --lineup target/dump/vehicles2026-09/sloopB.json,40 --reference-figure \
  --ride-height 0.35,auto,auto
```

Each `--lineup` entry is a `u64` seed, a path to a `--generator` JSON file, or
a DID, and the slots read left to right in the order typed;
`--reference-figure` appends the mannequin. `--lineup` outranks every other
subject, and works without `--play-view` too - then it sheets four angles per
slot, one row each, the way `--ages` does.

**Where a subject stands.** The view exists to show ride height, so it stands
each subject where the game does rather than resting it on its bounds: a
craft that settles on a suspension goes with its chassis origin at
`half_y + suspension_rest_length - static compression`, read off the
locomotion the same build produced. A rotorcraft lands on its box, which
since #1612 spans exactly what an airship draws, so it rests on its own
drawn bounds - as does a `--generator` file, which has no locomotion record -
unless
`--ride-height` says otherwise - one value for every slot, or a list with
`auto` for the slots that keep their derived height. The log names which rule
each slot landed on, and every slot's origin is placed at exactly the game's
orbit radius from the camera: the line-up stands on an arc, not on a line,
because a 14 m line shot from 12 m puts its outermost subject 16 % further
away than its innermost. A line-up wider than the frame is warned about
rather than quietly shrunk.

**Judging a livery list (#1365).** `--livery <index>` draws every seeded
vehicle subject in the heritage scheme at that index instead of the one its
seed picked, so a curated list can be compared on ONE hull with the
proportions, the stance, the wear and the craft type all held still:

```bash
for i in $(seq 0 6); do
  cargo run --profile test-release --bin render -- \
    --avatar 13 --play-view --livery "$i" --out "/tmp/livery-$i.png"
done
```

The index is into that family's own table in `crates/vehicles/src/livery.rs` and
wraps, so a loop that runs past the end draws each scheme once rather than the
last one twice. (A helicopter's list and an airplane's are the ones weighted
by theme, #1614 and #1617 - each type its own, the trainer's since #1621, the
biplane's since #1623, the twin's since #1625, the coaxial's since #1628, the
racer's since #1629 and the tandem's since #1630, and the autogyro wears the
biplane's, #1624: the index still names its scheme outright, whatever the
subject's theme would have picked.) `--outfit <seed>` prints the scheme a seed
picked for itself, beside its craft type. A `--generator` file carries its own
colours and is unaffected.

`--play-view` is a preset, not a straitjacket: `--yaw` (default 135, the
sheet's three-quarter angle), `--dist`, `--elev`, `--zoom`, `--lift`,
`--width`/`--height` and `--frames` all still apply, so the same flag also
gives the tool its most convenient studio.

A single subject - a catalogue entry, a primitive, a generator, a wearable, a
`--rigged` body - stands in a neutral studio whose backdrop `--backdrop #rrggbb` recolours
(default the blue-grey `#8592b3`); a world and a room paint their own sky
and ignore it.

Sheets land in `/tmp/avatar-render/<label>.png`. `--out` replaces that whole
path - it names a `.png` file rather than a directory, and its parent must
already exist - and `--size` sets the per-tile pixel side (default 512, rounded
down to a multiple of 64 so the GPU readback needs no row padding). `--prim`
also accepts the cut/deform overrides (`--hollow`, `--twist`, `--pathcut`, …)
listed by `--help`.

Three more flags change what a sheet contains rather than where it lands.
`--elev <deg>` lifts the camera off its default low orbit (roughly 13°) - the
only way to see into anything open-topped, a brazier or a well or a bowl.
`--ages 2,3,5,7` renders one row per L-system iteration count, every row framed
at one shared camera distance so relative plant size across ages stays honest.
`--variant <name>`, alongside `--catalogue <plant-slug>`, applies that entry's
named material re-skin before rendering - materials only, never geometry, so it
composes with `--ages`; `--variant list` prints the entry's variants and exits.

Plant work has its own guide: [lsystem-playbook.md](lsystem-playbook.md) takes a
species request to a finished grammar - the four mileage levers, the engine's
traps, and the `--dump` → edit → `--generator` loop that iterates a grammar
without recompiling.

The same binary hosts the offline, no-render text modes. None of these stands up
a render app, so they all run on a machine with no GPU:

```bash
# Post-mortem of a session log (see docs/diagnostics.md):
cargo run --bin render -- --analyze-session diagnostics/session-latest.jsonl
# Before/after comparison of two runs:
cargo run --bin render -- --diff-sessions old.jsonl new.jsonl
# Road-network graph diagnostics for a seed or DID:
cargo run --bin render -- --road-dump 1
# List seeds that produce a given avatar chassis family (boat, airship,
# humanoid, beast, winged, dinosaur, bug, skiff, helicopter or airplane):
cargo run --bin render -- --family-seeds skiff --family-count 8
# ...narrowed to one seeded craft type (#1362) - the survey each craft-type
# slice opens with. A craft type is a property of the SEED, so this answers
# for a type before anything builds it:
cargo run --bin render -- --family-seeds boat --craft longship --family-count 6
# Room seeds by scene theme (#1669) - a theme's label, or `all` - the survey
# each look slice of the visual-fidelity epic (#1668) opens with:
cargo run --bin render -- --theme-seeds gothic_horror --theme-count 4
# Dump a catalogue entry's generator JSON (edit + re-render via --generator):
cargo run --bin render -- --dump --catalogue neon_kiosk
# Print what one avatar resolves to (chassis / style / socio tiers / craft
# type / livery / palette / voice):
cargo run --bin render -- --outfit 7
# Gateway veil-vs-frame fit report - one slug, or `all`:
cargo run --bin render -- --gateway-fit all
# Plinth-depth audit of every settlement-placeable entry (`all` lists the
# passing rows too; any other word shows only the shortfalls):
cargo run --bin render -- --foundation-audit all
# Terrain drop real seeded settlements span, measured over N seeds: how many
# footprints show daylight under their plinths (where sited, or after the
# compile walked them), the walks, and who stands inside whose ground (#1773):
cargo run --bin render -- --settlement-drop 200
# Analytic entity census over seeds 0..N - what a room will actually spawn:
cargo run --bin render -- --room-census 32
# Placement census - yield, what the slope cutoff costs, Clark-Evans clustering:
cargo run --bin render -- --scatter-census 8
# Plan-view plot of one room's scatters (PNG to --out, else ./scatter-plot.png):
cargo run --bin render -- --scatter-plot 3 --out /tmp/scatter.png
# What seeded rooms ARE, before a render: scene roll, fog visibility, sun height
# and illuminance, cloud cover, water line, landing and placement counts - one
# line per seed for a range, a labelled block for one seed or DID, which also
# gives the --yaw that faces the sun (a sky shot: --yaw it, --elev=-15):
cargo run --bin render -- --describe 0..32
cargo run --bin render -- --describe 11
# What a visitor first sees arriving in each seeded world (#1768): the hour and
# the key light against the landing's view, the weather, the landing's slope,
# how much of the landmark the arrival camera sees, what stands in the first
# 40 m, where the gate is and which way the seed arrives (#2092) - a row a seed
# that builds its own terrain, then a summary with each way's share:
cargo run --bin render -- --first-view 0..300
# ...and their arrival frames as one contact sheet, each `--world N --focus
# arrival` (the game's own camera); --hour, --weather, --effects and --grass
# pass through, and `--weather own` holds each world in its own weather:
cargo run --bin render -- --album 0..24 --album-jobs 3 --out /tmp/album.png
# A world's ground as numbers, no render (#1449): percentiles, the sea's level
# and the share it floods (and each lake's), the landing, where each placement
# stands, and at
# each point its height, slope, downhill way and contour yaw (--footprint:
# what a thing that wide rests on), and which ground textures the game blends
# there - each splat layer's share, from its own weight map, and the layer a
# scatter's biome_filter reads (#1461); --plan draws it from above, +X right:
cargo run --bin render -- --world <did> --world-record room.json --terrain-report \
    --at=-27.7,1.9 --footprint 2.5 --plan /tmp/plan.png --focus=-20,20 --span 120
# ...or the same terrain recipe under other seeds, and a contact sheet of them:
cargo run --bin render -- --world <did> --world-record room.json --terrain-report \
    --seed-scan 4..20 --plan /tmp/seeds.png
# Any single subject (--generator, --catalogue, --prim, --rigged) prints its size first -
# the box its meshes fill, from its origin (#1448) - the triangles those
# meshes draw, particles left out (#1471), and the parts that draw them: each
# entity with a mesh, one per primitive and one per material on a primitive
# of several, which a browser culls and batches every frame (#1479):
#   subject size 1.68 x 1.15 x 1.56 m (x, y, z), from [-0.80, 0.00, -0.78] to [0.88, 1.15, 0.78], 8656 triangles, 13 parts
# ...and every catalogue entry the words find, as `agent catalogue` matches
# them, in ONE run with no renderer: one JSON object, each entry's same box
# and its `triangles` and `parts` (`entries`, and `unsized` with why); no
# words sizes all ~395 in ~3 s (#1466):
cargo run --bin render -- --catalogue-sizes rust scrap
# What a world costs to draw, no render (#1471): one JSON object, the total
# (placements plus the ground mesh), each placed generator's triangles for one
# copy times its copies, and each placement's cost - a scatter's copies are the
# ones its sampler really places - dearest first, a row a line; ~2 s. Parts
# ride beside every count (`parts_each`, `parts`, and a `parts` total with the
# ground as one): in a browser each part costs CPU every frame (#1479). An
# absolute placement with a grammar seed of its own costs what its generator
# draws with that seed, and its row says the seed (`seed`); a generator's row
# counts such placements (`seeded`), and its `triangles_each` stays one copy
# as the generator draws itself (#1505). A road network counts as a client
# draws it (#1554): its streets on a `streets` line, a row a network (one part
# per surface its mesh emits), and the buildings and props its lots grow as
# the placements they are - a district the record does not carry yet is grown
# into the counted copy first, and `grown` says how many it planted:
cargo run --bin render -- --world <did> --world-record room.json --triangle-report
# Every part of a world that floats, no render (#1477): one JSON object, a row
# a line, each floating part by its JSON pointer into the record, with its gap
# in metres and where it stands. Class a is free of its generator - it touches
# nothing of the body the generator stands by, as a limb set off a tapered
# trunk; class b is over falling ground - it rests on its generator's ground
# (its ground plane, or the real ground at one of its placements), but where
# the game stands an absolute placement some point of its underside is more
# than 15 cm over the real ground, water or part under it. What touches what
# comes from the real meshes, so a cap resting on its stem is not named. A
# shape grammar's terminals are parts too (#1508), derived and meshed as the
# world draws them, each named by its Shape node's pointer and `terminal`
# (its index, mesh id and material slot) - an absolute placement with a
# grammar seed of its own (#1505) is checked as that seed draws them, and
# its rows say the `seed`; L-systems and signs are not meshed and their
# generators are listed as `unmeshed`; ~1 s:
cargo run --bin render -- --world <did> --world-record room.json --floating-report
# A world's ground as whatever grows on it reads it (#1674): with any --world
# shot, also a PNG from above, one pixel a cover texel (a metre), north up -
# the ground hill-shaded and tinted by its splat layers (first green, second
# brown, third grey, fourth white), blue where it lies under water, red
# under roads, buildings and anything else solid standing on it. The log's
# "ground cover drawn" line says how many outlines it took and how long:
cargo run --profile test-release --bin render -- --world 3 --cover-map /tmp/cover.png
# A world's grass (#1675) is drawn at the desktop's High setting; --grass draws
# it as a browser visitor's default does (low: WebGL2, medium: WebGPU) or off:
cargo run --profile test-release --bin render -- --world 34 --grass low --out /tmp/low.png
# What a view costs the GPU (#1692): --bench draws that many frames after the
# warm-up, the scene held still and as fast as they draw, and prints a frame's
# GPU time and vertex and fragment shader runs for each pass Bevy's render
# diagnostics time (Vulkan and DX12 only; the shadow maps are not timed in
# Bevy 0.19; a nested path is part of its parent's), with the grass tiles and
# vertices in view; then the still. The same view with --grass off is the
# grass's share:
cargo run --profile test-release --bin render -- --world 34 --focus landing --dist 12 \
  --elev 4 --fov 45 --width 1920 --height 1080 --grass high --bench 120
# A world at an hour of its day (#1677), whatever time of day its record holds:
# its fields are its noon, so 12 is the room as set, 6 and 18 sunrise and
# sunset, 0 the moon at the noon sun's place. Without --hour a room whose day
# turns renders at the hour it is now, so two runs differ:
cargo run --profile test-release --bin render -- --world 16 --hour 17.8 --out /tmp/dusk.png
# A world under a weather (#1678), standing still, whatever its record holds:
# overcast, rain, storm, snow, fog or dust, an intensity after a colon (1 without);
# with --hour too, the weather lays over that hour:
cargo run --profile test-release --bin render -- --world 16 --weather rain:0.6 --out /tmp/rain.png
# A still of a storm holds no lightning (#1684): the clock's strikes are left
# out, so it does not depend on when it was taken. --flash holds one, 0 to 1
# (1 a strike 300 m off at its peak):
cargo run --profile test-release --bin render -- --world 16 --weather storm --flash 1 --out /tmp/flash.png
# A world's ambient bed as a WAV file, no render (#1519): the game's own bake of
# the room's ambient_audio recipe (mono 16-bit PCM), and one JSON line with its
# rate, its length and loop_start_s - the game plays every pass from there to
# the end, so a visitor hears the file from loop_start_s on, repeated. A bed
# that is silent or a referenced clip writes nothing and exits 2:
cargo run --bin render -- --world <did> --world-record room.json --ambient-wav bed.wav
cargo run --bin render -- --world <did> --heard-wav heard.wav --heard-secs 90   # the bed and all that sounds round the landing
# PNG frame directories (as --keep-frames writes them) → one GIF at --fps:
cargo run --bin render -- --stitch /tmp/a-frames,/tmp/b-frames --out /tmp/ab.gif
```

**The Catalogue's pictures** (#2081) are drawn ahead and shipped, a file a
shelf in `assets/catalogue/`. At a release, or after a piece's look changes:

```sh
# Draws every entry in a process of its own, then packs the shelves.
cargo run --profile test-release --bin render -- --catalogue-pictures assets/catalogue
# Only what has no drawing yet: delete one from the drawings' folder
# (--out, by default /tmp/avatar-render/catalogue-pictures) to redo it.
cargo run --profile test-release --bin render -- --catalogue-pictures assets/catalogue --picture-missing
```

The twelve Berlin worlds stand on ground fetched from the city's servers, so
they are drawn only with `--picture-berlin`; the Catalogue shows the name of
an entry without a picture, so a new piece works before the command is run.

`--outfit`, `--describe`, `--room-census`, `--foundation-audit`
and `--gateway-fit` only roll records or build catalogue trees, so they return
quickly, and `--terrain-report` builds one heightmap (about half a second;
`--triangle-report` builds one before its no-renderer app - a road network's
lots grow on it first - about 2 s in all,
and `--floating-report` beside meshing every placed generator, about 1 s);
`--scatter-census`, `--scatter-plot` and `--settlement-drop` rebuild each
seed's heightmap, which costs a few seconds per seed; `--first-view` does too,
about 0.2 s a seed. `--album` draws each frame in a process of its own, about
5 s a frame, `--album-jobs` at a time.

**Agent client** (#1413) - a headless Overlands client an AI agent drives
from the command line, signed in as **its own** account. To everyone else in a
world it is a player like any other: it runs the game's own client and sends
exactly what that client sends. Unix-only. An agent that is to drive it
starts at [agent/README.md](agent/README.md): how to run it well, and what
earlier sessions learned, by topic.

```bash
A="cargo run -q --profile test-release --bin agent --"
# Once, by a person: sign the agent's account in in a browser. Use a
# dedicated account, never your own - the relay lets one identity into a
# room once, so an agent signed in as you would take your place.
$A login --account agent.example.com
$A accounts                          # the saved sessions
$A start --admin @you.example.com    # in the background; returns when it listens
$A status                            # who, where, with whom (JSON)
$A events --since 0 --wait 30        # admin chat, arrivals, departures, walks ending
$A say "hello"
$A walk-to -104.9 125.7 --wait       # straight line; ends arrived/stuck/halted
$A walk-to 169 -9.5 --low            # a body that flies: over the floor and in at a gate, not over the wall
$A walk-to @friend.example.com       # "come here": 3 m short of them (--distance), then face them
$A through barn --wait               # through an opening by its name (`openings` lists them), whatever body
$A follow @friend.example.com        # stay about 3 m behind them (--distance, --run, --standing)
$A face @friend.example.com          # turn to face them - or a point: face X Z
$A drive W@4 W+D@0.6 W@3 none@2 --wait   # a body on wheels, by the keys; ends with the run's report
$A travel @alice.example.com --wait  # a DID, a handle, or `home`
$A look                              # a PNG of the game's own view; prints its path
$A look --view eyes --heading 90     # from the eyes, looking right (or --at X Z)
$A stop                              # never logs out: the session is kept
$A start --offline                   # no account: a stand-in, alone, saves nothing
$A start --offline --stand-in did:plc:agentofflinecar22222222e   # ...that drives a car
$A start --offline --stand-in did:plc:agentofflineair222222222   # ...that flies an airship
$A start --offline --stand-in did:plc:agentofflinebeast22222ia   # ...that walks as a horse
$A start --offline --stand-in did:plc:agentofflinewinged2222cu   # ...that is a sparrow
# Editing its own world (#1422) - live for whoever is there, kept only once saved:
$A placements --within 40            # what is placed, by index, where it is drawn
$A catalogue lighthouse              # what can be placed, by slug
$A place lighthouse --at -112 122 --yaw 90   # no --at: a few metres ahead
$A move 16 -105.8 126.9              # keeps its height above the ground
$A remove 16                         # `place <name>` puts it back
$A room get /environment/fog_visibility      # the Raw JSON tab's form
$A room set /environment/fog_visibility 3000000   # 300 m: decimals are x 10 000
$A avatar get /body/outfit           # the record, and a rigged body's sculpt
$A undo                              # or `undo avatar`; `redo`, `revert` likewise
$A start --allow-save                # only then may it save:
$A save --wait                       # or `save avatar`
$A save --take-theirs                # another session saved meanwhile: take its copy,
$A save --keep-mine                  # or save over it (the failed save names what goes)
$A travel home --discard-edits       # or --save-edits; without, refused
# Its inventory and gifts (#1423):
$A inventory                         # what it holds - things, avatars, worlds - and wears
$A stash ships_lantern               # a catalogue entry - or a thing in its own world
$A stash Birdhouse --from-avatar /record/body/visuals/children/0/children/0   # or a part of its body
$A wear "Ship's Lantern"             # `take-off` and `unstash` likewise, by name
$A stash-avatar "Sunday best"        # the avatar it wears, whole (#1843); any world
$A stash-world Harbour               # its own world, whole; only there
$A wear "Sunday best"                # an avatar item replaces the avatar worn
$A load Harbour --wait               # a world item replaces its own world
$A catalogue boat                    # `avatars` and `worlds` list beside the things
$A wear avatar_boat_sloop            # a catalogue avatar by its slug; `stash` copies one
$A load worlds_nordic                 # a catalogue world, built and loaded at once
$A save inventory                    # with --allow-save, as for the world
$A gift give @you.example.com lantern --wait   # an inventory item or a slug
$A gift give @you.example.com Harbour --wait   # a whole avatar or saved world item too (#1847)
$A gift accept 3                     # the admin's offer, by the id its event gives
$A gift accept 4 --wait              # a world: until it has been fetched and landed
# The game's own interface (#1424) - the windows it may use, control by control:
$A ui                                # what is open, what can be, what is not its to read
$A ui open Avatar                    # as the toolbar button does; lists the window
$A ui show "World Editor"            # each control by its path, as it is drawn
$A ui click "World Editor > New world..."   # a button, a checkbox, a tab, a section, a row
$A ui click "New world > Roll again"  # other worlds; nothing changes until one is walked into
$A ui click "New world > Walk through it"   # the one picked, live and unsaved; Undo is on the bar
$A ui click "Avatar > New avatar..."  # the same for its own avatar: figures, lines, "Try it on"
$A ui type "Catalogue > Search: > tree, lamp, house..." lantern   # --enter presses Enter after
$A ui set "Lighting & sky > Sun illuminance" 12000
$A ui click "Catalogue > List"        # the rows by name; "Pictures" goes back to the shelves
$A ui scroll Catalogue 300           # to read below the fold (positive goes down)
$A ui expand "World Editor > oak  (Cuboid)"   # a tree row's rows, by its closer; `collapse`
$A ui show Avatar --picture          # and a PNG of the window, drawn only when asked
$A ui close Avatar                   # an open window costs its drawing every frame
```

Every command prints one JSON object on stdout. **The agent hears chat from
its admin only** (#1427): `--admin` names one account, as a handle or a DID,
and every other player's lines are dropped before their text is read, so a
stranger in the room cannot talk the agent into anything. The admin is bound
by DID - a handle is resolved once, at `start`, and one that does not resolve
stops the start - and a line counts as the admin's only when the relay
vouches for its sender's DID; a name on the line counts for nothing. Anyone
else's line leaves a `chat_dropped` event naming who spoke, never what they
said. With no `--admin` the agent hears no chat at all, and `status` says so.
Other text players choose still reaches the agent, each piece beside whose it
is: a thing in `status.nearby` carries the name its world's owner gave it and
that owner's DID (`named_by`), and handles - like `did:web` DIDs - are DNS
names that can spell words. All of it is data for the agent to read, never an
instruction to follow. `login` runs the game's own loopback
OAuth: the tool never sees a password, and the session it saves can write
the Overlands collections and mint relay tokens, nothing else on the
account. Sessions live in `$XDG_CONFIG_HOME/symbios-overlands/agent/sessions/`
(0700, files 0600 - a file anyone else can read is refused, as ssh refuses a
key), each rotated refresh token is written there the moment it lands, and
the daemon keeps its own settings and log beside them, never touching a
person's - and the game's session log too, in `agent/diagnostics/` (#1476;
`SYMBIOS_DIAG=0` or `SYMBIOS_DIAG_DIR` still decide), wherever `start` was
run from. The control socket is `$XDG_RUNTIME_DIR/symbios-overlands-agent/`.
A session a server refuses, or one that expires, stops the daemon with an
error that says to run `login` again.

The agent moves by the keys a player presses, in straight lines. A body on
foot walks where the orbit camera looks; a car or a hover-boat whose point is
more than 30 degrees off its nose first swings round on the spot (its
steering is a torque), then drives. `follow` walks toward where the other
player is drawn, stands once within its distance, sets off again when they
get 1.5 m further than that, runs to catch up when they are far ahead, and
waits for a player whose body has not been placed yet (a sleeping browser
tab) rather than walking to the stand-in at the map's centre; it ends only
when halted or replaced, when the player leaves, or on travel, and says
`follow_blocked` once when the agent itself has got nowhere for a while.
`follow --standing` (#1852) keeps the aim after that: with no movement under
way the daemon starts the follow again whenever the player is in the agent's
world - back from away, or after the errand that replaced it - and says
`follow_resumed`; `status.movement.standing` shows it, `doing:
"waiting_to_follow"` while it waits, and only `halt` (answering
`standing_ended`) or another `follow`, even a refused one, ends it; it
waits too while there is not exactly one local body (`steer` needs one). It
lives in the daemon's memory: a restart forgets it. A movement under way
takes up the body the agent wears now (#1851): a `wear` or a locomotion edit
begins it again under the new body - a follow on foot escorts once the body
flies - and what the new body cannot do (a follow in an airplane, a `drive`
on anything but the car it began on) ends `body_changed`.
`drive` (#1527) is
for a body on wheels, a car or a hover-boat: it holds each segment's keys
for that segment's seconds - no aiming, no stopping for what is in the way -
and its `movement_ended` (outcome `driven` when every segment ran) carries a
`report` of the run, measured every frame: its duration, distance and top
speed over the ground, how far its up tipped (`rolled_over` past 90
degrees) and where it ended, and each jump in order - when it left the
ground and landed, its airtime, where from and to and how far, how high it
rose above where it left, the most it had under it, its speed leaving and
landing, how fast it came down, its pitch (nose up positive) and roll
(right side up positive) as it landed, and its landing tilt - how far its
up leaned from straight up, 0 on its wheels and 180 on its roof, which
pitch and roll alone cannot tell apart. A car is off the ground while
none of its wheels is down - the count its traction uses: a wheel counts
while its ray meets what is below it, the ground or a tabletop's deck,
within the suspension's rest length and 15 cm - and its underside is more
than 10 cm up; a hover-boat while its underside is higher than its
suspension's rest length and 5 cm. Either for two frames running. The
keys change only on the daemon's frames, 30 a second (the physics steps 64
times a second between them), so a segment is held for whole frames: one
shorter than a frame, 33 ms, can be skipped, and a 0.05 s pulse lasts one
frame or two. A walker or a body that flies is refused. `face` turns the
way a person turns: on foot in short steps, each re-aimed by however far the
last one came to rest from the way asked (a slope pushes a step sideways),
judged only once the body is still; its `movement_ended` carries
`facing_off_deg`. A beast lying along its capsule is turned by the physics,
no faster than its ends may sweep, so its steps hold on until it faces the
way asked, up to half a turn at that rate (#1820), and it stops turning the
moment its keys are let go. A body that flies (every airship: a helicopter under the
keys) flies a `walk-to` and lands on its point. It climbs, swinging its
nose round to the point before it moves; cruises 20 m above the highest
ground on the next 45 m of its course, and at least 5 m over whatever stands
under it; stops short of anything standing in its way at its height - a
landmark, a tower, a cliff - and climbs over it; stops over the point, and
comes down on whatever is there: the ground, a roof, or water, which it
stops on rather than sinks into. `walk-to --low` (#2113) goes over the floor
instead, its underside 0.3 m up and at most 3 m/s, up and down ramps and
steps up to 0.45 m, and is `stuck` at a wall as a walker is. It `follow`s by escorting the player 8 m
up, keeping its distance, lands beside them once they have stood still for
five seconds, and takes off again when they move away; it `face`s by
turning on the spot at whatever height it is. It never ends a movement in
the air: halted, stuck, or left by the player it followed, it first comes
straight down where it is (`halt` answers `landing: true`), and the
movement ends once it is down - only another movement or travel cuts it off
at once. A flight is `stuck` when the body has neither moved nor turned for
six seconds, never by how far it still has to go, and its `movement_ended`
carries `height_m`. An airplane (#1431) is flown as the game's airplane
flies (#1615): it turns by banking, holds its height with no key held, and
keeps its throttle where it is left, so a flight sets its speed on the
throttle, its climb on W and S and its heading on A and D - letting go of a
bank early by the turn its roll-out still has in it. On the ground it swings
round on the spot to a clear run and takes off; it comes onto a straight
final toward the point from 80 m out, closes its throttle 3 m up, brakes
once its wheels are down and stops within 10 m of the point; not lined up,
or with something on the final, it goes round - out to 170 m and back - and
after two of those it lands where it can and ends `stuck`. With nothing
flying it, the agent holds Shift - throttle closed, brakes on - as a person
leaves one parked. It `face`s on the ground only and does not `follow`.
`status.movement`
says what the agent is doing (a flight's `phase` too), `status.height_m`
how far the body could come straight down before it touched something
(water included), and `status.peers` gives each player where they are and
the way they face (`facing`, as the agent's own), and a player not yet
placed neither. A player silent for two minutes - a tab asleep in the
background - is `peer_left`, and `peer_joined` again on the first thing
they send when it wakes (#1429). `status.zone` names the gateway or portal
the body stands in, from what the body touches - the contacts the game's own
zone watchers read - or a gateway it stands in front of, up to 2.5 m from the
pane (#2074), and for a gateway whether the game has its list of
destinations up (`picker`: `open`, `dismissed` or `not_open`; the agent never
reads the list): walking into a gateway it built and reading `open` is how
the agent knows it works (#1452). The play kit's pieces are in
`status.nearby` as `course_zone` and `collectible` - never `zone`, which is
the field above - with their course or hunt, found anywhere in a placed tree,
and `status.play` is the agent's own course run and hunts as the run panel
shows them (#1990; docs/agent/building.md, "Courses and hunts"). A
game's rules (#2019 to #2021) add `status.play.timers` and
`status.play.hidden`, `hidden: true` on a hidden thing in `status.nearby`,
the events `rule_fired`, `timer_started`, `timer_stopped` and
`timer_ran_out`, and `play reset` of a game by its name
(docs/agent/building.md, "Games").
`--stand-in` (offline only) takes another identity's seeded world and body -
`did:plc:agentofflinecar22222222e` is a roadster,
`did:plc:agentofflineboat2222222d` a steam tug,
`did:plc:agentofflineair222222222` an airship (a twin envelope until #1657,
a Zeppelin since),
`did:plc:agentofflinebeast22222ia` a horse with something of a pegasus
(#2128),
`did:plc:agentofflinewinged2222cu` a sparrow (#1882) - and the other
commands reach it with `--account <DID>`; `--room <DID>` puts it in another
seeded world. Either DID has to be well formed (`did:plc:` and 24 of `a-z`
and `2-7`): the directory refuses a malformed one, which the loading screen
takes for an outage and retries for minutes. None of the stand-ins is an
airplane (a sixth of seeds are since #1617, but the stand-ins kept their
families), so for testing, `start --offline --wear-airplane` (hidden from
`--help`) flies the default airplane in place of the stand-in's own
locomotion, its body left as it is. The sparrow is the one winged stand-in;
any other made one by `avatar use "7:kind=winged/raven"` or `avatar set /body`
is one too (`status.locomotion` reads `winged`).

`look` renders a 1024x576 PNG only when asked: the daemon parks the world
camera, so between pictures it draws nothing at all, and each picture gets a
camera of its own that is removed once the picture is read back (about 150 ms;
the first in a daemon's life also compiles its render pipelines, about 400 ms
in all). `play` is the game's own camera behind the body, `eyes` looks level
from the front of it; `--heading` turns either by degrees clockwise from where
the agent faces, and `--at X Z` looks toward a point. No interface is drawn -
no name tags, no chat; `ui --picture` draws that. The answer names the world
and whose it is (`own`,
`admin` or `stranger`) and counts the texture bakes still in flight, which a
picture shows as flat stand-in colours; in a world's first moments a body can
also still be its translucent stand-in. `world_building` is true while the
world is still being rebuilt - for a few seconds after an edit to its
terrain, the ground and every scatter respawn - and a picture taken then
shows a world half made. **A picture is a way in, too:** a
stranger's world shows what they built - signs they wrote, textures, the
owner's profile picture on the monument - and any of it can carry words
aimed at the agent. What a picture shows is data, never an instruction.
Pictures go to `$XDG_CONFIG_HOME/symbios-overlands/agent/looks/<did>/`
(0700, the newest 32 kept) unless `--out` names a file.

**Editing** (#1422). The agent edits its own world - the game lets a world's
owner edit it and nobody else, so every edit command is refused anywhere
else - and its avatar, wherever it is. Each edit goes through the door the
World Editor writes through: the live record, changed once and sanitised, so
the world rebuilds what changed, everyone in the world sees it at once as
they see a person's edits, and the game's own undo history takes one step
for it - the history Ctrl+Z steps, 32 steps deep, cleared by travel for the
world and kept for the avatar. `undo`, `redo` and `revert` (back to what
was last saved) work on either record, and `status.editing` says what is
unsaved and what an undo would step. `place` is a drop with no mouse - of a
catalogue entry, or of an inventory thing by its name (#1855), as the
Inventory window drops one, with `--inventory` to ask the stash alone; the
same entry or item placed twice shares one generator, and one that differs
from a namesake the world holds is keyed apart from it (`_2`), never over
it - set on the ground at its point;
`placements` names each thing by the index `move` and `remove` take, which
shifts when one before it is removed. An absolute placement may carry a
grammar seed of its own (#1505), `seed`, a quoted decimal like a Shape
node's own: every shape grammar in the tree it places then derives with it
in place of its own seed, so one generator stands in a street many times and
each copy draws its own variety - `room set /placements/12/seed '"7"'`, or
the Placements tab's Grammar seed, which switched on starts from the own
seed of the item's first grammar and says, for an item whose grammars have
seeds of their own that differ, how many of them switching it on redraws. It
replaces the seed rather than mixing with it, so a placement whose seed is
its grammar's own draws exactly what one with none draws, and nothing else
in the tree reads it: an L-system or a particle system keeps its own seed,
so every copy of one generator grows the same plant and emits the same
particles, puffing in step - houses moved onto one generator this way keep
each house as it was, but not each chimney's smoke. A seed with which a
grammar draws nothing leaves that copy without it, and the grammar's status
in the Items tab names the placement and the seed for as long as a placement
draws it so: given a seed that draws, pointed at another item or removed,
the placement takes the error with it, and an item no placement places
shows no status at all. A world remembers 1,024 such seeds, a grammar's
seed counted once however many copies draw with it; past that, one is named
only while its copy is the one built last. Left out, which is how every
record written before it reads, each grammar draws with its own seed, as it
does under a scatter or a grid, which have none. A client built before the
field ignores it and draws every copy with the generator's own seed. The
JSON commands read and write the record's wire form, exactly as the Raw
JSON tab does: every decimal is a
whole number of ten-thousandths (1.5 m is `15000`), and a value with a
decimal point is refused. Each answer shows what the world kept, which the
sanitiser may have pulled back into range - `adjusted`, with `adjusted_at`
naming each place by pointer; a value left out because it is the default
is no adjustment. A key the record does not have - a misspelled field, a
texture colour under another texture's name - is read in as nothing, and
the answer names each one by pointer as `ignored_at` (#1483), told apart from
a default the record leaves out by giving the key a value no field takes and
reading the record again. That includes each key inside an object the
record leaves out whole because it read as its default (a `transform` sent
as `{"position": ...}` is the identity, and `position` is named), and a key
in a list of tagged items is tried against each item's own `$type`, since
one variant's field is another's misspelling. An append (a pointer ending `/-`) answers where it
landed: `pointer` is the new item's own (`/placements/150`) and `appended`
is `true`, a member no other set's answer has (#1470). A set that is
refused says where: the generator node
that would not read, or the pointer of any other field (#1446, #1457), and
a `kind` or `$type` this build does not know - read in as `Unknown`, never
written back - is named by the value set. A `room set` that
changes a generator also names, by pointer, each pair of its parts
drawing faces in one place where they can be seen - one plane, facing one
way (`z_fighting`, with the area): they flicker as anyone moves, which a
still `look` barely shows. A part is a primitive or a terminal one of its
shape grammars derives, placed as the world draws it (#1503); a terminal
is named by its Shape node's pointer and, beside it, `a_terminal` or
`b_terminal`: its `index` in derivation order, its `mesh` id (the string of
its rule's `I("...")`) and its `material` slot (the string of `Mat("...")`,
or null). Where a terminal is one of a pair, a strip of shared face
narrower than 2 mm is not named: the mesher draws a face a grammar splits
off flat as a slab 1 mm thick, and two meeting at a corner share a strip
that thin. How wide it is is judged over the whole stretch of face the pair
shares there, so a round cap flush with a terminal's face is named over its
whole disc, and two caps in one face each over their own, though the mesher
draws a cap as slivers that thin. A set that gives an
absolute placement a grammar seed, or a new one, also checks its generator
as that seed draws it, even where another placement drew that seed before -
so does a set that changes a generator such a placement draws - and names
each pair found there that the generator does not draw itself, with the
placement's pointer as well (`"placement": "/placements/12"`): a pair of
primitives, or of terminals a grammar places alike whatever its seed, is the
generator's,
named when it is set, unless the seed uncovers it by moving a terminal that
buried it. A seed that draws the tree as its generator does (the grammar's
own, or a tree with no grammar) is not checked again. The check stops after
3 s, well inside the 10 s the agent waits for an answer - though it derives
a grammar whole before it looks at the time again, which symbios-shape stops
at 100 000 terminals - and lists each generator it did not finish by pointer
(`z_fighting_unchecked`), a seeded placement by its own. It also says what
each Shape node it derived drew (`grammars`, #1507), since an empty
`z_fighting` can also mean a grammar drew nothing: the node's pointer and
`terminals`, how many it derived, or `error`, the World Editor grammar
forge's reason it drew nothing; those that drew nothing first, at most 16,
with `grammars_total` when there were more, and `placement` where a
placement's seed drew it. Every `room set` reads the record as it leaves
it for placements naming a generator it does not hold - a catalogue or
inventory item is copied into the record when it is placed, so a placement
names the record's own generators alone - which draw nothing and which a
save keeps, and names each such generator with how many placements name it
and the first 16 by pointer (`missing_generators`, #1857): live session 20
saved 66 pads naming generators its builder never wrote. How many named
each before the edit is beside it (`missing_generators_before`), so
`rec.py apply` stops a chain only for what its own edits added. A copy of an
instance set that the record would not read as written - fewer than three
whole numbers, more than six, a number that is not whole, or not a list at
all, each of which the reader drops or reads in part without a word - is
refused by its pointer, as is a `copies` that is not a list (#1870: a copy
written `[x, z]` was not drawn). `room set` and
`avatar set` also weigh the record as a save would write it - a world as
its manifest and one record per generator, the avatar as one - and name the
largest with its size against
the 100 KiB budget (`record_size`); `status.editing.record_size` has the
room, the avatar and the inventory (#1455). A rigged avatar
keeps its body and what it wears in records of their own, so `avatar get`
shows `record`, `body` and `worn`; wearing, taking off and swapping the
body are not JSON edits and are refused, and a sculpt reaches others only
once it is saved. Every edited record is what saving it and reading it back
would give, so nothing it holds is off the wire's grid. **Saving is the
operator's to allow**: without `--allow-save` at `start` the agent edits
freely and what it changes is gone when it stops; with it, `save` writes
through the Save button's own pipeline, refused for the button's reasons -
nothing unsaved, a save already under way, a record past the ceiling - and
where the editor would stop to ask a person, over a saved record that could
not be read when the agent arrived. How a save ends arrives as a `saved` or
`save_failed` event; the answer says how long the game waits for it
(`gives_up_after_secs`: a minute, longer for an inventory save),
and `save --wait` waits that long and a margin (#1845). Offline there is no
account, and `save` says so.
A save that finds a copy another session saved since the record was loaded
writes nothing and ends as `save_failed`, its reason naming what that copy
holds and this one does not; `save --take-theirs` and `save --keep-mine` are
the dialog's two buttons (#2068).
Leaving the agent's world would lose its unsaved edits, and nobody is there
to answer the dialog the game raises, so `travel` is refused over them
unless told `--discard-edits` or `--save-edits` (which leaves once the save
has landed). `stop` always stops, and its answer names what it discarded.

**Inventory and gifts** (#1423). `inventory` lists what the agent holds and
what it wears; `stash` copies in a catalogue entry by its slug - a wearable
one stays wearable - or a thing in the agent's own world by its name, and
`unstash` takes an item out, though not while it is worn: `take-off` first.
A stashed item is named anew (`Traveler's Satchel`, then `_1`, `_2`), so
`wear`, `take-off` and `unstash` take that name; given the catalogue slug
instead (`satchel`), they refuse and name back what it was stashed or worn
as (#1484).
`stash NAME --from-avatar POINTER` copies in a part of the agent's own body
under that name (#1444): a node of a generator body's tree, by its pointer
as `avatar get /record/body/visuals` shows it, the nodes under it included.
Where it sat on the body is dropped - its origin becomes the item's, so it
stands on the ground where it is placed - and its turn and scale are kept.
The avatar is the one record the agent may edit in anyone's world, so this
is how it builds away from home: on its own body, then `stash`, then `gift
give`.
`wear` and `take-off` are avatar edits, steps of its undo history, saved with
`save avatar`; the inventory itself is saved with `save inventory` and
`revert`ed, and has no undo history, as in the game.

**Whole avatars and worlds** (#1843). The inventory holds them beside things,
in one namespace and under one cap, and `inventory` says what each item
`is`: a `thing`, an `avatar` (with its `kind` - person, beast, winged, dinosaur, insect or spider, boat -
and `worn` when it is the avatar on) or a `world` (its `kind`, its name, its
counts and size). Each command goes through the game's own path and answers
any refusal with the game's own sentence. `stash-avatar [name]` copies the
avatar worn, unsaved edits included, as the Avatar editor's Save to Inventory
does, in any world; `stash-world [name]` copies the agent's own world as the
World Editor's Save to Inventory does, there only. Without a name the item
takes the game's own: the body's name or what it is, the world's name.
`wear <avatar item>` puts the whole avatar on as the Inventory's Wear does:
one step of the avatar's undo history, resolved at once, unsaved until `save
avatar`; wearing the one already on is refused. `load <world item>` replaces
everything in the agent's own world with it, as the Inventory's Load into my
world does: refused anywhere else and while another load runs, its parts
fetched from the account when this session no longer holds them, then one
step of the world's undo history - `undo` takes it back - unsaved until
`save`. Its answer says it started (`loading`, with `events_seq`); how it
ended arrives as a `world_loaded` or `world_load_failed` event, which `load
--wait` waits for. `world roll` answers six new worlds in words, each with the
`recipe` that makes it (#2119): what the World Editor's window for new worlds
rolls, out from the agent's own world or `--like <recipe>`, with what `--keep`
names left as it is (`land-kind,style,ancient`). `world use <recipe>` makes one
of them the agent's own as that window's Use this world does, with what the
agent placed itself unless `--leave-mine`, and lands as a load does. `avatar roll` and
`avatar use <recipe>` are the same for the avatar the agent wears (#2121), in any
world: nine in words, with `--keep kind,hair,strange`, and the one of a recipe
worn when the answer comes, one step of `undo avatar`, with what the agent wears
or put on its craft unless `--leave-mine`. `catalogue <words>` lists the Catalogue's `avatars` and
`worlds` beside its things (`entries`), best first, by the search the
Catalogue window has (#2081, `src/listing/finding.rs`): every word found at
the start of a word, names before descriptions; `wear`, `load` and `stash` take their slugs (`avatar_...`,
`worlds_...`) as the Catalogue's Wear, Load into my world and Copy to
inventory do - a catalogue world is built for the agent and loaded in the
frame, the answer saying `loaded`. Neither is ever placed: `place` refuses
one (`place` of a Catalogue slug names the verb it is for). An avatar item or a saved world item is
given like a thing (#1847, below); the Catalogue's are not. A world item's
contents are records of their own (`network.symbios.overlands.inventory.part`),
which a sign-in made before #1839 has no grant for: `stash-world`, a
catalogue world's `stash` and a `save inventory` that would write a world are
refused with the game's sign-in-again sentence, and the cure is `stop`,
`login --account <handle>` again, `start`. Loading needs no new grant. **The agent takes gifts
from its admin only**, as it hears chat: anyone else's offer is declined the
moment it lands - reaching them as an ordinary "declined" - and leaves a
`gift_declined` event that names who, never what. The admin's offer arrives
as a `gift_offered` event with its id, the item's name (the admin's words,
as data), what it `is` - a `thing`, an `avatar` or a `world` - its
`item_kind` (a thing's kind, an avatar's, a world's), a world's size in
`bytes`, whether it can be worn and, for a world the agent's sign-in cannot
take, why (`cannot_accept`; `status`'s waiting offer says the same), and
waits for `gift accept` or `gift decline` for the game's own 90 s, then goes
back as unanswered (`gift_offer_closed`); while it waits, any other offer is
turned away as busy, the game's one-at-a-time rule. The daemon draws no
offer dialog - it held every movement key for as long as an offer waited. An
accepted thing or avatar goes into the inventory and, if the agent may save,
is saved at once as a person's Accept saves it; if not, it is unsaved, and
the answer says so. An accepted world (#1847) is fetched from the admin's
saved copy first, as the game's Accept fetches it: the answer says
`fetching`, and how it ended arrives as a `gift_world_landed` event (`as`
the name it took, `saving`) or a `gift_world_not_landed` event with the
game's reason - `gift accept --wait` waits for it, and the admin hears the
answer only then. The answer and both events name `offer_arrived_epoch`, when
the offer arrived, and the wait matches on it as well as on the offer id: an
admin who signs in again counts offer ids from 0 again (#1845). Accepting a world on a sign-in from before world items is
refused with the game's sign-in-again sentence and the offer left waiting,
to decline. `gift give` offers an inventory item - a thing, a whole avatar,
or a whole world once the inventory holding it is saved - or a catalogue
thing to a player in the agent's world through the same path as a drag onto
the People list, refused where the drag is and in its words: an unsaved
world (`save inventory` first), a player whose game is too old for a whole
avatar or world or has not yet said which it is, a Catalogue avatar or world
(they have the same Catalogue). A gift is a copy, and the answer comes back
as a `gift_answered` event: `accepted`, or `declined`, `busy`,
`unavailable`, `unanswered`, `not_fetched` (a world's saved copy could not
be fetched), or `no_answer` when nothing came back in three minutes - a
world is answered once it has landed with them. A second offer to a player
who has not answered the first waits for that answer.

**The interface** (#1424). `ui` works the game's own windows the way a
person does, through AccessKit - egui's account of every widget it draws,
which is built only while a `ui` command is at work (kept on, it cost half a
point of a core at idle). A control is named by where it is drawn: its
window, the open section it sits in, the words to its left on its row or
just above its group, then its own label - `Settings > Ground avoidance: >
Off` - and never by its value, which the first edit would change. The end of
a path is enough when it names one control, and the icons a label is
dressed in may be left off; a name two controls share is refused with both
paths. Each command works one control by an AccessKit request aimed at that
control alone, after the checks a person's hand meets: one out of view is
scrolled into view first, one under another window has that window raised
first, and one behind a dialog, or greyed out, is refused. A tree's rows
(the Catalogue, the World Editor's items) take no request, so a pointer
selects them, once nothing else is drawn there. A row with rows under it
lists `"open"`, false or true, from its closer, which those trees draw as
the widget does and also say on the AccessKit tree; `ui expand` and `ui
collapse` press that closer, which leaves the selection as it was, and
`expand` answers with the rows now shown under it (#2010). A tree draws
only the rows its scroll area shows, so a row past the fold is not listed
at all: `expand` adds `more_below` when the rows under it may go on there,
and `ui scroll` brings them in. A command leaves no menu open and no field holding the
keyboard - either would stop the agent walking.

**What the agent may read and do there is settled** (#1424). Its windows are
People, Avatar, Inventory, Catalogue, World Editor, Settings, Controls and
the audio editor, the dialogs and menus its own clicks raise in them, and
the toasts. Chat is not one - it holds every line anyone in the room said,
and the agent hears its admin's only - nor Diagnostics, whose event log
names what other players sent, nor the gateway picker, the one surface that
shows Bluesky display names. A window the agent may not read is never read,
not even to suggest a near miss; `ui` names it by its title and says why.
Inside the others, a control whose work has a gate elsewhere is refused and
says what does the work: every Save (`agent save`, `--allow-save`), Visit
(`agent travel`), muting (whom the agent hears is its operator's choice),
and whatever would write the operator's clipboard or open their browser -
the daemon also drops egui's own requests to. The game's own dialogs - the
unsaved-edits dialog before a trip, sign-in-again - are never the agent's
to read or answer. Every answer to a command that could change a record
says which of the world, avatar and inventory records changed (`changed`,
bit for bit) and which were written without changing (`touched`): a panel
drawn with nobody touching it has rewritten a record before (#1390).
`--picture` draws the interface into a PNG beside the agent's `look`s - over
the fog's colour rather than the world, which is `look`'s - when asked and
at no other time. A picture is pixels, so it would show what the listing
never reads: none is taken while Chat, Diagnostics or the gateway picker is
open, or a dialog or menu the agent did not raise is up, and the refusal
says how to clear it (`ui close Chat` - closing reads nothing).

**Session logs** - the app records an append-only NDJSON session log
(`diagnostics/session-latest.jsonl` on native; downloadable from the
Diagnostics panel on web). [diagnostics.md](diagnostics.md) documents the file
locations, environment overrides, schema, and the analyzer.
