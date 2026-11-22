# Architecture

Technical overview of Symbios Overlands. For the newcomer pitch see the
[README](../README.md); for build/run instructions see [building.md](building.md);
for the session-log/diagnostics suite see [diagnostics.md](diagnostics.md).

The project is **"thin client, heavy world"**: no central game servers host the
worlds. Every world is a small recipe - a slim manifest record plus
content-addressed child generator records - on its owner's ATProto PDS; every
client deterministically expands that recipe into geometry, materials, audio and
physics locally, and peers exchange only transforms, edits and chat over a
direct WebRTC mesh.

## Engine stack

- **Engine:** Bevy 0.20 + Avian3D 0.8 (physics) +
  [`bevy_egui`](https://github.com/vladbat00/bevy_egui) + `egui_ltreeview`
  (UI, and the generator tree every editor is built around) +
  [`bevy_panorbit_camera`](https://github.com/Plonq/bevy_panorbit_camera)
  (third-person orbit) +
  [`transform-gizmo-bevy`](https://github.com/urholaukkarinen/transform-gizmo)
  (in-world editor handles; its Bevy layer carried in
  `crates/transform-gizmo-bevy`, ported to Bevy 0.20) + `fast-surface-nets` (the isosurface mesher
  behind `BlobGroup`).
- **Web renderer:** two bundles of the one crate (#1670): WebGL2, which
  every browser runs, and WebGPU (Bevy's `webgpu` feature) where the
  browser offers it; `index.html` picks. The WebGL2 bundle (`cfg(webgl2)`,
  set by `build.rs`) does without MSAA (FXAA smooths its edges instead),
  more than one shadow cascade and the depth prepass. Every visual effect
  draws on both, so every peer sees the same world: WebGPU raises quality,
  not the look ([building.md](building.md), "WebAssembly").
- **Procedural ecosystem:** the sovereign `symbios` family -
  [`symbios-ground`](https://github.com/TheJanusStream/symbios-ground) (Voronoi
  terracing + hydraulic and thermal erosion),
  [`symbios` + `symbios-turtle-3d`](https://github.com/TheJanusStream/symbios)
  (L-systems), [`symbios-shape`](https://github.com/TheJanusStream/symbios-shape)
  (CGA shape grammars),
  [`symbios-tensor`](https://github.com/TheJanusStream/symbios-tensor)
  (tensor-field road topology for urban themes),
  [`bevy_symbios_texture`](https://github.com/TheJanusStream/bevy_symbios_texture)
  (a 61-generator procedural material catalogue - 39 tileable PBR surfaces plus
  22 alpha-masked cards, the particle sprites among them),
  [`bevy_symbios_audio`](https://github.com/TheJanusStream/bevy_symbios_audio)
  (node-graph synthesis + step-sequencer mixdown), and
  [`symbios-avatar`](https://github.com/TheJanusStream/symbios-avatar)
  (parametric rigged bodies: sculpting axes → skinned mesh + skeleton, and a
  wholly procedural motion layer) behind its Bevy layer
  [`bevy_symbios_avatar`](https://github.com/TheJanusStream/bevy_symbios_avatar).
  The generation algorithms live in Bevy-free core crates (`symbios-ground`,
  `symbios-texture`, `symbios-audio`, `symbios-avatar`, …); the `bevy_*` crates
  are thin plugin/upload wrappers - which is what lets the wasm Web Worker link
  only the cores.
- **Networking:**
  [`bevy_symbios_multiuser`](https://github.com/TheJanusStream/bevy_symbios_multiuser)
  over WebRTC ([`matchbox`](https://github.com/johanhelsing/matchbox)) for the
  peer mesh; [`proto-blue-oauth`](https://github.com/dollspace-gay/proto-blue)
  for ATProto OAuth and DPoP (the XRPC calls to a PDS are our own, in `pds`). Peer DIDs are authenticated against the
  relay-signed session map so a peer can't impersonate another identity over the
  unauthenticated data channel.

## Protocol safety

ATProto's DAG-CBOR encoding forbids floats, so every continuous spatial value is
wrapped in fixed-point (`Fp` / `Fp2` / `Fp3` / `Fp4` / `Fp64`, scale 1/10 000).
Every record class also carries a `sanitize()` step that clamps sizes, counts,
depths and octaves so a malformed payload from a hostile peer can't OOM or crash
the engine. Records cross the wire twice - as PDS fetches and as live peer
broadcasts - and both paths go through the same sanitizer.

Size is policed before either crossing. A publish is measured record by record
before any network I/O - a room writes a manifest plus one child per generator,
and each is weighed on its own: past the 100 KiB soft budget the editor's size
readout turns amber, past the 900 KiB hard ceiling the publish is refused and
the button greys out. The refusal matters beyond tidiness, because every publish
commits as one atomic `applyWrites` batch: a single record the PDS will reject
fails the whole save, and measuring at plan time is what lets the owner be told
which record is too big instead of watching an opaque rejection. The peer path is chunked rather than refused: a reliable
payload over ~48 KiB is split under WebRTC's 64 KiB SCTP whole-message ceiling
and reassembled on the far side, with the same 900 KiB backstop above which the
broadcast is dropped and counted. A world past that backstop reaches its guests
by its saves instead: while its live updates are refused, the owner's client
announces each save (`RoomRecordsPublished`) - and tells a newcomer whose join
push was refused - and a guest fetches the saved world from the owner's PDS, at
most once every ten seconds
([`network::room_refresh`](../src/network/room_refresh.rs), #1499). Never while
the live updates go out: a guest then holds the owner's live state, which can be
newer than a save just landing.

## State machine and the loading gate

A three-stage `AppState` (`Login` → `Loading` → `InGame`). The loading gate
waits on **all six** loading tasks - heightmap generation, the room-record /
avatar-record / inventory-record PDS fetches, the seeded ambient-audio bake,
*and* the room compile itself - before entering `InGame`, so a slow round-trip
can't leave the world half-loaded or silent, and the browser build's long
synchronous world build stays behind the loading screen instead of freezing the
first visible frame.

`Login` is not idle, though. With the login-world backdrop enabled (the
default) an `AttractScene` marker widens the terrain and world-builder system
groups into it, so the login screen orbits a genuine seeded overland - a demo
record from a per-visit random DID, compiled by the very same path, re-rollable
from a **New world** button and torn down on the way out. See
[`attract.rs`](../src/attract.rs).

## Compute offload

CPU-heavy generation runs off the render frame through one platform-routed
[`offload()`](../src/offload.rs) API: on native via Bevy's multithreaded
`AsyncComputeTaskPool`, on wasm via a bounded pool of warm Web Workers (Bevy's
task pools collapse to a single cooperative thread there, so an inline job would
stall the frame). At most four workers are live at once and three are kept warm
between jobs - spawning one per job cost 130 ms to 1 s in worker creation, module
fetch and wasm instantiation - and the wait queue has two lanes, so a
latency-sensitive job never sits behind a flood of bulk texture bakes. Four job
kinds route through it - the **heightmap**, the **audio bakes** (the room's
ambient bed plus per-construct spatial audio), the **texture bakes** (the
terrain's four splat layers on every target, plus - on wasm - every construct /
avatar / primitive material texture, which the upstream generator pool would
otherwise bake on the render thread; identical requests coalesce onto one
airborne job), and the **avatar builds** (meshing one rigged body from its
record, 68 ms at the draft atlas and 277 ms at full size - a player's, a
peer's, and since #1842 the item preview's picture of a rigged body,
built by the same job at the draft atlas, one build in flight for the stage). Three of the four
ride the urgent lane - everything but the texture bakes, whose only cost is
pop-in. Each job is a self-contained, serialisable `GenJob` whose pure `run()`
is byte-identical on both backends, keeping progressive loading deterministic
across peers.

The avatar build is the one job whose *reason* for existing is wasm rather than
throughput: native already had a real thread pool for it, but a browser
`AsyncComputeTaskPool` runs on the main thread, so every body would otherwise
be a dropped frame or several. It is also the only job whose result is not
plain bytes - a built body crosses the worker boundary **drawable, not
rebuildable**, under `symbios-avatar`'s `serde-avatar` feature.

The worker links only the Bevy-free `symbios-*` cores, so its `.wasm` stays
small - which is why the repo is a small Cargo workspace
([`crates/gen-jobs`](../crates/gen-jobs/) +
[`crates/gen-worker`](../crates/gen-worker/)), not a lone crate.

## Primitive faces and UV projection

Every parametric primitive presents **named faces**, and any of them can carry
its own material - the Second Life model, minus the stack of thin slabs that
faking it otherwise takes.

A face key is *semantic*, not an index: it says what a surface **is**, so it
survives re-parameterisation and cuts. The vocabulary is per family, and the
mesher is the authority - `enumerate_faces()` answers by building the mesh,
because the census depends on the whole cut state:

| Family | Untortured faces | Cuts can add |
| --- | --- | --- |
| Cuboid | `Side ±X`, `Side ±Z`, `Top`, `Bottom` | `Bore`, `Cut start/end` |
| Wedge | `Slope`, `Back`, `Left`, `Right`, `Bottom` | - (no revolve axis) |
| Tetrahedron | `Front`, `Left`, `Right`, `Base` | - |
| Plane | `Surface` | - |
| Sphere / Capsule / Superellipsoid | `Surface` | `Bore`, `Top`, `Bottom`, `Cut start/end` |
| BlobGroup | `Surface` | - (SDF cuts are emergent, untaggable) |
| Cylinder / Bevel / Spine / Lathe | `Wall`, `Top`, `Bottom` | `Bore`, `Cut start/end` |
| Cone | `Wall`, `Bottom` | `Bore`, `Top`, `Cut start/end` |
| Tube | `Wall`, `Bore`, `Top`, `Bottom` | `Cut start/end` |
| Torus / Helix | `Wall` (+ helix `Top`/`Bottom`) | `Bore`, `Slice start/end`, torus `Cut start/end` |

**Record.** Each primitive carries `faces: Vec<FaceOverride>`, elided when
empty, so nothing changed on the wire for rooms that don't use it. An override
is a **complete** material, not a delta - editing the prim's base material
later never bleeds into an overridden face. Its `uv_mapping` is the one
exception: `None` inherits the prim's own projection, which is what lets a
plain recolour avoid re-meshing anything.

**Dormancy.** An override naming a face the current cuts don't produce is
*dormant*, not invalid: it renders nothing, stays in the record, stays listed
(greyed) in the editor, and paints again the moment the cut is restored. A
path-cut cuboid, for example, drops `Side −Z` and gains the two cut faces, while
hollowing it adds the `Bore` - toggling either must not destroy work.

**Mesh and spawn.** Every mesher emits a `FaceTable` alongside its `Mesh`:
contiguous triangle spans, marked at emission time, that tile the mesh exactly.
At spawn, a `FacePlan` groups faces by *(material, effective projection)* - so
draw calls scale with distinct materials, not with faces. One group is the
pre-face single entity, unchanged; several become a transform-only root
(markers, collider, children) with one render child per group. An override that
resolves to the base material therefore costs nothing at all.

**UV conventions.** `uv_scale` reads as *tiles per metre*, `uv_offset` in
*metres of surface*, `uv_rotation` in *degrees CCW*, applied as one affine over
the mapping. `Fit` means "keep the mesher's own analytic layout, spanning the
surface once" - the default for `Plane` (alpha cards must not tile), for the
revolved kinds (Cylinder, Cone, Tube, Lathe, Spine, Helix, Torus) and for the
smooth Sphere and Capsule, whose analytic mappings follow their own topology.
The flat-faced family - Cuboid, Wedge, Tetrahedron, Bevel and Superellipsoid,
whose stock parameterisations lay exactly one tile across *each* face
regardless of that face's size - defaults to `Box` (per-axis, in metres), as
does `BlobGroup`, whose mesher consumes the mapping itself.

**Authoring.** In the editor: the **Faces** section of any primitive's panel,
either from its dropdown or by clicking the face in the viewport ("Pick from
scene"). In code: `with_face(kind, FaceKey::Top, material)` in the catalogue's
[`util`](../src/catalogue/items/util/mod.rs) vocabulary - see
[`pv_panel`](../src/catalogue/items/space_outpost/mod.rs), whose photovoltaic
face and aluminium backsheet are one prim with one override.

## Avatars: two body kinds

An avatar record's `body` is a `$type`-tagged **open union**, the same shape
its `locomotion` half uses. Which arm it lands on decides
almost everything downstream:

- **`#rigged`** - a parametric skinned body from the `symbios-avatar` engine.
  Every seeded humanoid is one - there is no primitive-built humanoid - as is
  any body authored in the editor's Body tab. Its engine record is one of
  three body plans, and the game asks which through one kind
  ([`RiggedKind`](../src/pds/avatar/kind.rs), #1875): a **person**, a
  **four-legged beast** (dog, cat, horse or a cross, #1799) or a **winged
  body** (bird, bat, sugar glider or a cross, led by one family, #1859). It is
  read off the record where the record is what matters (the editor, the
  wardrobe, the fit) and off the built rig where the drawn body is (motion,
  dressing, the camera), since a browser holding an older cached worker draws
  a winged record as the stand-in person. A winged body takes its leading
  family's posture: a bird stands upright, a bat or a glider goes on four as
  a beast does.
- **`#generator`** - the classic `Generator` tree, spawned by the avatar-side
  spawner back through the world compiler's own primitive / L-system /
  shape-grammar machinery. This is the vehicle families: boat, airship,
  skiff, helicopter and airplane - each tree from a craft type's own builder
  (the boat since #1363, the skiff since #1364, the helicopter since #1614,
  the airplane since #1617 and the airship since #1657, when the last part
  catalogue retired).
- **Neither** - two marker variants that never appear on the wire. A record
  published *before* the union has no `body` field at all, and is treated as
  *no record*: the seeded default is synthesised, matching the record layer's
  no-automatic-migration rule. A body kind from a *newer* client is honoured as
  far as it can be - the peer renders a bare chassis - and is never
  re-serialized, so an old client cannot round-trip somebody's future body into
  nothing. The publish preflight refuses a record still carrying either.

The physics half is untouched by the choice: both kinds hang under the same
five locomotion presets, with the same colliders and controllers the record's
`locomotion` field asks for.

**A rigged body is stored by reference, across three collections.** Two of them
are the *sibling project's* lexicons rather than overlands ones, because a body
that is only your face in one application is not an identity:

| Collection | Key | Holds |
| --- | --- | --- |
| `network.symbios.avatar.avatar` | tid | one engine record per wardrobe entry, many per identity |
| `network.symbios.avatar.profile` | `self` | the identity's default-body pointer, kept in step with the worn body |
| `network.symbios.overlands.avatar.attachment` | tid | one worn prop: an owned *copy* of a `Generator`, its rig socket, its offset |

The overlands avatar record carries only record keys; the referenced records
are fetched in the same pass and hang on a `serde(skip)` `resolved` field, so a
peer resolves a body against its owner's PDS rather than trusting a copy
embedded in a broadcast. An identity with a wardrobe but no overlands record
spawns wearing its profile default instead of a seeded vehicle. Attachments are
capped at 16 - a bound, not a budget: each reference is one PDS fetch on every
peer that renders the wearer.

**Building and wearing.** A chassis whose resolved record differs *by value*
from what is standing under it kicks an `Avatar::build` through
[`offload()`](#compute-offload), one in flight at a time, latest-wins - the
guard the wasm path needs, where a dropped task does not cancel. Builds run on
a two-rung atlas ladder: 256 px while the record is still moving under an
editor, full size once it has been still for 0.8 s, so sculpting stays
interactive without shipping a draft skin. The finished body lands under a
child offset that puts the engine's ground plane (y = 0, at the feet) on the
chassis collider's bottom. A body on four legs - a beast, and a winged body a
bat or a glider leads - the physics has resting on the terrain and nothing else
plants its feet on the terrain itself instead, sampled under it each
frame through the pose it is drawn at, with rays reading in whatever stands on the
terrain within its reach (#1833): its chassis is held level, so on a slope that
plane runs through the hill. One resting on static structures - a floor, a
pad, a deck, a road - stands on their surfaces the same way: a surface joined
to the one under its feet, neighbour to neighbour within a step, as it is, so
a road is stood on as it climbs, crests and dips, and a beam as it rises past
the floor (#1884) - and where the structure spans the stance, the terrain
only down to a pelvis drop under the structure nearest it, so the terrain
beside a road is followed over a crest and the ground round a ramp's foot,
and neither the hill round a small platform under its downhill edge nor the
ground under a deck's edge beside the ramp (#1883); other ground within a step
of the plane it stands on, so a room's walls and the terrain under its floor
are not, and legs over a deck's edge are held at the deck's plane (#1834);
one on a boat,
another body or anything that moves keeps the plane, as a person and a bird
always do. Props are then plain
parenting: the Bevy layer
spawns a real entity per rig joint, so a prop rides its joint through every
motion for free - an identity offset lets the engine seat the prop just clear
of the *measured* surface, an authored offset is taken verbatim. Which sockets
a body is dressed at is its kind's
([`wardrobe.rs`](../src/pds/avatar/wardrobe.rs)): a person at every one, a
beast at its neck, back and crown (#1803), a winged body at its neck, crown
and both legs - not its back, where the wings fold, nor its hands, a wing's
wrists (#1879). A beast and a winged body wear only what is cut for an animal,
and at the crown what is seated there; a person never what is so cut. An
animal's cut is fitted to the body it lands on, a beast's by
[`beast_seat.rs`](../src/player/beast_seat.rs) and a winged body's by
[`winged_seat.rs`](../src/player/winged_seat.rs), read off what crosses the
web worker alone - a collar over a bird's feathers, a band at the middle of its
leg. A prop at a socket its body is not dressed at stays referenced, unworn.

**Motion is computed, never played back.** There is no clip library, no clip
fetch and no play-rate arithmetic anywhere in this path: the gait comes
off a single dimensionless speed that decides stride, cadence, duty and the
walk-run boundary; the idle, the leap, the swim, the goal-space gestures and
the blinking are all engine layers posed from what the chassis is actually
doing, and a winged body's flight too (#1877): the chassis' flight mode, its
beat and its time to contact drive the engine's airborne motion
([`aloft.rs`](../src/player/rigged/aloft.rs)), a landing held until the wings
have folded. Chat keywords reach the gestures with no command syntax to learn
([`emote.rs`](../src/player/emote.rs)): a person's four - a greeting, a yes, a
no and a bow - and a beast's and a winged body's own tables (#1806, #1878),
the winged one by its leading family's names, its rests among them.
The older cosmetic `AvatarGait` bobber still animates *generator* bodies and
only those.

Four metrics watch the subsystem: rigged build kick-to-land
latency, builds that produced no body, frames where a body strained a contact
its solver could not reach, and orphaned worn props swept. See
[diagnostics.md](diagnostics.md).

## Data flow

**Cold start (a fresh account):** DID → `fnv1a_64(did)` seeds a
`SceneCharacter` (landform × biome × theme + prosperity/escalation axes) →
per-domain derivers in `src/seeded_defaults/` fill in terrain and its grass,
palette, textures, atmosphere, scatters, a themed mini-settlement drawn from the
catalogue, and a layered ambient soundtrack → the result *is* a `RoomRecord`,
identical on every peer that derives it. Authored values always win; the
derivers only fill what's unset.

**Load:** OAuth session → PDS record fetches (room / avatar / inventory, with
capped retry; an avatar wearing a rigged body resolves its wardrobe and
attachment records in the same pass) run alongside heightmap generation and the
ambient bake → the world compiler (`src/world_builder/`) walks the record's
`Generator` tree, spawning ECS entities per placement, time-sliced (~5 ms/frame)
with cached geometry/materials so identical blueprints are baked once and
instanced.

**Edit loop:** every widget in the owner-only World Editor mutates the live
`RoomRecord` in place → Bevy change detection triggers an incremental
recompile (only changed placement units rebuild) → the same record delta is
broadcast to peers, who mirror it - all before the owner presses **Save to
PDS**.

**Peer sync:** transforms stream on a fixed tick into per-peer jitter buffers;
identity is verified against the relay-signed session map; avatar records are
fetched from each peer's own PDS and expanded by exactly the path the local
avatar takes - the world-builder for a generator body, an offloaded engine
build for a rigged one - so a peer is never rendered from a copy somebody
broadcast.

## Project layout

The app is a library crate with a thin `main.rs` shim so integration tests in
[`tests/`](../tests/) can import the module tree directly. It also roots a small
Cargo workspace - the [`crates/`](../crates/) members are the Bevy-free
generation cores shared with the wasm Web Worker.

- [`src/pds/`](../src/pds/) - the record schemas and their PDS mapping:
  `RoomRecord` publishes as a slim manifest plus one content-addressed child
  record per generator and a long instance set's copies in content-addressed
  parts (lexicons `network.symbios.overlands.room` / `room.generator` /
  `room.copies`, written via `applyWrites` in an order a reader never sees
  half-done), `AvatarRecord` as
  `…overlands.avatar`, and the inventory as one record per stashed item
  (`…overlands.inventory.item`) - a generator blueprint, since #1838 a
  whole avatar by value (`avatar` instead of `generator`), or since #1839 a
  whole world (`world`: a small head - summary, part keys, byte length,
  digest - whose `RoomRecord` JSON lives in content-addressed parts in
  `…overlands.inventory.part`, fetched only when the world is loaded - or,
  from the giver's repo, when a world given to someone is accepted (#1844) -
  and written parts first, heads, head deletes, part deletes) - one payload per
  record, item names unique across every kind; see
  [`inventory.rs`](../src/pds/inventory.rs),
  [`inventory/avatar.rs`](../src/pds/inventory/avatar.rs) and
  [`inventory/world.rs`](../src/pds/inventory/world.rs)); the rigged body's own three collections
  ([`avatar/wardrobe.rs`](../src/pds/avatar/wardrobe.rs), two of them under the
  cross-app `network.symbios.avatar.*` lexicons); plus the `Generator` /
  `Placement` / `LocomotionConfig` / `AvatarBody` open unions, fixed-point
  wrappers, per-variant sanitisers, the publish-time record-size measurement
  and its budget, the tagged avatar part-composition catalogue
  ([`avatar/parts/`](../src/pds/avatar/parts/)) that the seeded outfit deriver
  fills its slots from, the socio-political passes that age a built catalogue
  tree (a material finish driven by the room's prosperity/escalation dials, and
  the escalation-driven ruin modifier that leans, settles and partly collapses
  a fought-over structure), the DAG-CBOR-safe audio/texture/contact-effect
  mirrors, and the shared XRPC plumbing.
- [`src/world_builder/`](../src/world_builder/) - the recipe → ECS compiler.
  The incremental, time-sliced executor ([`compile/`](../src/world_builder/compile/)),
  per-generator spawn arms (terrain, water, portal,
  [gateway](../src/world_builder/gateway.rs), sign, particles, L-system,
  shape grammar, primitives including SDF blob groups), the
  [instance spawner](../src/world_builder/instances/) that draws an instance
  set's copies from forms baked once per variant - merged near, a voxel
  shell far (#1643) - the cross-compile geometry / material caches, the
  source-keyed
  [image cache](../src/world_builder/image_cache.rs) shared by
  signs / portals / particles, and [spin](../src/world_builder/spin.rs) - the
  turn each client gives a node whose record says it turns (a windmill's
  sails, a wheel rolling with its vehicle, a flag streaming in the room's
  wind), and the slide and swell it gives one that moves along an axis or
  breathes its size (a bobbing buoy, a conveyor's crates, a pulsing cap,
  #1935), all three written by one component off one clock and held at the
  authored pose while an editor has a selection.
- [`src/ground_cover/`](../src/ground_cover/) - what the ground offers
  whatever grows on it (#1674): the terrain's height as a GPU texture, the
  splat weight map shared with the ground's material, and a cover mask of
  where something may grow, redrawn on the CPU from every static collider's
  outline on the ground and from the water once the world settles - the
  sea's level and each lake's (#1727), whose reach it writes into the
  weight map's second layer beside the shelter for the ground's damp
  margins.
- [`src/grass/`](../src/grass/) - the GPU grass (#1675): tiles of blades
  laid around the camera, each drawing a prefix of the same blades - the
  fewest that hold what can grow in it, none where nothing can, hidden
  behind a hill (#1693) - thinned far off as the square of the distance
  and laid there in 16 and 32 m tiles, out to 128 m at the High setting
  (#1694), the ground past them showing the grass to the fog (#1695,
  `terrain::GroundGrass`); each blade stood
  on the ground, grown and coloured by `assets/shaders/grass.wesl` from the
  ground cover's textures and a profile: the terrain's grass settings
  (#1700, `src/pds/grass.rs`, the World Editor's Grass section), and for
  each one left on Auto what the record's own ground layers, grass tufts
  and flowers give; a per-account quality setting. The ground
  and the grass share their large-scale variation, a tone drift over tens of
  metres and a mottle over a few (`assets/shaders/ground_common.wesl`,
  #1676): the splat's tone follows them, and the grass is drier where the
  ground drifts lighter and taller where it is darker.
- [`src/sky.rs`](../src/sky.rs), [`src/sky_light.rs`](../src/sky_light.rs) -
  the sky (#1671): a shader on the sky cuboid drawing the room's sky colour
  overhead, hazed toward its horizon as the fog hazes the world
  (`assets/shaders/sky_common.wesl`, shared with the cloud deck and the
  water's reflection), with the sun's or the moon's disc and the stars by
  night; and the sky light (#1680), an environment map built on the CPU
  from that same sky, which lights every PBR surface on a sky-lit camera in
  place of a flat ambient light.
- [`src/drawn_environment.rs`](../src/drawn_environment.rs) - the room's
  `Environment` as it is drawn now (#1677, #1678): the record's, at the
  hour of its time of day and under its weather, as the `DrawnEnvironment`
  the sky, the sun, the fog, the clouds, the water, the sky light, the
  ground's weather, what falls and the lightning read in place of the
  record's own.
- [`src/time_of_day.rs`](../src/time_of_day.rs) - a room's time of day
  (#1677): its `Environment` taken as its noon and drawn at the hour its
  record sets or the clock (UTC) turns it to - the sun along its arc,
  dimmed and reddened by the air, the moon by night, the sky, the horizon
  and the ambient light with it; it also tells the sky whether the key
  light is the sun or the moon.
- [`src/weather.rs`](../src/weather.rs) - a room's weather (#1678): overcast,
  rain, a storm, snow, fog or a dust storm (#1735) at an intensity, standing
  or coming and going with the clock (UTC) for about the share of the time it
  sets, laid over the room's light and air, and the ground
  keeping what fell - its wetness and snow cover, which the ground's and
  the grass's shaders draw from the shared fields in
  `assets/shaders/ground_common.wesl`, the water's rings its rain (#1683);
  [`src/weather/precipitation.rs`](../src/weather/precipitation.rs) draws
  what falls as one volume round the camera, placed by its vertex shader
  (`assets/shaders/precipitation.wesl`);
  [`src/weather/lightning.rs`](../src/weather/lightning.rs) a storm's
  lightning, struck on the clock, and its thunder; and
  `assets/shaders/storm_common.wesl` the gust fronts the grass, the foliage
  and the rain bend to together (#1684).
- [`src/terrain/`](../src/terrain/), [`src/urban/`](../src/urban/),
  [`src/splat.rs`](../src/splat.rs), [`src/water.rs`](../src/water.rs),
  [`src/clouds.rs`](../src/clouds.rs), [`src/wind.rs`](../src/wind.rs) -
  heightmap + Avian heightfield collider, four-layer splat material extension,
  Gerstner-wave water shader and the room's water at more than one level
  ([`src/water/bodies.rs`](../src/water/bodies.rs), #1594: its sea, and
  bodies - lakes round a terrain water layer's point, Berlin's own - each a
  level over its own cells, with the one lookup every reader asks, the level
  at a point), the lit cloud deck and the shade it casts, the
  vegetation wind-sway material extension (leaf buckets and ground-cover
  cards only, attached a frame after spawn so it inherits the
  asynchronously-baked procedural textures, and batched per source material
  so a 500-card scatter costs one wind material), and the road layer:
  [`src/urban/`](../src/urban/)
  meshes a `symbios-tensor` road topology into a ribbon draped over the terrain
  (graph sanitation → chain extraction → junction truncation → sharp bends
  rounded into arcs → network levelling → ribbon extrusion, any fold collapsed,
  with dead-end caps → junction hubs outlined by the streets' own curb lines),
  wired in as a terrain child that rebuilds reactively
  ([`roads.rs`](../src/terrain/roads.rs)), with themed buildings and street
  furniture injected onto its enclosed lots at load time
  ([`lots.rs`](../src/terrain/lots.rs)). Roads are **editor-opt-in**: seeded
  rooms grow no network - too heavy a default on wasm - so the layer only
  serves rooms whose author added a `RoadNetwork` generator. A seeded urban
  theme gets a mini-settlement and a social gateway instead.
- [`src/player/`](../src/player/) - the five locomotion presets (HoverBoat,
  Humanoid, Airplane, Helicopter, Car) and both halves of the body that rides
  them. The *generator* half: the avatar-side tree spawner that routes avatar
  nodes back through the world-builder's primitive / L-system / shape-grammar
  machinery ([`visuals.rs`](../src/player/visuals.rs)) and the cosmetic
  idle/gait animation driven by the seeded `AvatarGait`
  ([`gait.rs`](../src/player/gait.rs), applied to the visual root, never the
  physics body). The *rigged* half: offloaded builds on the draft/full atlas
  ladder and the procedural motion driver
  ([`rigged.rs`](../src/player/rigged.rs)), worn props parented per rig joint
  ([`attachments.rs`](../src/player/attachments.rs)) and the chat-keyword
  gesture trigger ([`emote.rs`](../src/player/emote.rs)). Then avatar hot-swap
  on record edits, portal interaction - plus the shared ground-ray filter that
  hides every sensor volume, gateway veils and portal cubes alike, from the
  suspension and jump-grounding casts, so a walk-in zone never reads as ground
  - and fall-through respawn.
- [`src/interaction/`](../src/interaction/) - the contact-effects framework: one
  per-frame classifier feeds independent water-wake / particle-burst /
  splat-stain / decal / audio channels, plus the always-on material-keyed
  impact audio.
- [`src/pds/audio.rs`](../src/pds/audio.rs),
  [`src/audio_materials.rs`](../src/audio_materials.rs),
  [`src/audio_mute.rs`](../src/audio_mute.rs),
  [`src/world_builder/spatial_audio.rs`](../src/world_builder/spatial_audio.rs) /
  [`audio_resolver.rs`](../src/world_builder/audio_resolver.rs),
  [`src/seeded_defaults/room/audio/`](../src/seeded_defaults/room/audio/) - the
  procedural-audio subsystem: DAG-CBOR-safe `Sovereign*` mirrors of
  `bevy_symbios_audio` patches / sequences, material-keyed impact-SFX patches,
  the construct- and ambient-emitter spatial spawners, the URL/blob audio
  reference resolver, the app-wide master mute, and the seeded layered ambient
  soundtrack (baked in [`src/loading/`](../src/loading/) as one of the gate's
  six tasks).
- [`src/network/`](../src/network/), [`src/protocol.rs`](../src/protocol.rs) -
  peer wire format, jitter-buffered transform smoothing, identity
  authentication, live preview broadcast, item-offer arbitration, and
  app-layer chunking of oversized reliable messages under WebRTC's 64 KiB
  SCTP message ceiling. A gift (`ItemOffer`) gives a thing, or since #1844 a
  whole avatar by value or a whole world by its head alone, whose parts the
  recipient fetches from the giver's data server after Accept and keeps as
  its own snapshot; a whole gift goes only to a peer whose `Hello` says
  protocol 6 or later, and an older build refuses one cleanly as a thing it
  cannot place.
- [`src/camera.rs`](../src/camera.rs), [`src/avatar.rs`](../src/avatar.rs),
  [`src/social.rs`](../src/social.rs) - the third-person orbit camera + distance
  fog (and, in [`src/camera/first_person.rs`](../src/camera/first_person.rs),
  the first-person view the same camera zooms or V-switches into, #1745),
  the peer profile-picture cache that backs the chat / People panel icons,
  and the ATProto social graph: the mutual-follow resonance tagger for peers in
  the room, plus the TTL-cached mutuals enumeration service (paginated
  `getFollows` ∩ `getFollowers`) that the gateway destination picker lists a
  room owner's neighbourhood from.
- [`src/ui/`](../src/ui/) - the whole egui surface, not just a panel list.
  Panels: [login](../src/ui/login/), [chat](../src/ui/chat.rs),
  [people](../src/ui/people.rs) (with drag-to-gift, of a thing, a whole
  avatar or a saved world, #1844),
  [avatar editor](../src/ui/avatar/) (Body - the engine's own sculpting axes
  hosted in this window's chrome, plus the cross-app wardrobe - Attachments,
  Visuals and Locomotion, and a footer Save to Inventory that copies the live
  avatar into the stash), [inventory](../src/ui/inventory/) (items, whole
  avatars and whole worlds; an avatar row's Wear puts it back on, unsaved
  until the Avatar editor's Save, and a world row's Load into my world
  replaces the owner's world as a re-roll does - confirmed, one undo step,
  unsaved until the World Editor's Save; an avatar row, and a world row once
  the Inventory is saved, drag onto a person in the People list to give a
  copy, #1844),
  [catalogue](../src/ui/catalogue.rs) (items to place or copy, and since
  #1840 ready-made avatars of every kind: Wear puts one on through the
  Inventory's own wear path, Copy to inventory stashes it as an avatar item;
  since #1841 ready-made worlds - one procedural world per theme, one Berlin
  square per borough - described by a text card, built only on a click:
  Load into my world replaces the owner's world through the Inventory's own
  landing, confirmed, one undo step, unsaved until the World Editor's Save,
  and Copy to inventory stashes it as a world item; both windows picture
  the selection from one off-screen stage,
  [`item_preview.rs`](../src/item_preview.rs), on a render layer of its own -
  an item or a vehicle from its tree, and since #1842 a person, a beast or
  (#1875) a winged body as the game builds, hangs, dresses and stands it,
  built off the frame),
  [diagnostics](../src/ui/diagnostics.rs) (the 5-tab metrics/anomaly HUD),
  [settings](../src/ui/settings.rs), the
  [gateway destination picker](../src/ui/gateway.rs) (the room owner's mutuals,
  listed on contact with the gate), and the owner-only
  [world editor](../src/ui/room/) (Environment / Items /
  Placements / Effects / Raw JSON tabs, a footer Save to Inventory that
  copies the live world into the stash, plus a pop-out
  [audio editor](../src/ui/room/audio.rs) hosting the crate's audition strip
  above its node-graph and sequence canvases). Around them sits the shell: the [toolbar](../src/ui/toolbar.rs) that
  owns every panel's open flag, [computed non-overlapping window
  geometry](../src/ui/layout.rs), [global shortcuts](../src/ui/shortcuts.rs)
  (the Esc back-out ladder, Enter-to-chat, Ctrl+S publish), the
  [semantic theme](../src/ui/theme.rs) with its
  [affordance idioms](../src/ui/affordances.rs) and
  [font stack](../src/ui/fonts.rs) (bundled Noto, lazily-loaded CJK fallback),
  [toasts](../src/ui/toast.rs), [confirm / rename dialogs](../src/ui/confirm.rs),
  the [unsaved-edit guard](../src/ui/unsaved_guard.rs), the
  [travel surfaces](../src/ui/travel.rs) (in-flight overlay and portal approach
  prompt), and the bounded [undo/redo ring](../src/ui/undo/) - 32 whole-record
  clones, labelled, shared by the world and avatar editors on Ctrl+Z /
  Ctrl+Shift+Z.
- [`src/oauth/`](../src/oauth/) - ATProto OAuth 2.0 + DPoP (WASM redirect /
  native loopback), token refresh, and the periodically-refreshed relay
  service-auth token that underwrites the relay-signed session map. On the web
  a saved session is kept per ACCOUNT in `localStorage`, with each tab
  remembering in `sessionStorage` which account it signed in as
  (`session_store.rs`), so two tabs of one browser can hold two accounts and
  each restores its own on a reload; a tab that has signed in as nobody is
  offered the browser's most recent account behind a "Continue as @alice"
  button rather than resumed into it. The
  requested scope is granular rather than `transition:generic`: one `repo:`
  grant per written collection - derived at runtime from
  `pds::WRITTEN_COLLECTIONS`, so a new collection cannot ship unscoped, which
  is the failure this derivation exists to prevent - plus one `rpc:` grant for
  minting relay service-auth tokens. Repo *reads* need no scope at all. The hosted copy
  in `assets/client-metadata.json` must match, and an integration test says so.
  A grant older than a collection cannot write it: a save that needs one -
  a long instance set's copy parts, a world item's parts (#1839) - is refused
  up front with a sign-in-again sentence rather than after a partial write.
- [`src/seeded_defaults/`](../src/seeded_defaults/) - DID-seeded deterministic
  defaults, derived along two orthogonal axes: a natural *biome* and an
  artificial *theme*, plus continuous prosperity/escalation dials. Room side:
  terrain, a realistic-first palette (with a bounded exotic lean reserved for
  the fantastical themes), biome textures, the biome's grass (#1703, its
  ground-cover cards tinted to match), atmosphere, tree / rock /
  ground-cover / particle scatters, a themed mini-settlement near spawn (a
  landmark plus secondary buildings and scatter props, drawn from the catalogue
  by theme and sited inside buildable regions segmented from a derive-time
  proxy heightmap, each where its plinth reaches the ground under its whole
  footprint - #1773), exactly one social gateway on the origin→landmark approach
  - which also fixes the room's default landing pose - with the owner-identity
  monument standing beside it, a light
  theme accent nudged back onto the natural derivers (fog tint, particle mood),
  and the layered ambient soundtrack. Avatar side: one of eight chassis
  families (boat / airship / humanoid / beast / winged / skiff / helicopter /
  airplane) plus its palette, body proportions and gait. The family is a
  staged pick (#1614): a sixth of seeds are helicopters, a sixth airplanes
  (#1617), the rest keep the four-way pick they always had, one in eight of
  those it puts on foot is a beast (#1808), about one avatar in 48, and one in
  eight of the persons left has wings (#1882), about one in 55 - each stage on
  a salt of its own, hunted so every person the tree names stays one. Every vehicle family is
  drawn by one builder per seeded craft type, reading every line and mount
  off a single profile - `HullProfile` for the boat (#1363), `BodyPlan` for
  the skiff (#1364), `PodPlan` for the helicopter (#1614), `FusePlan` for
  the airplane (#1617), whose record also carries where her drawn wheels
  stand so the physics sits her tail-down on them, and `HullPlan` for the
  airship (#1657; each of its seven types reads a hull profile of its own,
  #1658-#1663), the last family to leave the tagged part catalogue and
  the outfit that filled its slots - which is what stopped their trim
  floating and their mounts needing embed fudge factors. The humanoid family short-circuits both
  pipelines and rolls a seeded `symbios-avatar` engine record instead, whose
  stature the locomotion capsule is then cut to; the beast family rolls one on
  four legs, with the capsule lying along its trunk; the winged family rolls a
  bird, a bat, a glider or a cross as the engine mixes them, its size clamped
  to the engine's range (#1882), fitted - as one made in the editor is - by its
  leading family's posture, with the flight section its body flies by
  ([`fit.rs`](../src/pds/avatar/locomotion/fit.rs)).
- [`src/catalogue/`](../src/catalogue/) - code-shipped read-only library of
  starter generator blueprints (576 entries by the count of 2026-11-18,
  `items::ENTRIES` the one to trust: themed buildings and props across the 24
  themes, their street buildings, the plants, the cross-theme civic
  kit, the family gates and monuments, the wearables, the places for crafts,
  the patterns and the tool), organised by theme and structural role (landmark
  / secondary / prop / plant / pattern / tool, plus the per-theme gateway and
  owner monument), functionally analogous to a user inventory but always
  present; the same entries the seeded settlement deriver draws from, but for
  the few listed in the Catalogue alone (`CatalogueEntry::seeds_worlds`, #1940). Beside them,
  [`avatars.rs`](../src/catalogue/avatars.rs) lists the Catalogue's avatars
  (#1840): recipes, not stored records - each a slug, a name, its
  `AvatarPins` and a start seed, built on demand by the pinned re-roll's hunt
  and `AvatarRecord::default_for_seed` and cached for the process. One entry
  per craft type, plus six people, six beasts and five winged bodies (an owl,
  a fruit bat, a sugar glider and two crosses, #1882) chosen by what the
  engine's own roll varies; a drift test holds every entry to its name. The
  Attachments category holds the wearables, a person's and
  an animal's: the collar and the ear bow for a beast or a winged body, the
  saddle pad for a beast, and the leg band (#1879) for a winged body.
  [`worlds.rs`](../src/catalogue/worlds.rs) lists its worlds (#1841) the
  same way: each a slug, a name, its `ScenePins` and a start seed, built by
  the World Editor re-roll's hunt and `build_room_with_source` for the
  signed-in owner - never cached, and never built to be looked at. One
  procedural entry per theme on a landform and biome it suits (together
  every landform and every biome), and one Berlin entry per borough; a
  drift test holds every entry to its name.
- [`src/editor_gizmo/`](../src/editor_gizmo/) - bridge between the editor
  selection and the in-world 3D transform gizmo, plus the scene context menu.
  Includes [`face_pick.rs`](../src/editor_gizmo/face_pick.rs) - the viewport
  half of the Faces panel's "Pick from scene": a mesh raycast (the only query
  that reports a triangle index, which Avian's convex-hull rays cannot)
  resolves the clicked triangle to a face key and hands it to the override
  editor - and
  [`blob/`](../src/editor_gizmo/blob/) - in-scene BlobGroup element
  editing: the evaluated surface renders as an edge-line wireframe and
  each element gets a red (carve) / green (add) proxy the gizmo can drag,
  with the SDF re-meshing live under the drag.
- [`src/diagnostics/`](../src/diagnostics/) - the diagnostic suite: a typed
  append-only session-event stream with a native NDJSON sink, a shared metrics
  registry scraped at 1 Hz, an anomaly/invariant rule engine that runs live and
  replays offline, and the offline analyzer behind
  `render --analyze-session` / `--diff-sessions`. Two crash-survival paths hang
  off the stream: a process-global panic shadow that dumps the last events to
  `session-panic-<pid>-<millis>.jsonl` on a native fault, and a `localStorage`
  tail on wasm that survives a hard OOM and is offered for download on the next
  boot. [`src/alloc_track.rs`](../src/alloc_track.rs) feeds the registry from
  below on wasm: a tracking allocator wrapping dlmalloc that reports live bytes
  per size class and fingerprints every allocation ≥ 16 MiB - which is what
  tells one huge buffer apart from a million-object leak - with a native
  backtrace-printing twin behind the `alloc-trace` feature. See
  [diagnostics.md](diagnostics.md).
- [`src/loading/`](../src/loading/), [`src/state.rs`](../src/state.rs),
  [`src/boot_params.rs`](../src/boot_params.rs),
  [`src/attract.rs`](../src/attract.rs),
  [`src/logout.rs`](../src/logout.rs) - state-machine plumbing (with the
  generic per-record fetch/retry pipeline and the per-task loading screen),
  shared resources, landmark-link parsing, the attract-mode login backdrop -
  which widens the world-pipeline gate into `Login` so the login screen orbits
  a genuine seeded overland compiled through the real pipeline, re-rollable and
  torn down on the way into `Loading` - and the on-logout cache teardown.
- [`src/config.rs`](../src/config.rs) - centralised tuneable constants
  (lighting, fog, locomotion physics, terrain, splat layers, textures,
  vegetation wind, contact-effect pools, networking, HTTP timeouts, UI
  windows).
- [`src/prefs.rs`](../src/prefs.rs) - the machine-local counterpart: which
  panels are open, the per-window rects, the gizmo frame, the master mute, the
  muted DIDs and the `LocalSettings` toggles, persisted to files (native) /
  `localStorage` (wasm) behind a debounced change-detection save. Deliberately
  *not* PDS records - they describe this client, not the world. Each account
  that signs in on the machine keeps its own set under its DID, swapped in and
  out as the session changes; only the login screen's settings (its theme,
  interface size and live world backdrop) belong to the machine. The shared
  `prefs.json` older builds wrote is read-only, the starting copy for an
  account with no settings of its own yet.
- [`src/offload.rs`](../src/offload.rs) + [`src/offload/`](../src/offload/),
  [`crates/gen-jobs/`](../crates/gen-jobs/),
  [`crates/gen-worker/`](../crates/gen-worker/) - the compute-offload layer: the
  platform-routed `offload()` dispatcher (native `AsyncComputeTaskPool` / wasm
  Web Worker), the serialisable `GenJob` definitions, and the slim no-Bevy
  worker crate that runs them off the main thread on the web.
- [`src/web_assets/`](../src/web_assets/) - the web build's default asset
  source (#1958). It fetches only the files under `assets/`, from the list
  `build.rs` writes for wasm32, so neither the asset server's `.meta` checks
  nor the WESL loader's import guesses reach the server, and it asks again,
  with growing waits, when the server or the network fails rather than
  answers. Native builds read the folder from disk.
- [`src/render_tool/`](../src/render_tool/) +
  [`src/bin/render.rs`](../src/bin/render.rs) - a native-only headless tool:
  contact-sheet renders through the real spawn path (`--avatar` - vehicle seeds
  only, since a rigged body has no tree to walk - `--catalogue` / `--prim` /
  `--room` / `--generator`, with `--ages` for a plant age-progression grid and
  `--wear` for a wearable dressed on seeded rigged bodies, one per row;
  `--terrain` is the one whose subject is the *ground*, building the room's
  real heightmap and four-layer splat and shooting grazing views across
  `--view` metres of it - `--room` puts settlement structures on a flat plane
  and skips terrain entirely; `--world` compiles the whole seeded world
  through the game's own terrain / road / lot / placement / atmosphere
  pipelines, the registrars the login backdrop leans on, and waits for the
  compile to settle; `--frames` turns any single-camera shot into a GIF clip
  from a camera rig on a hand-stepped virtual clock, `--walker` walks a
  seeded body across that world, and `--editor` draws the game's own toolbar,
  World Editor, Catalogue and transform gizmo over it under an offline
  stand-in session, with `--editor-script` playing clicks, typing and gizmo
  drags on the same clock),
  plus the no-render text modes - offline diagnostics (`--analyze-session`,
  `--diff-sessions`, `--road-dump`), the survey/dump tools (`--family-seeds`,
  `--outfit`, `--dump`, `--describe`) and the content
  audits the overhaul loop runs on (`--room-census`, `--scatter-census`,
  `--settlement-drop`, `--foundation-audit`, `--gateway-fit`, plus
  `--scatter-plot`, which prints nothing and instead writes a plan-view PNG of
  a room's scatters). See [building.md](building.md#developer-tooling).
