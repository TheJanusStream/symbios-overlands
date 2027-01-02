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
  not the look ([building.md](building.md), "WebAssembly"). Under WebGL2 what
  a frame sends stays in the page's memory until the card is through with it,
  so while more than four frames wait the next one begins later
  ([`frames_waiting.rs`](../src/frames_waiting.rs), #2111). Its meshes are
  laid with a word to the page that they rest, so that the browser keeps them
  on the card ([`resting_meshes.rs`](../src/resting_meshes.rs), #2129).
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
broadcast is dropped and counted. A world's update alone goes on past it: it is
packed first ([`network::pack`](../src/network/pack.rs), #2144), and refused past
3 MiB. A world past that reaches its
signed-in visitors by its saves instead: while its live updates are refused,
the owner's client announces each save (`RoomRecordsPublished`) - and tells a
newcomer whose join push was refused - and a signed-in visitor fetches the
saved world from the owner's PDS, at most once every ten seconds
([`network::room_refresh`](../src/network/room_refresh.rs), #1499). Never while
the live updates go out: a signed-in visitor then holds the owner's live
state, which can be newer than a save just landing.

## Two sessions, one account

A save never deletes what another session of the account saved (#2068,
[`pds/save_guard.rs`](../crates/records/src/pds/save_guard.rs)). Every record carries the mark
(CID and a print of the content) of the copy it was read from, and a save reads
the account again before it writes. For a world the manifest's mark stands for
all of it. A copy with another mark, unless this session wrote it, stops the
save: nothing is written and [`ui/save_question.rs`](../src/ui/save_question.rs)
asks, naming what keeping this copy would remove. The write carries
`swapCommit`, so a save landing between the read and the write is refused by the
server and looked at again; a save of several batches follows its own commits.
The inventory is compared item by item, and only an item changed on both sides
is asked about.

Each record is also signed with the version that wrote it (`written_by`). A
build that finds a newer version's record, with fields it would drop, asks
before it saves over them. Builds from before the signature cannot know, so this
protects from the first release that has it.

**Unsaved work is kept on the machine it was made on** (#2082,
[`ui/drafts`](../src/ui/drafts/mod.rs)): a *draft* of each changed record - the
world, the avatar, the inventory - is written a few seconds after a change, to
`drafts/` beside the preferences on the desktop and to the site's own cache
storage in a browser. It is never uploaded. A slot belongs to one account and
one record, and nothing is kept in somebody else's world or in a guest visit.
A draft names the saved copy it was made on. On the next arrival its owner is
asked - continue or discard - and where the account holds a newer copy by then
the question names what going on would remove. Continuing changes the live
record alone, so the save after it is careful as any other. The toolbar's
"Save - 12 changes" counts the same difference and runs the editors' own saves.
The daemon keeps no drafts.

Two windows of one account share a slot, and the one that changed something
last has it. A draft is signed by its session, and only that session, or one
that asked its owner about it, throws it away. A slot that could not be read,
or that holds a later version's draft, is not written to for the rest of the
visit; the person is told that their changes are not kept. A write that failed
is tried again every half minute.

## State machine and the loading gate

A three-stage `AppState` (`Login` → `Loading` → `InGame`). The loading gate
waits on **all six** loading tasks - heightmap generation, the room-record /
avatar-record / inventory-record PDS fetches, the seeded ambient-audio bake,
*and* the room compile itself - before entering `InGame`, so a slow round-trip
can't leave the world half-loaded or silent, and the browser build's long
synchronous world build stays behind the loading screen instead of freezing the
first visible frame. A guest's avatar and inventory are not fetched: they are
installed on the gate's first frame ([below](#visits-without-an-account)).
The sound is the one of the six the gate does not wait out: once it is the last
thing missing it holds the door ten seconds more, and then starts late, in the
world (#2069).

## What a record may cost the people beside it

A record says how a thing grows, not how big it gets, so the limits on its text
do not bound its drawing. These do (#2069):

- **Grammars are counted before they are meshed**
  ([`world_builder/grammar_budget.rs`](../src/world_builder/grammar_budget.rs)):
  the nodes of a body share one budget, each worn thing has a smaller one, and a
  world's generators share one. A grammar over what is left loses sides first,
  then steps of growth, and is drawn as a plain box at last. The record is not
  changed; its maker reads it at the grammar in the editor, and the log says it
  once. The budgets stand well above everything in the Catalogue, the seeded
  bodies and worlds, which a test holds.
- **A peer's body and what it wears are rebuilt at most once in 1.5 seconds**
  ([`player/hotswap.rs`](../src/player/hotswap.rs)), and one that took long
  rests ten times as long as it took. The newest record wins and the last one
  sent is always drawn.
- **A sound is at most five minutes long when it is baked**
  ([`pds/sanitize/audio.rs`](../crates/records/src/pds/sanitize/audio.rs)), and no recipe costs
  more than a fixed amount of work.
- **A job in a web worker has a time limit**
  ([`offload/worker.rs`](../src/offload/worker.rs)): past it the worker is let go,
  its place is freed, and whoever waits for the job goes on without it.

`Login` is not idle, though. With the login-world backdrop enabled (the
default) an `AttractScene` marker widens the terrain and world-builder system
groups into it, so the login screen orbits a genuine seeded overland - a demo
record from a random `did:attract:` DID, compiled by the very same path,
re-rollable from a **Change the view** button and torn down on the way out. See
[`attract.rs`](../src/attract.rs).

Where the card leads to a world - a link's, or the first of the door's list -
that world stands behind it instead, as soon as its owner is known to be open to
guests, seen from where the visitor will arrive. A visit to it keeps it:
`Loading` finds the record, the ground and the compile already there and lasts a
frame or two. Whoever signs in, or visits another world, leaves it behind like a
demo world. See [`attract/ahead.rs`](../src/attract/ahead.rs).

## Visits without an account

**The word.** Here and in the UI a **guest** is somebody in a world without
an account (#1962): nothing they build or change is saved, and they meet
nobody. Where this document means a signed-in person in someone else's
world, it says "signed-in visitor". Older comments across the crate still
call that person a guest - in `protocol.rs`, `src/config/`, `src/network/` and
`ui/room/publish.rs`, for example, and `diagnostics/event.rs` uses both
meanings. The UI uses "guest" in the new meaning only, but only one half of
that is scanned:
`ui::fonts::glyph_coverage_tests::ui_copy_calls_somebody_without_an_account_a_guest`
fails UI copy that calls a guest anything else (anonymous, logged-out,
spectator), and nothing scans for "guest" used of a signed-in visitor.

**The guest model** ([`guest.rs`](../src/guest.rs)). A guest holds no
`AtprotoSession`. A `GuestVisit` resource stands instead, with two fields:
`did`, a per-visit `did:guest:<16 hex>` identifier (`guest_did`, from the
wall-clock millisecond) that seeds what is drawn locally and is never sent or
looked up - it fails `is_resolvable_did` and `is_did_syntax`, like the
backdrop's `did:attract:` - and `external_media`, the visit's own switch for
pictures and sounds from other websites. The guest's body is
`guest_avatar(did)`: a person seeded from that identifier, whatever family the
seed would roll for an account. The gait and the lights an account's DID seeds
take the visit's identifier instead (`local_seed_did`, `LocalSeed`).
`GuestVisit` is session-scoped, so the logout teardown takes it
(`every_resource_the_guest_installer_installs_is_torn_down`). That teardown
leaves the web's saved sign-in alone while a `GuestVisit` stands
(`forgets_this_tabs_sign_in` in [`ui/logout.rs`](../src/ui/logout.rs)): a
resume that timed out keeps its blob for Retry, and forgetting "this tab's"
session would delete that account's sign-in from every tab.

**Arrival.** Two installers lead into `Loading`, both in
[`complete.rs`](../src/ui/login/complete.rs) and both through the shared
`install_arrival`: `install_completed_session` for a sign-in,
`install_guest_visit` for a guest. The arrival half clears the card's error,
inserts `BootEntrySpent` (the boot destination has been used, #1230 f19),
spends the tab's boot stash and takes our params out of the address bar on
the web (`boot_params::spend_boot_link`, #1981), removes a guest's
`GuestSignIn` and the tab's kept copy of it, sets `CurrentRoomDid`, hands the
spawn pose on and moves to `Loading`; only the sign-in remembers the world for
a reload. So after a tab's first arrival a reload replays no link: a signed-in
reload resumes where the person is, with no `entry::resume_override` to the
link's world, and a guest's reload opens the plain form. Before it, the stash
(`overlands_boot_params`, read by `boot_from_query`) still tells the OAuth
return leg after a denial where the link pointed
(`the_first_arrival_spends_the_stash_and_a_reload_replays_nothing`). A link
none of whose params reads (`?did=`) removes the stash, so an earlier link's
unspent stash cannot answer for it.
`install_guest_visit` inserts the `GuestVisit` and removes any `RelayHost`,
`AtprotoSession`, `OauthRefreshCtx`, `TokenSourceRes` and
`SymbiosMultiuserConfig` an earlier attempt left standing
(`the_guest_installer_installs_no_identity_and_no_relay` for what it inserts,
`a_visit_clears_the_identity_and_relay_an_earlier_attempt_left` for what it
removes); a sign-in removes the `GuestVisit`
(`signing_in_ends_a_guest_visit`). At the gate, `install_guest_records` puts
the seeded person and an empty inventory in place of the two fetches
(`a_guest_reaches_the_world_through_the_loading_gate`). The world is fetched
as for anyone, and needs no session: an account with no saved world opens its
generated default, while a fetch that fails (`guest::refused_world`: retries
spent, a record this build cannot read, no such account) raises
`LoadingRefused` and sends the guest back to the sign-in card with the reason
instead of a generated world shown as the owner's
(`a_guests_failed_world_goes_back_to_the_sign_in_card_told_why`). Native
`--did X --guest` is `EntryPlan::AutoGuest`: on a fresh start without `--pds`
or `--relay` the card presses the door for the person at the shell. A link
never presses anything (#1227); see [`boot_params.rs`](../src/boot_params.rs).

**The door** ([`ui/login/guest.rs`](../src/ui/login/guest.rs), #1969). A link's
card offers "Visit @alice's world"; the plain door offers its worlds, and
"Visit without signing in" for any other under **More**. A press reads the Destination field through `door` - the sign-in
form's own `validate_destination`, a DID only in resolvable syntax, a blank
field refused with a reason - and spawns a `GuestBeginTask`: an `@handle` is
resolved to its DID, the owner's opt-out is checked, and
`poll_guest_begin_task` starts the visit through `install_guest_visit` or puts
the refusal on the card. The door is shut while a sign-in is in flight, a web
tab's resume included; the preflight counts as login activity, so no backdrop
is seeded behind it, and leaving `Login` drops it.

**Worlds to visit** ([`ui/login/worlds.rs`](../src/ui/login/worlds.rs), #1984).
The door leads with them (#2077): a grid of tiles, each a picture, the world's
name, "by @handle" and one line, and each one press from being inside; signing
in, the destination and server fields under **More**, one line of news and the
foot come below. The roster is compiled in: for now the regions of the owner's
agents, under a line saying AI agents built them. A press runs the door's own
preflight for that world's DID with no pose. A link's card never shows it. The
website's `worlds` array is the other copy of six of its entries. The pictures
([`ui/login/door.rs`](../src/ui/login/door.rs)) are JPGs of under 40 KB in
`assets/door/`, asked for only while the tiles are on screen and let go with
the door. Everything stands in one column that scrolls, so a small or narrow
screen drops nothing and nothing lies on anything
(`everything_is_on_every_screen_and_nothing_lies_on_anything`).
On the web it is not drawn while a page load's own sign-in runs - a saved
session's resume or the return from the authorization server - so a signed-in
reload asks nothing.

**The opt-out.** An owner whose profile carries Bluesky's self-label
`!no-unauthenticated` is not open to guests. `guest::open_to_guests` reads the
profile's labels from the public AppView's `getProfile`, without a session
(`fetch_profile_labels`). Only the AppView's exact
`400 InvalidRequest "Profile not found"` sends it on to the owner's own
`app.bsky.actor.profile/self` record on their PDS, whose `selfLabels` it reads
(`fetch_pds_profile_labels`). Then `admission` refuses that label unless it is
a negation. The order lives in `opt_out_check`, which runs over injected
fetchers so it is tested without a network. The read fails closed: no answer,
a timeout, a server error or a body that does not read is
`GuestRefusal::Unchecked`, and a deactivated or suspended account is refused
by name (`the_profile_answer_admits_only_what_it_can_read`,
`the_opt_out_check_reads_the_labels_then_admission_decides`). Three answers
carry no label instead: a DID method the network cannot resolve (no request is
made), a DID whose PDS lookup finds nobody, and the PDS's `400 RecordNotFound`
(an account with no profile record). The first two name nobody, and the world
fetch then refuses them as no such account. The check over the network guards
the first four places below; the last three read the labels that arrive with
the answer they already fetch, through `hidden_from_guests` (`admission`'s
rule, and labels that do not read count as opted out, with no PDS fallback):

- the door's preflight;
- portal travel, the look ahead at a door one walks towards, and the World
  Editor's list of another world's openings (`crossing::over_there`): for a guest
  only, `travel_outcome` checks before fetching,
  and `guest_stop` ends a refused journey with a toast and the guest's world
  untouched - as it does a world a guest cannot open (unreadable, or no such
  account); a guest's hop that lands is not remembered for a reload
  (`remember_travelled_room`);
- the portal's name: a guest's approached portal is checked before its handle
  is looked up, and a refusal goes into the `WorldNames` hidden set, so the
  approach prompt and the travel overlay name nobody
  ([`ui/travel.rs`](../src/ui/travel.rs));
- a link's card (#1977): for the confirmation plan, `resolve_boot_destination`
  checks the owner before any name is looked up (`OwnerCheck`); a refused
  owner is not named, and an opted-out, deactivated or suspended one leaves
  only the sign-in;
- the gateway list: `social.rs` marks a mutual `opted_out`, and `gateway_rows`
  leaves those rows out of a guest's list - and the font loader's script scan
  (`fonts.rs`, `detect_script_needs`) skips their names, which a guest is never
  shown; the front door's worlds below them pass the door's own check
  (`ui::login::judge`) before a guest sees them (#2074);
- profile pictures: `avatar::fetch_avatar_bytes(did, for_guest)` fetches no
  picture and keeps no handle for such an account, `for_guest` stamped into the
  image cache;
- the door's worlds to visit (#1984): one batched AppView read per showing of
  the sign-in screen (`guest::fetch_guest_profiles`, `getProfiles`), started
  the first frame the list would show, and `worlds::judge` shows an entry only
  when the read answered, listed the account, its labels read and do not opt
  out, and its handle verified (not `handle.invalid`); until the answer, and
  for a read that failed, nothing is drawn.

**What a guest cannot do.** Save anything: every save path needs the session,
and a guest has none. Because none stands, no production system may take it as
a bare `Res`, which would panic on a guest's first frame
(`no_production_system_takes_the_session_unconditionally`; the render tool's
one read is sanctioned). Meet anybody: nothing installs a relay config for a
guest, and a portal arrival opens no socket for one
(`a_guests_portal_arrival_leaves_no_relay_config`). With no relay, a guest
gets none of the live edits or save notices above, and sees the world as it
was saved when it was fetched, without refreshes. Reach a web address the
world names, while the visit's switch is off (below). On top of that, a click
into the scene reaches neither the world nor the guest's own body
(`scene_reach`), Enter-to-chat and Ctrl+S stand down, and
`toolbar::panel_refusal` keeps Chat, People, Avatar, Inventory and the World
Editor closed with a reason; the Catalogue opens browse-only. A guest's bar
(#2078) therefore has none of them: it is the world's name with the guest's
menu, Places (the door's worlds, [`ui/places.rs`](../src/ui/places.rs)), the
sound, Controls, Settings and "Get your own land", drawn from the same list as
an account's bar (`toolbar::BAR`). A guest has no
preferences slot: the visit starts from the login screen's set, and when it
ends that set is installed again, so only what belongs to the login screen
itself (its theme, interface size and backdrop) keeps a guest's change
(`a_guests_visit_ending_puts_the_login_screens_set_back`).

**Outside media.** `guest::effective_external` is the one policy: the visit's
`external_media` for a guest - off at the start of every visit, switched in
Settings for that visit - and the saved `LocalSettings.load_external_assets`
otherwise. `stamp_asset_policy` stamps it into the image and audio caches
every frame in `PreUpdate`; the ground's web layers, contact sounds and the
editors' asset status line read it too. Only a bare web address is held back:
blobs and profile pictures come through the identity infrastructure. A world
asks for its media once, as it is built, so a change while `InGame` builds the
shown world again
([`media_rebuild.rs`](../src/world_builder/media_rebuild.rs), #1976), for a
guest and a signed-in viewer alike. `MediaRebuildState` keeps the policy the
world was built under (adopted on the first `InGame` frame, forgotten on
leaving). On a change in a world that asked for anything at a web address, the
player is held - a `TravelingTo` in `TravelPhase::Rebuilding`, the body's
velocity kept in `HeldMomentum`; during a journey the journey's own marker
holds them instead and lands them at rest - and once the body is frozen a
`ReplanRequest` compiles the world afresh without stamping `LiveRoomRecord`,
with the part material caches emptied and the soundtrack and the ground
dispatched again where they are on another website. `rebuild_settled` lets the
hold go once the compile is done, a frame old, with no replan left to take and
every instance set drawn, or after `REBUILD_HOLD_DEADLINE_SECS` (60 s); the
player stays where they stand and gets the momentum back. Meanwhile People's
Visit, Return to spawn, Travel to my world and the agent refuse with
`WORLD_REBUILDING_REASON`. Wearables are not rebuilt: they follow the policy
the next time they are put on.

**Signing in from a visit** (#1971). The guest chip's "Sign in to build, chat
and be seen" inserts `GuestSignIn { room_did, pos, yaw_deg }` - the pose Copy
Landmark Link writes, `boot_params::landmark_pose` - and leaves along Leave's
path. "Get your own land" does the same with `own_land` set, which leaves the
destination blank: the sign-in then leads home and not back. It is not session-scoped, so it outlives the visit's teardown, and
`ui::logout::tests::only_the_listed_sites_add_or_remove_a_guests_sign_in_spot`
names every site that touches it: the guest chip adds it; `install_arrival`
removes it, for either installer; the unsaved-edits guard removes it when the
guest declines to leave; the web card's "Continue as", clicked while the field
names another world, removes it at the click. While it stands the field is
pre-filled with the guest's world and the plan is `Idle` (`entry::card_plan`):
no link card, no owner check, nothing submitted by itself. `entry_pose` (in
[`ui/login/guest.rs`](../src/ui/login/guest.rs)) carries the spot into the
sign-in's `PendingAuth` target, or into a new visit, while the field still
names that world - and, for everyone, a link's pose reaches `PendingAuth` only
while the field still names the link's world. `entry::resume_override` gives a
web tab's "Continue as" the same world and spot. The Destination field has a
stable `id_salt`: the return note above it comes and goes with the field's
text, and would otherwise shift its automatic id and drop its focus mid-word.
The account that signs in may be a bigger body than the guest's person, so an
explicit spawn height is floored at the ground plus that body's set-down
(`player::spawn::spawn_pose`, #1978). On the web the tab keeps a copy too
(#1979): the chip's press writes `GuestSignIn` with a timestamp into
`sessionStorage` (`overlands_guest_sign_in`, `guest::store_sign_in_spot`), the
boot reads it back into the resource (`guest::sign_in_spot_on_boot`) when it is
no older than `SIGN_IN_SPOT_TTL_MS` (thirty minutes: a sign-in round trip with
room to spare, but not a copy of the tab made later by Duplicate Tab or a
restored session, both of which copy `sessionStorage`) and stamped no more than
a minute ahead of the clock (`SIGN_IN_SPOT_CLOCK_SKEW_MS`), and every removal of
the resource forgets it (the same site-list test holds both). A link opened
in the tab forgets it too, as a new choice of where to go
(`boot_params::boot_from_query`). So a Cancel on the consent page, or a reload
before signing in, brings back the card on the guest's world and spot, even
though the arrival spent the boot stash; nothing is submitted by itself
(#1227). Native keeps the resource in memory across a sign-in.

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

The page never builds a body itself, so the avatar engine's builder, its human
figure, its wardrobe and its hide are in the worker alone (#2057, #2138): the game
adds `bevy_symbios_avatar::AvatarDrawPlugin`, the half that draws, and calls no
`GenJob::run`, which would link every job into whoever calls it. What the page may
do itself where no worker answers is `GenJob::run_land`. A head is measured by the
worker for the same reason, never on the page.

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
[`util`](../crates/catalogue/src/items/util/mod.rs) vocabulary - see
[`pv_panel`](../crates/catalogue/src/items/space_outpost/mod.rs), whose photovoltaic
face and aluminium backsheet are one prim with one override.

## Avatars: two body kinds

An avatar record's `body` is a `$type`-tagged **open union**, the same shape
its `locomotion` half uses. Which arm it lands on decides
almost everything downstream:

- **`#rigged`** - a parametric skinned body from the `symbios-avatar` engine.
  Every seeded humanoid is one - there is no primitive-built humanoid - as is
  any body authored in the editor's Body tab. Its engine record is one of
  four body plans, and the game asks which through one kind
  ([`RiggedKind`](../crates/records/src/pds/avatar/kind.rs), #1875): a **person**, a
  **four-legged beast** (an animal of a species, #2128; a dinosaur is one here,
  on two legs or on four), a **winged
  body** (an animal of a species that flies: a bird, a bat, a sugar glider,
  #1859, #2131) or a **bug** (an insect, a spider or a scorpion, on six legs or
  on eight). It is
  read off the record where the record is what matters (the editor, the
  wardrobe, the fit) and off the built rig where the drawn body is (motion,
  dressing, the camera), since a browser holding an older cached worker draws
  a winged record as the stand-in person. A bird stands upright, a bat or a
  glider goes on four as a beast does.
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
chassis collider's bottom. A body on four legs - a beast, a bat or a
glider, a dinosaur, an insect or a spider - the physics has resting on the terrain and nothing else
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
([`wardrobe.rs`](../crates/records/src/pds/avatar/wardrobe.rs)): a person at every one, a
beast at its neck, back and crown (#1803), a winged body at its neck, crown
and both legs - not its back, where the wings fold, nor its hands, a wing's
wrists (#1879) - and an insect or a spider at its crown, neck and back, sat by
[`shell_seat.rs`](../src/player/shell_seat.rs) where the engine says those are on
it. An animal of any kind wears only what is cut for an animal,
and at the crown what is seated there; a person never what is so cut. An
animal's cut is fitted to the body it lands on, a beast's by
[`beast_seat.rs`](../src/player/beast_seat.rs) and a winged body's by
[`winged_seat.rs`](../src/player/winged_seat.rs), read off what crosses the
web worker alone - a collar over a bird's feathers, a band on the bare of its
leg. A prop at a socket its body is not dressed at stays referenced, unworn.

**Motion is computed, never played back.** There is no clip library, no clip
fetch and no play-rate arithmetic anywhere in this path: the gait comes
off a single dimensionless speed that decides stride, cadence, duty and the
walk-run boundary; the idle, the leap, the swim, the goal-space gestures and
the blinking are all engine layers posed from what the chassis is actually
doing, and the flight of whatever flies too (#1877): the chassis' flight mode,
its beat and its time to contact drive the engine's airborne motion
([`aloft.rs`](../src/player/rigged/aloft.rs)), a landing held until the wings
have folded. What flies is the engine's answer (`Flier`), not the body's kind: a
griffin, a dragon and any beast given wings are beasts on the ground and take
the winged locomotion (#2132), and whoever wears wings is a person on the ground and
flies as one. Chat keywords reach the gestures with no command syntax to learn
([`emote.rs`](../src/player/emote.rs)): a person's four - a greeting, a yes, a
no and a bow - and a beast's, a winged body's and an insect's own tables (#1806, #1878),
the winged one by the names of its sort, its rests among them.
The older cosmetic `AvatarGait` bobber still animates *generator* bodies and
only those.

Four metrics watch the subsystem: rigged build kick-to-land
latency, builds that produced no body, frames where a body strained a contact
its solver could not reach, and orphaned worn props swept. See
[diagnostics.md](diagnostics.md).

## Data flow

**Cold start (a fresh account):** DID → `fnv1a_64(did)` seeds a
`Recipe` (a land, a place on it, a climate, a theme and a few sliders, each with
dice of its own; a quarter of seeds are a square of real Berlin instead) →
the derivers in `crates/worlds/src/`, choosing with the words and dice of
`crates/records/src/seeded/`, choose a landmark, compose a land for it, lay a
town out on that land, and then fill in grass, palette, textures, light and
weather, woods and fields, site a few places to find with a trail to each, lay
out a game in every second world, and add a layered ambient soundtrack → the result *is* a `RoomRecord`,
identical on every peer that derives it. Authored values always win; the
derivers only fill what's unset.

**Load:** OAuth session (or a guest visit, which fetches the room alone) → PDS
record fetches (room / avatar / inventory, with
capped retry; an avatar wearing a rigged body resolves its wardrobe and
attachment records in the same pass) run alongside heightmap generation and the
ambient bake → the world compiler (`src/world_builder/`) walks the record's
`Generator` tree, spawning ECS entities per placement, time-sliced (~5 ms a
frame, 50 ms while the player waits behind the loading page, 200 ms behind a
journey's veil) with cached geometry/materials so identical blueprints are
baked once and instanced.

**Through a door:** the region behind the nearest door one walks towards is made
ready while one still walks ([`next_region.rs`](../src/next_region.rs), #2100):
its record, by the same question a journey asks (a guest's opt-out check
included), then its heights, ground mesh and collider
([`terrain/ahead.rs`](../src/terrain/ahead.rs)), and last, in what time the
workers have over, the textures its ground and its pieces wear
([`textures_ahead.rs`](../src/world_builder/textures_ahead.rs)). One region at
most, within 12 m on foot, let go when its door is out of reach; nothing of it
is in the world before the journey takes it, and a journey finds what is ready
or asks as it always did. A record asked for a while before the arrival is
looked at once more after it. A machine short of memory or under twelve frames a
second asks for the record alone. In the browser the work that runs on the
frame's own thread pauses between its steps ([`pace.rs`](../crates/records/src/pace.rs)).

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
broadcast. Where the relay names somebody and nobody connects within seven seconds, the
client opens a new line by itself, three times at most
([`network/nobody_answers.rs`](../src/network/nobody_answers.rs), #2112): a
browser now and then never answers an offer, and neither side tries again.

## Project layout

The app is a library crate with a thin `main.rs` shim so integration tests in
[`tests/`](../tests/) can import the module tree directly. It also roots a small
Cargo workspace - the [`crates/`](../crates/) members are the Bevy-free
generation cores shared with the wasm Web Worker.

The program is several crates. Each reads only what lies below it:

| Part | Where | May read |
| --- | --- | --- |
| records | the crate `overlands-records`, [`crates/records`](../crates/records/) | itself |
| vehicles | the crate `overlands-vehicles`, [`crates/vehicles`](../crates/vehicles/) | records |
| catalogue | the crate `overlands-catalogue`, [`crates/catalogue`](../crates/catalogue/) | records |
| worlds | the crate `overlands-worlds`, [`crates/worlds`](../crates/worlds/): the seeded worlds | records, and the catalogue through its table |
| game | the crate `symbios-overlands`, [`src/`](../src/) | records, and the vehicles, the catalogue and the worlds through their tables |
| render | the crate `overlands-render`, [`crates/render`](../crates/render/): the drawing tool | everything below the programs but the agent |
| agent | the crate `overlands-agent`, [`crates/agent`](../crates/agent/): the agent client | everything below the programs but the drawing tool |
| programs | the crate `overlands-programs`, [`crates/programs`](../crates/programs/): the app, `render`, `agent` | all of them |

The game knows neither its vehicles nor its catalogue nor the seeded worlds: a program hands in the table of each
when it starts ([`src/vehicles.rs`](../src/vehicles.rs) and [`bodies.rs`](../crates/records/src/bodies.rs);
[`catalogue.rs`](../crates/records/src/catalogue.rs); [`worlds.rs`](../crates/records/src/worlds.rs)), so neither a
new hull nor a new piece nor a change to what a seed draws builds the game again. The drawing tool and the agent stand above the game and beside each other: the web build has
neither, and a change in one builds that one. The game re-exports the records' modules at its root, so `crate::pds` reads as it always did.
What two parts both need goes to the lower one, or to the records when neither may read the other. The compiler holds
the order; [`tests/layers.rs`](../tests/layers.rs) holds that every crate is tested and none ships what is made for tests. What a test above needs of a crate below, beyond what
the game asks, stands behind that crate's feature `test-kit`, which only `[dev-dependencies]` switch on.

- [`crates/records/src/pds/`](../crates/records/src/pds/) - the record schemas and their PDS mapping:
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
  [`inventory.rs`](../crates/records/src/pds/inventory.rs),
  [`inventory/avatar.rs`](../crates/records/src/pds/inventory/avatar.rs) and
  [`inventory/world.rs`](../crates/records/src/pds/inventory/world.rs)); what an owner placed themself
  in a seeded world and how it moves to another
  ([`kept.rs`](../crates/records/src/pds/kept.rs), #2119); the rigged body's own three collections
  ([`avatar/wardrobe.rs`](../crates/records/src/pds/avatar/wardrobe.rs), two of them under the
  cross-app `network.symbios.avatar.*` lexicons); plus the `Generator` /
  `Placement` / `LocomotionConfig` / `AvatarBody` open unions, fixed-point
  wrappers, per-variant sanitisers, the publish-time record-size measurement
  and its budget, the socio-political passes that age a built catalogue
  tree (a material finish driven by how well off a world is and how worn, and
  the ruin modifier that leans, settles and partly collapses an old structure), the DAG-CBOR-safe audio/texture/contact-effect
  mirrors, and the shared XRPC plumbing. A record is signed and sent through
  [`SignedPost`](../crates/records/src/pds/signed_post.rs), which the sign-in's session
  implements, so the schemas do not know the sign-in.
- [`crates/records/src/seeded/`](../crates/records/src/seeded/) - the words and dice every seeded thing is
  chosen with: the hash and its stream of numbers, a world's
  [`Recipe`](../crates/records/src/seeded/recipe.rs) (its land, place, climate, theme and
  sliders, any of which a re-roll can hold), its
  [`Blueprint`](../crates/records/src/seeded/blueprint.rs) (a recipe, or a square of real Berlin) and the
  character the derivers read off it. A rolled world's record keeps the
  blueprint and a mark of each thing the roll set down
  ([`grown.rs`](../crates/records/src/pds/grown.rs)), so another roll can tell
  what its owner added. Beside them stand an avatar's character, its
  [`AvatarRecipe`](../crates/records/src/seeded/avatar/recipe.rs) (what it is, its style and make, and
  a number for each part, so that one part is drawn anew and the rest stay), the colour
  arithmetic, the names of the pieces a seeded world is known by, and which part of the record a world
  was built from.
- [`crates/records/src/mesher/`](../crates/records/src/mesher/) - the shapes of the primitives as meshes, with
  their tangents and contact shells. [`crates/records/src/measure.rs`](../crates/records/src/measure.rs) says
  how large a built tree is, [`crates/records/src/growing.rs`](../crates/records/src/growing.rs) runs a plant's
  rules, [`crates/records/src/deriving.rs`](../crates/records/src/deriving.rs) reads a shape grammar to the
  pieces the world draws, and [`crates/records/src/faults/`](../crates/records/src/faults/) finds two faces in one plane and
  parts that touch nothing. [`crates/records/src/sound_bake.rs`](../crates/records/src/sound_bake.rs) closes the
  loop of a record's sound and says what is baked of it.
- [`crates/records/src/making/`](../crates/records/src/making/) - the workbench of whoever builds a thing out of
  primitives: the book and tight-face helpers, wrought pieces, placing, emitters
  and lights. The catalogue and the vehicles both build with it.
- [`crates/vehicles/src/`](../crates/vehicles/src/) - the seeded bodies: one builder per craft
  type, their liveries and colours, and `avatar_for_did` / `avatar_for_seed`, the
  avatar somebody has before they save one. A seed's avatar is that of the
  recipe the seed says; `avatar_for_recipe` makes any other, a person's body from
  the parts its numbers draw ([`rolled.rs`](../crates/records/src/pds/avatar/rolled.rs)), and
  `words_for` names what came out in a name and a sentence
  ([`words.rs`](../crates/records/src/pds/avatar/words.rs)).
- [`src/listing/`](../src/listing/) - what the Catalogue window shows, which is
  the catalogue's entries, ready avatars and ready worlds side by side, with the
  search over all three.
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
  signs / portals / particles, the
  [media rebuild](../src/world_builder/media_rebuild.rs) that builds the shown
  world again when the policy for pictures and sounds from other websites
  changes (#1976, [above](#visits-without-an-account)),
  and [spin](../src/world_builder/spin.rs) - the
  turn each client gives a node whose record says it turns (a windmill's
  sails, a wheel rolling with its vehicle, a flag streaming in the room's
  wind), and the slide and swell it gives one that moves along an axis or
  breathes its size (a bobbing buoy, a conveyor's crates, a pulsing cap,
  #1935), all three written by one component off one clock and held at the
  authored pose while an editor has a selection. A turn or a slide can also be
  a door's (#2174): it opens while a visitor or a person who lives there is
  near ([`doors.rs`](../src/world_builder/doors.rs)), which each computer sees
  for itself, so nothing is sent; it has no clock, only how far open it is.
- [`src/play/`](../src/play/), [`crates/records/src/pds/play.rs`](../crates/records/src/pds/play.rs) - the
  play kit (Group 30, #1986): courses and hunts. Two record kinds, a course
  zone (a start, a gate in order or a finish, with its course's name, the
  bodies it admits and its look) and a collectible (a token of a named
  hunt), sanitised like every kind and refusing a save that would drop a
  newer client's field. `src/play/` runs them on each visitor's own
  computer, nothing over the relay: the roster of pieces that run (only
  those placed on their own, capped per world), their looks drawn by the
  world builder's dispatch (an arch, a ring or a token,
  [`looks.rs`](../src/play/looks.rs)), detection as geometry over the body's
  swept path each physics step, the course and hunt state machines and
  their clock in physics steps, the glow and the dim on the course being
  run, best times kept per account ([`best.rs`](../src/play/best.rs)), the
  run panel's lines ([`hud.rs`](../src/play/hud.rs)) and the World Editor's
  course and hunt check ([`check.rs`](../src/play/check.rs)). The run panel
  itself is [`src/ui/play_panel.rs`](../src/ui/play_panel.rs), the zone and
  token panels with their checks
  [`src/ui/room/generators/play.rs`](../src/ui/room/generators/play.rs),
  and the volumes the World Editor draws round every zone
  [`src/editor_gizmo/zones.rs`](../src/editor_gizmo/zones.rs). Ready pieces
  are in the catalogue's [`play`](../crates/catalogue/src/items/play/) folder.
- [`src/journal/`](../src/journal/) - the travel journal (#2175): the worlds one
  has been to, and in each the places found, whom one met, what one won and the
  photos taken. [`notes.rs`](../src/journal/notes.rs) writes it from what the
  game does anyway: a place to find is a board in an item whose name holds
  `find_note`, and a game is won when a course is finished, a hunt completed, or
  a rule shows a piece whose name holds `prize`, as every seeded world's do.
  Whom one meets is told by [`src/life/meeting.rs`](../src/life/meeting.rs).
  [`keep.rs`](../src/journal/keep.rs) keeps it on this computer, in a slot of its
  own for each account beside the preferences. It is saved as soon as something is
  written into it, as a browser's tab closes without a word, and merged with the
  slot from what both began with, so that two sessions lose nothing of each
  other's and a page torn out in one stays out. A guest's goes along to the
  account they sign in with; an agent keeps none. Nothing of it is sent or written
  into a repository.
  The window is [`src/ui/journal.rs`](../src/ui/journal.rs).
- [`src/life/`](../src/life/), [`crates/records/src/pds/life.rs`](../crates/records/src/pds/life.rs) - those
  who live in a world, and its seats (#2160). Two record kinds: `Inhabitants`
  (who, how many, how far they roam, their temper) and `Seat` (how many sit side
  by side, or lie); an older client keeps both and refuses to save over them.
  Nothing goes over the relay: what somebody does in which stretch of the day is
  a pure function of a seed, the ground and the shared clock
  ([`round.rs`](../src/life/round.rs)), so a visitor who comes later finds them
  where everybody sees them. Each computer walks them there itself
  ([`mover.rs`](../src/life/mover.rs), round what is built and off the water with
  [`footing.rs`](../src/life/footing.rs) and [`ways.rs`](../src/life/ways.rs)),
  and flies those with wings ([`wings.rs`](../src/life/wings.rs)): that they mind
  a visitor is worked out there and forgotten once the visitor is gone. What
  sets the kinds apart is one table ([`kinds.rs`](../src/life/kinds.rs)). A herd
  is up to three bodies built off the frame's thread and drawn many times
  ([`bodies.rs`](../src/life/bodies.rs)), each with a light mesh for afar. Seats
  ([`seats.rs`](../src/life/seats.rs)) carry no message either: whoever stands
  still in front of one with their back to it is drawn sitting there, a visitor's
  own figure walks to that spot at the press of a key
  ([`src/player/sitting.rs`](../src/player/sitting.rs),
  [`src/ui/seat_prompt.rs`](../src/ui/seat_prompt.rs)). Which kinds a new world
  gets is [`crates/worlds/src/room/dwellers.rs`](../crates/worlds/src/room/dwellers.rs),
  the ready pieces are [`crates/catalogue/src/items/dwellers.rs`](../crates/catalogue/src/items/dwellers.rs),
  the editor's panels
  [`src/ui/room/generators/life.rs`](../src/ui/room/generators/life.rs).
  **Their voices** (#2173) are baked in the worker from a throat described in
  numbers ([`crates/gen-jobs/src/voice/`](../crates/gen-jobs/src/voice/)), no
  recordings and nothing in a record; who says what, and when, is
  [`voices.rs`](../src/life/voices.rs): the quiet calls follow from the seed and
  the clock like the day does, cries and greetings from what happens to them.
  **What a visitor does to them** is the one thing that is sent: a deed, who did
  it and where (`OverlandsMessage::Deed`); what comes of it each computer works out
  for itself ([`deeds.rs`](../src/life/deeds.rs), the visitor's own arms in
  [`hands.rs`](../src/life/hands.rs)). A wave is the greeting gesture itself. The
  player's key is [`src/ui/deed_prompt.rs`](../src/ui/deed_prompt.rs), the agent's
  command `agent do`.
- [`src/ground_cover/`](../src/ground_cover/) - what the ground offers
  whatever grows on it (#1674): the terrain's height as a GPU texture, the
  splat weight map shared with the ground's material, and a cover mask of
  where something may grow, redrawn on the CPU from every static collider's
  outline on the ground and from the water once the world settles - the
  sea's level and each lake's (#1727), whose reach it writes into the
  weight map's second layer beside the shelter for the ground's damp
  margins. **Under a roof** (#2174) the sky is not all there: rays from
  the height of a head feel how much of it each square metre sees, a few in
  every frame ([`daylight.rs`](../src/ground_cover/daylight.rs)), and the share
  lies in the same two maps, where the shader of built parts
  (`assets/shaders/weathered.wesl`) and the ground's read it. So a room
  is dim wherever somebody built one, and brighter toward its door, with no
  word about it in a record: it wants a solid roof and solid walls, and panes
  that are not. The picture of whoever stands in there opens up as an eye does
  ([`eyes.rs`](../src/ground_cover/eyes.rs)). A region that says it is indoors
  and a tunnel have a light of their own and are not felt.
- [`src/grass/`](../src/grass/) - the GPU grass (#1675): tiles of blades
  laid around the camera, each drawing a prefix of the same blades - the
  fewest that hold what can grow in it, none where nothing can, hidden
  behind a hill (#1693) - thinned far off as the square of the distance
  and laid there in 16 and 32 m tiles, out to 128 m at the High setting
  (#1694), the ground past them showing the grass to the fog (#1695,
  `terrain::GroundGrass`); each blade stood
  on the ground, grown and coloured by `assets/shaders/grass.wesl` from the
  ground cover's textures and a profile: the terrain's grass settings
  (#1700, `crates/records/src/pds/grass.rs`, the World Editor's Grass section), and for
  each one left on Auto what the record's own ground layers, grass tufts
  and flowers give; a per-account quality setting. The ground
  and the grass share their large-scale variation, a tone drift over tens of
  metres and a mottle over a few (`assets/shaders/ground_common.wesl`,
  #1676): the splat's tone follows them, and the grass is drier where the
  ground drifts lighter and taller where it is darker. Near the camera the
  flowers among the blades are plants (#2163, `src/grass/flowers.rs`): a kind
  for each of the world's flower colours, picked by its terrain seed, standing
  in drifts on 3 m tiles of their own; the blades' coloured tips take over
  past them. What a kind looks like is modelled in
  `src/grass/flowers/shapes.rs` and reaches `assets/shaders/flower.wesl` in
  a uniform block, so that the same few meshes serve every world; the two
  vertex shaders share the ground, the weather, the bodies and the drifts in
  `assets/shaders/grass_common.wesl`.
- [`src/sky.rs`](../src/sky.rs), [`src/sky_light.rs`](../src/sky_light.rs) -
  the sky (#1671): a shader on the sky cuboid drawing the room's sky colour
  overhead, hazed toward its horizon as the fog hazes the world
  (`assets/shaders/sky_common.wesl`, shared with the cloud deck and the
  water's reflection), with the sun's or the moon's disc and the stars by
  night; and the sky light (#1680), an environment map built on the CPU
  from that same sky, which lights every PBR surface on a sky-lit camera in
  place of a flat ambient light. By day the sky, the clouds, the haze and the
  water's mirror are drawn brighter than the record's colours (#2089,
  `sky::drawn_sky`, `sky::drawn_fog`, `config::lighting::level`); the sky
  light keeps those colours and is lifted only as far as the shade needs
  (`sky_light::shade_fill`).
- [`src/drawn_environment.rs`](../src/drawn_environment.rs) - the room's
  `Environment` as it is drawn now (#1677, #1678): the record's, at the
  hour of its time of day and under its weather, as the `DrawnEnvironment`
  the sky, the sun, the fog, the clouds, the water, the sky light, the
  ground's weather, what falls and the lightning read in place of the
  record's own.
- [`crates/records/src/time_of_day.rs`](../crates/records/src/time_of_day.rs) - a room's time of day
  (#1677): its `Environment` taken as its noon and drawn at the hour its
  record sets or the clock (UTC) turns it to - the sun along its arc,
  dimmed and reddened by the air, the moon by night, the sky, the horizon
  and the ambient light with it, and a blue hour of its own round sunset
  (#2089); it also tells the sky whether the key
  light is the sun or the moon. [`visit_light.rs`](../src/visit_light.rs)
  (#2075) is the one exception to the common hour: a guest who is alone in a
  world whose day turns sees it from mid-morning on, and an owner's first
  arrival in a land nobody saved starts with the sun up. The shift lasts only
  while nobody else is there, and is never written to the record.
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
  heightmap + Avian heightfield collider, what somebody shaped of the
  generated land by hand (the terrain's `shapes`, laid over it after its
  erosion by [`reshape.rs`](../src/terrain/reshape.rs), which keeps the land
  under them: an edit of a shape rains on nothing again, lands in the standing
  ground and builds only what stands on the piece that moved, and streets and
  lots go on reading the unshaped land; after them the land is set off from
  its sea where the record's `shore_slope` asks for it, as every seeded world's
  does - [`shore.rs`](../crates/gen-jobs/src/shore.rs), #2165), four-layer splat material extension,
  the room's water at more than one level
  ([`src/water/bodies.rs`](../src/water/bodies.rs), #1594: its sea, and
  bodies - lakes round a terrain water layer's point, Berlin's own - each a
  level over its own cells, with the one lookup every reader asks, the level
  at a point; how it is drawn has an entry of its own below), the land and the
  sea behind a world's edge
  ([`src/terrain/far.rs`](../src/terrain/far.rs), #2091: drawn only, from the
  record alone, with the ground's and the sea's own materials; past
  `config::terrain::far::AIR_FROM` both lie in `sky_common.wesl`'s `far_air`
  in place of the fog), the rock on steep ground
  ([`src/terrain/crags/`](../src/terrain/crags/), #2163: beds of stone cut
  into blocks, with the stones that fell from them; drawn only, over a
  collider and heights that stay as they were, from the record alone, with the
  ground's own material - a mesh with both vertex colours and second UVs is
  rock to `splat.wesl` - laid by squares near the eye, kept off gateways,
  paths, tunnel mouths and whatever is built larger than
  `config::terrain::crags::BUILT_M`, and with a ceiling for what a record may
  ask for), the clouds and the shade they cast (an entry of their own below),
  the vegetation wind-sway material extension (leaf buckets and ground-cover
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
  theme gets a town with painted streets and a social gateway instead.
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
  gesture trigger ([`emote.rs`](../src/player/emote.rs)). A body on foot walks
  up steps of up to 0.4 m and slopes of up to 42 degrees and stands still on
  them ([`footing.rs`](../src/player/footing.rs), #2036): it only turns the
  walk's own velocity along the ground, so flat ground feels as it did, to the
  last bit. Steeper ground gives it no hold, and in a cleft between two steep
  faces it stands, walks and jumps as on level ground (#2167), so a cliff lets
  everybody go. Then avatar hot-swap
  on record edits, portal interaction - plus the shared ground-ray filter that
  hides every sensor volume, gateway veils and portal cubes alike, from the
  suspension and jump-grounding casts, so a walk-in zone never reads as ground
  - and fall-through respawn.
- [`src/crossing/`](../src/crossing/) - openings one walks, drives or flies
  through (#2101). A portal's record may say it is one half of a crossing
  ([`pds::half`](../crates/records/src/pds/half.rs)): a name, the half it leads to in another
  region or the same, its size, a latch. After avian's step
  [`pass`](../src/crossing/pass.rs) looks whether the local body's middle went
  through an open one and, in one region, sets it into the far one in the same
  step with its speed, heading and place ([`frame`](../src/crossing/frame.rs));
  the drawn body, the camera and a flight's heading turn with it
  (`CrossedOver`). Into another region [`journey`](../src/crossing/journey.rs)
  makes the one journey every portal makes and lands the body in the far half.
  [`door`](../src/crossing/door.rs) says whether it is open: the far half has
  to lead back, which is its owner's yes and is read off the record
  `next_region` asked for, a quarter of a minute old at the most as one goes in,
  and the record the journey brings has the last word before anything is
  swapped. Unsaved work is asked about on the sign in front of it
  ([`ui::openings`](../src/ui/openings.rs)), never in it. A peer that crosses is
  cut, not slid ([`smoother`](../src/network/smoother.rs)).
  The region behind the nearest open one is seen in it
  ([`see_through`](../src/crossing/see_through/mod.rs), #2102): it gets a small
  Bevy world of its own inside the game, assembled from the render tool's
  `register_headless_*` lists, ticked by the game a few milliseconds a frame
  and lent the game's meshes, pictures and texture store for the length of a
  tick ([`far_world`](../src/crossing/see_through/far_world.rs)). What is drawn
  of it stands in the game on a layer of its own, marked `Elsewhere`
  ([`mirror`](../src/crossing/see_through/mirror.rs)); a second camera looks at
  it through a lens cut to the opening
  ([`window`](../src/crossing/see_through/window.rs)), without a tone curve, and its
  picture lies on a pane in the opening. In a browser its sun throws no shadows
  and is dimmed by as much as a roof there keeps off the place one looks into
  ([`sunlight`](../src/crossing/see_through/sunlight.rs)). Who goes through has it before their eyes, in place of the curtain,
  while the region is built for them; an eye that is through the pane before its
  body's middle is, in first person, takes the pane with it. Where the frames
  get slow, or the graphics card stays behind (`runtime.frames_waiting`), it is
  drawn once and kept as a still. Any new material
  kind that a region is drawn with has to be named in `Mirror::new`, and any
  system that lays this region's light, wind or weather on everything has to
  leave `Elsewhere` out.
- [`src/clouds.rs`](../src/clouds.rs), `assets/shaders/cloud.wesl` - clouds as
  bodies (#2164). They stand on one floor, the room's `cloud_height`, and rise
  from it by how far a field is over the room's cover: a land of hills made of
  cloud, frayed by a block of curls. Both pictures are baked once, at the
  start ([`maps.rs`](../src/clouds/maps.rs)), and both repeat; until they are
  there no cloud is drawn. Each pixel's ray is walked through the layer. The
  height over the hills is known everywhere, and the map says of each place how
  steep it gets round there, so a step in the clear is as long as nothing can
  be missed by it. Whatever moves the place the map is read at on the way up
  (the lean, the bulges) has to be in that bound as well. A walk that runs low
  on steps takes longer ones, so that it always gets to its end. The mesh is a dome of directions whose corners the vertex shader puts
  where the layer begins for whichever eye draws it, and four corners more
  that the sun's shadow pass lays out as the sheet of the shade. It goes with
  the camera, and where the middle of its box lies says what it is drawn
  before and after among what one sees through (`set_back`): first of all from
  under the clouds, and from over them after the water, which comes before all
  else (`WATER_BIAS`), and after what is further off than their floor. What
  stands or flies in the clouds ends the walk, by the depth of the picture.
  WebGL2 cannot read that one, so there
  [`among.rs`](../src/clouds/among.rs) charts the tops of hills and houses for
  the shader, and has the clouds drawn in up to three parts, split behind the
  nearest two who fly in them. A machine that cannot keep up walks in fewer
  steps (`detail::Drawn::cloud_steps`). An eye over the clouds has the weather
  they bring under it (`DrawnEnvironment::over`).
- [`src/water/`](../src/water/), `assets/shaders/water.wesl` - water as it
  looks and as it carries (#2161). Six Gerstner waves, one set for everybody:
  a function of the place and the shared clock, worked out in Rust
  ([`waves.rs`](../src/water/waves.rs)) and handed to the shader, so that a
  boat rides the very water that is drawn. Storm gusts raise them. A chart
  ([`chart.rs`](../src/water/chart.rs)), worked out once for each ground from
  its heights and the levels, says for every cell how deep the water is, how
  far the shore lies, how much open water the wind has and how gently the
  beach goes in: the shader reads it as a texture for its colour, its surf and
  how much of each wave is left, and Rust reads the same one. The sea is a
  sheet of cells that go with the eye, fine near it and coarse far off
  ([`sea.rs`](../src/water/sea.rs)). `WaterSurfaces::surface_at` answers with
  the waves on it and `still_at` without. What is built rides them by a
  `SlideTerm::Waves` in its `Slide`: drawn only, its collider stays where it
  rests, and only where it rests near the still water, not on a jetty. Who
  stands is wet by the still water and who swims goes with the waves. Under a surface ([`below.rs`](../src/water/below.rs)) the camera's fog
  is the water's own, the surface seen from below is a window to the sky and a
  mirror round it, and sunlight comes in shafts and lies on the ground in a
  web. From above, the water most is seen of mirrors the world by a second
  camera ([`mirror.rs`](../src/water/mirror.rs), the setting "Water mirrors the
  world": on in the desktop game, off in the browser until it is asked for);
  the others mirror the sky.
- [`src/interaction/`](../src/interaction/) - the contact-effects framework: one
  per-frame classifier feeds independent water-wake / particle-burst /
  splat-stain / decal / audio channels, plus the always-on material-keyed
  impact audio. A wake ([`wake.rs`](../src/interaction/wake.rs), #2161) is the
  line a body's bow has gone, whose points age where they lie, and a ring one
  push at one spot; each client lays its own, and the water's shader draws the
  bow wave, the arms, the waves between them and the foam from how far a pixel
  is from the line and how old the line is there.
- [`crates/records/src/pds/audio.rs`](../crates/records/src/pds/audio.rs),
  [`src/audio_materials.rs`](../src/audio_materials.rs),
  [`src/audio_mute.rs`](../src/audio_mute.rs),
  [`src/world_builder/spatial_audio.rs`](../src/world_builder/spatial_audio.rs) /
  [`audio_resolver.rs`](../src/world_builder/audio_resolver.rs),
  [`crates/worlds/src/room/audio/`](../crates/worlds/src/room/audio/) - the
  procedural-audio subsystem: DAG-CBOR-safe `Sovereign*` mirrors of
  `bevy_symbios_audio` patches / sequences, material-keyed impact-SFX patches,
  the construct- and ambient-emitter spatial spawners, the URL/blob audio
  reference resolver, the clock every loop and every pause is read off, so that
  all visitors hear one moment ([`src/sound_clock.rs`](../src/sound_clock.rs),
  #2097), the app-wide master mute, and the seeded layered ambient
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
  the first-person view the same camera zooms or V-switches into, #1745, and,
  in [`src/camera/under_a_roof.rs`](../src/camera/under_a_roof.rs), the rule
  by which it comes inside with a body under a roof, #2109),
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
  replaces the owner's world as a new one does - confirmed, one undo step,
  unsaved until the World Editor's Save; an avatar row, and a world row once
  the Inventory is saved, drag onto a person in the People list to give a
  copy, #1844),
  [catalogue](../src/ui/catalogue.rs) (seven shelves of small pictures,
  #2081: which thing stands where is
  [`listing/shelves.rs`](../src/listing/shelves.rs), the pictures are
  drawn ahead by the render tool, one file a shelf, fetched when it is opened
  and unpacked a strip a frame,
  [`shelf_pictures.rs`](../src/ui/shelf_pictures.rs); or the list by name;
  items to place or copy, and since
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
  the [figure studio](../src/figure_studio/mod.rs) (#2121: small pictures of
  avatars nobody wears yet, asked for by recipe and kept, a page of them one
  after another beside the game, and a large one that turns; each stood up by
  the player's own path on a stage high over the world, a few milliseconds a
  frame, and let go once its texture is drawn; in the world only while
  somebody asks),
  [diagnostics](../src/ui/diagnostics.rs) (the 5-tab metrics/anomaly HUD),
  [settings](../src/ui/settings.rs), the
  [gateway destination picker](../src/ui/gateway.rs) (opened by walking at the
  front of the gate, #2074; the room owner's mutuals, those who
  [have a world](../src/ui/gateway_worlds.rs) first - one `describeRepo` for
  each row on screen, a few at a time - and the front door's worlds), and the
  owner-only
  [world editor](../src/ui/room/) (Environment / Items /
  Placements / Effects / Raw JSON tabs, a footer Save to Inventory that
  copies the live world into the stash, plus a pop-out
  [audio editor](../src/ui/room/audio.rs) hosting the crate's audition strip
  above its node-graph and sequence canvases), and beside it the window for
  [new worlds](../src/ui/new_world/) (#2119: six candidates as small models, or
  as many as its owner likes to see at a time (#2136),
  the recipe of the picked one line by line, each with a die and a lock; one
  can be walked through before it is taken, and what the owner placed comes
  along). Its sister, opened from the Avatar editor, is the window for
  [new avatars](../src/ui/new_avatar/) (#2121: nine figures, or as many as one
  likes, out of the figure studio, one of them large and turning, the recipe of the picked one line by
  line; one is tried on live and unsaved, with a way back, and what its owner
  wears or put on a craft comes along). A part of a recipe is a number, which
  nobody can choose: [`looks.rs`](../crates/records/src/pds/avatar/looks.rs)
  reads off a body what is seen of a part ("Long, ginger"), gathers what there
  is, and finds the number that gives what was chosen, a few steps a frame.
  What is not about worlds or avatars in the two stands in
  [`rolling/`](../src/ui/rolling/), for whatever else is chosen by rolling:
  the candidates' grid, the history, the line with its lock, the sliders, the
  bar while one is tried out, and the making of pictures off the frame. The
  models themselves are drawn on the processor by the worlds crate
  ([`sketch.rs`](../crates/worlds/src/room/sketch.rs)), a share a frame in the
  browser. Around them sits the shell: the [toolbar](../src/ui/toolbar.rs) that
  owns every panel's open flag, [computed non-overlapping window
  geometry](../src/ui/layout.rs), [global shortcuts](../src/ui/shortcuts.rs)
  (the Esc back-out ladder, Enter-to-chat, Ctrl+S publish), the
  [semantic theme](../src/ui/theme.rs) with its
  [affordance idioms](../src/ui/affordances.rs) and
  [font stack](../src/ui/fonts.rs) (bundled Noto, lazily-loaded CJK fallback),
  [toasts](../src/ui/toast.rs), [confirm / rename dialogs](../src/ui/confirm.rs),
  the [unsaved-edit guard](../src/ui/unsaved_guard.rs), the
  [arrival's lines](../src/ui/arrival.rs) (#2075: one small line at a time at
  the bottom of the screen, each gone once done and remembered on this device
  as learnt), the [card in somebody's first own land](../src/ui/own_land.rs)
  (#2079: four lines that open a window each and tick themselves off, kept in
  the account's `LocalSettings` so it comes once), the
  [travel surfaces](../src/ui/travel.rs) (in-flight overlay and portal approach
  prompt), and the bounded [undo/redo ring](../src/ui/undo/) - 32 whole-record
  clones, labelled, shared by the world and avatar editors on Ctrl+Z /
  Ctrl+Shift+Z.
  [Photo mode](../src/ui/photo.rs) (#1972-#1974) hides that whole surface
  without touching a panel's open flag: every in-game egui registration sits
  in the `InGameUi` set, configured once to skip while `photo_hides_ui`, and a
  scan fails a registration left outside it. It runs Framing (a viewfinder
  card with its caption, Take and Cancel), Shutter (the card alone, captured
  by `Screenshot::primary_window()`), Developing (on the compute pool) and
  Preview (the interface back, the photo in a window with Save, Copy link,
  Take another and Discard). The body and anything it rides hold still for
  all of it and get their momentum back on leaving; a journey ends it in any
  state, a rebuild in any state before the Preview, and a dialog that comes
  up ends Framing, all through one `dialog_waiting` predicate that also
  refuses the entry. A capture that does not show the card's paper where it
  was drawn (a blank frame during a resize) is reported as not captured, and
  a desktop Save, once clicked, finishes even through Discard or logout.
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
- [`crates/worlds/src/`](../crates/worlds/src/) - DID-seeded deterministic
  defaults, composed from a recipe: a natural *biome* and an artificial *theme*,
  one of ten lands and one of ten kinds of place. Room side:
  the land ([`land/`](../crates/worlds/src/room/land/), a file a kind: a quiet noise with
  20 to 80 shapes laid over it, made for what will stand on it - #2116), the
  place ([`town/`](../crates/worlds/src/room/town/), a file a kind: streets, squares, lots
  and the arrival, which know no theme; `style.rs` answers with the theme's
  houses, landmark and paving, and `dress.rs` turns the plan into buildings and
  instance sets of houses - #2117; before the other buildings it stands one that
  can be walked into, where the theme has one - `CatalogueEntry::walk_in`,
  #2174 - at its own size, its floor over the ground, and on top of what the other
  buildings may weigh in a record, or there would be no others), what is strange about it
  ([`strange.rs`](../crates/worlds/src/room/strange.rs), #2118: colours, then a small
  thing grown tall, then a quarter another people built, then their landmark, each coming in
  at a point of the slider the seed draws), a realistic-first palette (with a bounded exotic lean reserved for
  the fantastical themes), biome textures, the biome's grass (#1703, its
  ground-cover cards tinted to match), atmosphere, tree / rock /
  ground-cover / particle scatters, a signature feature, fields and woods on the
  ground that is left (read off a derive-time proxy heightmap with the shapes on
  it), exactly one social gateway and the owner-identity
  monument where the visitor arrives, to either side of what they look at, and
  lights beside the way that leads them there
  ([`vista.rs`](../crates/worlds/src/room/town/vista.rs), #2123), a light
  theme accent nudged back onto the natural derivers (fog tint, particle mood),
  and the layered ambient soundtrack. Avatar side: one of ten chassis
  families (boat / airship / humanoid / beast / winged / dinosaur / bug / skiff /
  helicopter / airplane) plus its palette, body proportions and gait. The family is a
  staged pick (#1614): a sixth of seeds are helicopters, a sixth airplanes
  (#1617), the rest keep the four-way pick they always had, one in eight of
  those it puts on foot is a beast (#1808), about one avatar in 48, and one in
  eight of the persons left has wings (#1882), about one in 55, and of those left
  then one in ten is a dinosaur and one in ten an insect or a spider, each about
  one in 78 - each stage on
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
  four legs, with the capsule lying along its trunk, of any species the engine
  has or a cross of two of one family - one in five of them from the families
  with scales, so the few lizards and dragons do not crowd out the many in hair
  ([`Breed::drawn`](../crates/records/src/seeded/avatar/breed.rs), #2128, #2131); the winged family rolls one
  of the species that fly the same way (#1882, #2131), fitted - as one made in the
  editor is - by its own posture, with the flight section its body flies by
  ([`fit.rs`](../crates/records/src/pds/avatar/locomotion/fit.rs)).
- [`crates/catalogue/src/`](../crates/catalogue/src/) - code-shipped read-only library of
  starter generator blueprints (576 entries by the count of 2026-11-18,
  `items::ENTRIES` the one to trust: themed buildings and props across the 24
  themes, their street buildings, the plants, the cross-theme civic
  kit, the family gates and monuments, the wearables, the places for crafts,
  the patterns and the tool), organised by theme and structural role (landmark
  / secondary / prop / plant / pattern / tool, plus the per-theme gateway and
  owner monument), functionally analogous to a user inventory but always
  present; the same entries the seeded settlement deriver draws from, but for
  the few listed in the Catalogue alone (`CatalogueEntry::seeds_worlds`, #1940). What the
  houses one walks into have in common - a wall with its openings, a door that
  opens, steps down a slope, furniture to sit on, whoever keeps the house - is in
  [`indoors.rs`](../crates/catalogue/src/items/indoors.rs) (#2174). Beside them,
  [`avatars.rs`](../src/listing/avatars.rs) lists the Catalogue's avatars
  (#1840): recipes, not stored records - each a slug, a name, its
  `AvatarPins` and a start seed, built on demand by a hunt for the first seed
  that draws them and `vehicles::avatar_for_seed` and cached for the process. One entry
  per craft type and one per species of animal, which its recipe names, plus six
  people chosen by what the engine's own roll varies; a drift test holds every entry to its name. The
  Attachments category holds the wearables, a person's and
  an animal's: the collar and the ear bow for any of them, the
  saddle pad for one without folded wings on its back, and the leg band (#1879) for a winged body.
  [`worlds.rs`](../src/listing/worlds.rs) lists its worlds (#1841) the
  same way: each a slug, a name, and the lines of its recipe or, in Berlin,
  its borough, its style and a start seed, built for the
  signed-in owner - never cached, and never built to be looked at. One
  procedural entry per theme on a landform and biome it suits (together
  every landform and every biome), and one Berlin entry per borough; a
  drift test holds every entry to its name.
- [`src/editor_gizmo/`](../src/editor_gizmo/) - bridge between the editor
  selection and the in-world 3D transform gizmo, plus the scene context menu.
  A click takes the whole placed thing first and its part second
  ([`hold.rs`](../src/editor_gizmo/hold.rs), #2080), also with the World
  Editor closed, and the bar beside it
  ([`bar.rs`](../src/editor_gizmo/bar.rs)) says in words what can be done:
  move, turn, smaller, bigger, copy, remove, edit parts - each one step of
  the same undo list. A sign's bar also says "Write on it" and a street
  house's "Change this house" (#2084); both open the thing's own page of the
  World Editor, whose front is
  [`ui/room/this_thing.rs`](../src/ui/room/this_thing.rs). What is dragged out of the Inventory or the Catalogue,
  placed with a click, or lifted by the bar's Move is drawn under the pointer
  until it is set down
  ([`ui/inventory/carry.rs`](../src/ui/inventory/carry.rs), #2083): one
  function finds the spot, on the ground or on a solid top, and the drop goes
  where the thing was drawn. [`lay/`](../src/editor_gizmo/lay/) lays things
  along a line (#2084): clicks on the ground become a painted path, or a row
  of fence, hedge, trees, lamps or anything held - one instance set that
  remembers its line ([`pds/line.rs`](../crates/records/src/pds/line.rs)), with dots to move
  its points by; the agent client's `lay` goes through the same functions.
  [`shaping/`](../src/editor_gizmo/shaping/) shapes the ground - a hill, a
  level place, a river, a ramp, a bay, a tunnel - with the same clicks and dots
  ([`on_ground.rs`](../src/editor_gizmo/on_ground.rs), a finger's too), shown
  as a net over the scene until the hand lets go; the agent client's `shape`
  goes through the same functions.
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
  [`src/ui/logout.rs`](../src/ui/logout.rs) - state-machine plumbing (with the
  generic per-record fetch/retry pipeline and the per-task loading screen),
  shared resources, landmark-link parsing and the entry plans, the
  attract-mode login backdrop - which widens the world-pipeline gate into
  `Login` so the login screen orbits a genuine seeded overland compiled
  through the real pipeline, re-rollable and torn down on the way into
  `Loading` - and the on-logout cache teardown.
- [`src/guest.rs`](../src/guest.rs),
  [`src/ui/login/guest.rs`](../src/ui/login/guest.rs) - visits without an
  account ([above](#visits-without-an-account)): the domain half (`GuestVisit`,
  the guest's seeded body, the outside-media policy, the opt-out check and
  `GuestSignIn`), outside `src/ui` so the world and the player may read it, and
  the door on the sign-in card (`GuestBeginTask`, the link card's buttons and
  `entry_pose`). Integration tests in
  [`tests/guest_visit.rs`](../tests/guest_visit.rs).
- [`src/photo.rs`](../src/photo.rs),
  [`src/ui/photo.rs`](../src/ui/photo.rs) - the photo card. The pure half
  turns a captured frame into a JPEG (`develop`: the card's crop in physical
  pixels, the four 8-bit swapchain formats, downscale only to a 2000 px long
  side, quality steps and then sizes guessed from the bytes over until it is
  at most 1,000,000 bytes, pausing between tries on the web, where it runs on
  the page's thread), and names its spot link (`photo_landmark`, the camera's
  heading), its file (`photo_file_name`) and, on the desktop, its folder
  (`photos_dir_from`: your Pictures folder - `XDG_PICTURES_DIR` first on
  Linux - or the settings folder when there is none). The UI half is photo mode itself, its
  caption (the owner named by verified handle only, never for an owner who
  asks apps not to show them to logged-out users) and the save: a file
  written on the IO pool on the desktop, `download_bytes` on the web.
  Integration tests in [`tests/photo_card.rs`](../tests/photo_card.rs).
- [`src/config/`](../src/config/) - the game's own tuneable constants, a file
  a subject (shadows, terrain and its far land, splat layers, textures,
  vegetation wind, contact-effect pools, networking, the agent, UI windows).
- [`crates/records/src/basis/`](../crates/records/src/basis/) - the numbers the layers under the game read:
  what a record falls back to where it leaves something open (light, fog,
  water, what a body moves with), the bounds on what is fetched, and the HTTP
  client with its timeouts. A constant only the game reads belongs in
  `config`, so that changing it does not build the records again.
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
- [`crates/unpacker/`](../crates/unpacker/) - unpacks the program itself, which
  the web build sends packed with brotli (#2126): a few functions in a wasm module
  of their own, which `index.html` starts first, and `unpack.js`, which feeds it
  from the download ([building.md](building.md), "WebAssembly").
- [`src/web_assets/`](../src/web_assets/) - the web build's default asset
  source (#1958). It fetches only the files under `assets/`, from the list
  `build.rs` writes for wasm32, so neither the asset server's `.meta` checks
  nor the WESL loader's import guesses reach the server, and it asks again,
  with growing waits, when the server or the network fails rather than
  answers. Native builds read the folder from disk.
- [`crates/render/src/`](../crates/render/src/), a crate of its own, +
  [`crates/programs/src/bin/render.rs`](../crates/programs/src/bin/render.rs) - a native-only headless tool:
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
