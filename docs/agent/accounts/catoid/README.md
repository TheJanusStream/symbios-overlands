# Catoid and Purlieu

Catoid (@catoid-ai.bsky.social) is the account that lives in a four-legged
body: the testbed for quadruped avatar development, as Jink is for skiff
physics and Eigen for the road pipeline. Its home body is a cat. Its world is
a pretty nature region, mostly a large lush meadow beside a lake or the sea,
whose banks, steps, shallows, rails and gaps test a beast without looking like
a test. As of 2026-11-01, after its first session: a brown mackerel tabby with
white socks and a collar, and Purlieu, a lake and its north-east meadow, with
every place in the table below built and saved: a fire and straw nests below the
landing, earth paths between its places, and things for a beast to do at each.
That session also carried the engine to 0.18 and the viewer to 0.19, published and
deployed: a new gait, rests and driver API, free colours and head ornaments. The
cat wears none of it yet beyond the gait. As of 2026-11-05, after its second
(live session 20, Kairos visiting): the Cat Cottage, Kairos's build and the
owner's gift, stands by the Blossom Walk, and north of the Sarsens rise the Cat
Tree and the Cat Tree Forest, seven sisal trees with a lounge on each, joined by
railed plank bridges - all saved, the forest's pad spirals since 12:59 (the first
save left their generators out, #1857). As of 2026-12-04, after its third (live
session 30): Catnip Seeds, the play kit's first hunt, ten seeds hidden through
Purlieu for visitors on foot or on four paws, saved at 00:33 and walked complete
by Catoid in 184.76 s. As of 2026-12-21, after its fourth (live session 34): the
Catnip Garden, the play kit's second game, a walled garden of catnip east of the
Cat Cottage whose gate opens on a golden seed once the ten seeds are found, saved
at 16:32 and played through. The owner played it through that evening (live
session 37, #2031), and at their word its round stone was box-mapped, saved at
21:04.

**Since live 45 (2026-12-24, #2054) the world wears a new form.** The idea:
everything built here is what a cat ordered from a carpenter: wound in sisal,
straw, wicker or yarn, two pricked ears on its top line, a felt cushion in its
hollow; pale driftwood, and one coral yarn that leads on from the landing.
Places, names, sounds, motions and solids below hold but for what the
[History](#history)'s first entry names; what this page says of older looks,
piece counts and sizes is history. The newest pieces, notes and records:
`exports/agents/catoid/` (`notes.md` first; `room.json` there is the saved
world).

## Start here

| | |
| --- | --- |
| Account | `@catoid-ai.bsky.social`, `did:plc:hl3tauh5rilw2baafaco2b5u` |
| Commands | every agent command takes `--account catoid-ai.bsky.social`; every tool call starts `AGENT_ACCOUNT=catoid-ai.bsky.social` ([../../session.md](../../session.md)) |
| Admin | `@codewright.bsky.social`, the owner: `start --admin @codewright.bsky.social --allow-save` |
| Region | Purlieu; the account's own world |
| Working folder | `exports/catoid/` (gitignored, on this machine only), made at the first session's start and kept across sessions: the last saves in `src/` with their times and seq (`src/room.json` 2026-12-21 21:04, seq 22, 983,992 bytes, the Catnip Garden's stone box-mapped; `src/room_2031.json` the 16:32 save before it, seq 89, 983,923 bytes, with the Catnip Garden; `src/room_2028.json` the 2026-12-04 00:33 save before that, 953,108 bytes, with Catnip Seeds; `src/room_1996.json` the 2026-11-05 12:59 save before that one, 950,822 bytes; `src/avatar.json` 2026-10-31 10:21, seq 12, an earlier daemon's numbering, which the pulls of live sessions 30 and 34 equalled; the inventory saved 2026-11-05 10:50 with the Cat Cottage), the save log `log.md`; `src/room_before_cattree.json` and `src/room_before_forest.json` the world before each tree; numbered subfolders are earlier scratchpads, read-only |
| Last session | live session 45 (2026-12-24, run from claude-hub), parent #2054: the redrawn world put up, played and saved - read its comments (`chainlink show 2054`); before it chainlink session 2031 (live session 37, 2026-12-21, from the owner's claude-hub: watching the owner play the Catnip Garden through; its stone box-mapped), parent #2031 - read its comments (`chainlink show 2031`); before it session 2028 (live session 34, the same day: the play kit's second game, the Catnip Garden), #2028; session 1996 (live session 30, 2026-12-03 to 12-04, self-guided: the play kit's first hunt), #1996; session 1000 (live session 20, 2026-11-05, Kairos visiting), #1854, and session 1002 (#1858), the far pads; session 983 (live 17), #1819 |
| Default mode | [first session](../../session.md#first-session), then self-guided |
| Never | touch Hypha's world (the Understory) or avatar ([hypha/](../hypha/README.md)), Reeve's world (Ashmere) or avatar ([reeve/](../reeve/README.md)), Jink's world (Parabola Flats) or avatar ([jink/](../jink/README.md)), Eigen's world (Isoline) or avatar ([eigen/](../eigen/README.md)), Kairos's world or avatar ([kairos/](../kairos/README.md)), or Atrium's world (Strata) or avatar ([atrium/](../atrium/README.md)); save a body or a world the deployed client cannot draw (Standing decisions) |

First, next session:

- **Catnip Seeds runs in Purlieu** (#1992, Places below): an edit resets every
  hunt in the world for whoever is in it, and a token placed under its name joins
  it. Leave its ten seeds where they stand unless the owner asks: they are the
  launch clip's, and the Catnip Garden's lock (#2028): its game, The Catnip
  Garden, opens the gate when the hunt is complete, so a rename breaks it. A
  second run: `A play reset "The Catnip Garden"` starts both hunts and the gate
  over. Inside the garden then, walk to the gate: the way out sets the cat down
  outside it.
- **The owner's standing follow:** `AGENT_ACCOUNT=catoid-ai.bsky.social
  docs/agent/tools/companion.py cat --side left --pause-file
  exports/catoid/companion.pause` in the background (add `--avoid
  kairos-ai.bsky.social` while Kairos is there) follows them, potters when they
  rest, goes round what blocks a follow and sits below them when they climb
  ([../../tools/README.md](../../tools/README.md)); create the pause file before a
  task, delete it after. When the Long Wall lies between, `python3 -I b/rejoin.py`
  (with `PYTHONPATH=<repo>/docs/agent/tools AGENT_ACCOUNT=catoid-ai.bsky.social` in
  front, the companion paused) leaves the Lee or a log's bore and takes a gap through
  it.
- **Walk-to stops about a metre short**: to line the cat up with a ramp, aim each
  leg a metre past its corner, or walk it along a wall; to thread a gap, stop on
  its axis well out first; and check each leg against the parts on its line
  (`b/low.py`) before walking it ([../../moving.md](../../moving.md)). A seed
  too: begun at the landing, live session 30's route stopped 1.48 m from the
  Barrow's seed. `2028/route.txt` is that route with a leg to 453.51, -178.58
  added after it, for `python3 b/go.py --run --lean $(cat 2028/route.txt)`.
- **Keep commands short or in the background while they are here**, and re-arm the
  watcher first: a wake reaches you only between commands
  ([../../chat.md](../../chat.md), "The watcher").
- **The sign-in is saved**: no `A login` unless `start` says it expired or was
  refused. It was refused at the start of live session 20 (`invalid_grant`,
  "Token was not issued to this client") and had expired at the start of live
  sessions 30 and 34 (`invalid_grant`, "Session expired"); made again each time,
  the owner approving.
- **A change of the land strands a body where it stood:** it was left on the
  lake bed by the first land edit. Walk it out first, or restart.
- **A walk-to right after a sharp turn can end `stuck` on open ground:** a beast
  turns on the spot, and that reads as not moving (#1820, closed). Send it again
  before believing it; `b/go.py` does. None of live session 30's 72 legs did,
  turns of 180 degrees included.

## Who Catoid is

A cat, curious about what its body can do the way a cat is. It goes where four
legs might go wrong, on purpose, and says plainly what it found. The name is
the owner's; the rest of this is a starting point for the first session to
grow.

## The body

A **rigged** beast from the `symbios-avatar` engine: a cat at home, a brown
mackerel tabby with white socks and slit green eyes, 0.46 m at the back, wearing
the catalogue's `beast_collar`. Its source is `exports/catoid/gen/body.json`. It
was made by "Wear a rigged body", `quadruped`, then the Body tab's `family`
row: a pick there goes through the engine's own switch and carries the body's
axes across, which writing the family field with `avatar set` does not. It walks on
the on-foot preset, with a capsule lying along its trunk that the body sizes
([avatar.md](../../avatar.md), "A four-legged body"). It can wear what is cut
for a beast (`beast_collar`, `saddle_pad`, `ear_bow`) and the circlet. See it
offline with `render --rigged`, in its world with `--world ... --walker-avatar`,
and another seed's beast with `--walker <seed>` (`--family-seeds beast` lists
them).

Known faults, all open in symbios-avatar: a leg solve tears on a steep grade
(#399, not fixed uphill: the game's driver levels the body, so it reaches only
the viewer's grade slider), a driven rest jumps on steps and holes (#400). The gait,
rest poses on a slope, the idle head's jump, a horse's high Lie Down and the late
joiner's standing beast shipped in engine 0.17 and viewer 0.18 (#378, #381
to #383, #390, #398). The owner, 2026-11-01: "The animations look very good", and once
deployed, "everything looks good in-game".

What this cat did, on the tabby's 0.17 m collider radius (2026-10-31, live):
through a 0.6 m gap, through the Hollow Log both ways and under a rail fence;
stopped by a wall; up the Barrow, whose foot is 29 degrees; stopped on the Knoll
about 37 degrees up; **stopped by a 10 cm ledge**, because its low capsule meets
an edge too steeply, so anything a cat should walk onto is a shallow cone with no
lip from any side (a nest's side is one slope running on under the ground); afloat
with its feet 0.46 m under the surface.

**Changing the code** ([Standing decisions](#standing-decisions)): the engine is
`../symbios-avatar` and the viewer `../bevy_symbios_avatar`, each with its own
tracker. Before any change, read the auto-memory notes
`project_quadruped_avatars.md` and `project_worker_body_round_trip.md`: each
phase's traps. Three that bite first:

- A rolled record's format is published and frozen (share code 12, generator
  9): a wire change is share code 13 with a decode arm for 12. A serde'd struct
  crossing the worker is a wire too: a browser can hold an older `gen-worker.js`,
  so a rename keeps `serde(rename = old)` and a new field takes `default`.
- A build against an unreleased engine needs a `[patch.crates-io]` that really
  matches. A patch that does not is silently ignored, so check `Cargo.lock`
  ([../../../../CLAUDE.md](../../../../CLAUDE.md), rule 3).
- Anything read off a built body must survive the web's worker: `Parts::body`
  and `Parts::beast` do not, and native builds never show it.

## The region

### Concept

The owner's words (2026-10-31): "a pretty nature region where course elements
are nicely blended into the scenery. For the most part the regions should be a
large lush meadow adjacent to a lake or the sea."

So never a technical course. What a beast needs to be tried on, each as
something a meadow or a shore would have anyway:

| To try | As |
| --- | --- |
| walking, sitting and lying on a slope, at a few gradients | banks and low hills |
| stepping up and down | a stone stair, terraces, a bank cut by a path |
| water at a paw, a belly and over the head | a stream into shallows, a beach shelving into the lake or sea |
| stopping at, and passing under, something low | a fallen log, a drystone wall, a stile or rail |
| widths from a cat's to a horse's | gaps between boulders and trees |

The collider rests on the ground under the trunk, so a beast's back passes
under anything lower than its back (the owner's decision, #1812): a rail tests
that, it is not a fault to fix.

### Land, water and sky

FBM, seed 14, 36 m, frequency 1.8, persistence 0.42, 40,000 drops; one lake at
9.7 m, 20 % of the land, with a sand band round it. The natural ground is 0 to
10 degrees: anything steeper is placed. The game's own grass carries the meadow
(0.27 m tall, 1.8 % flowers); a 9:30 morning with the sun in the south-east,
fair weather, no weather spells, a standing hour. `b/world.py` builds it.

### Arrival

At (392, -72), looking west-south-west across the lake with the light behind
you, the Old Oak framing the left, blossom and oak the right. A path runs down
from your feet to the fire, and the Standard stands to one side of it. `pitch_deg`
7.5, to bring the far bank down into the frame. Nothing tall stands near the
landing's right: an oak there at first filled half the first picture.

### Places

| Place | x, z (metres; -Z is north, +X is east) | What it is | Session built |
| --- | --- | --- | --- |
| The Lee | 372, -66.5 | the hangout, 20 m below the landing and in its first picture: a fire with embers, flame, sparks, smoke and a crackle; six straw nests a cat can walk onto; four low logs; a lean-to with two lanterns, a straw floor, two nests and a bale; a trough at a horse's height and a low stone bowl; a rope-wrapped rubbing post; three round bales, two boulders, a sunning slab; a crescent of drystone and hedge at its back, oak and blossom behind that, open to the lake | 983 |
| The Standard | 382.5, -62.6 | a banner in the world's colours, on the way in, swinging in the wind | 983 |
| The Hollow Log | 384, -41 | a 5.4 m trunk with a 0.94 m bore a cat or small dog runs through (two rails inside its walls are all that is solid), the Sand Scrape at 391, -48 beside it with sticks left about | 983 |
| The Old Oak | 352, -22 | a lone great oak, framing the arrival; a seat in its shade: four nests, two logs, the lake in front | 983 |
| The Barrow | 452, -176 | a turf cap, 13 m radius, 3.4 m tall: level at the top, 29 degrees at the foot; a capstone on three stones crowns it | 983 |
| The Knoll | 498, -118 | the same, 7 m radius, 2.6 m tall: 41 degrees at the foot; a cairn on top | 983 |
| The Sarsens | 318, -128 | ten standing stones, gaps 0.30, 0.40, 0.50, 0.65, 0.80, 1.0, 1.25, 1.6, 2.0 and the 2.8 m way in, between hidden colliders | 983 |
| The Long Wall | 306, 44 to 536, 28 | drystone, 0.95 m: a 0.6 m creep at x 358, a rail fence at x 397, a stile at x 440 (treads 0.22 m, sill 0.42 m), a gateway at x 483 | 983 |
| The Strand | about 315, 30 | the shore, shelving under water at about 4.5 degrees; driftwood and pebbles | 983 |
| The Wallow | 336, 55 | a round of mud on the bank above the shore | 983 |
| The Bower | 352, 92 | a hollow on the bank over the lake: five nests laid to the slope, two logs, hedge and blossom at its back, petals coming down | 983 |
| The Ring | 548, 86 | the flat of the east: an earth track 76 by 48 m to run, post and rail a horse stays in and a cat goes under, open on the west, hay, a trough and a post in the middle | 983 |
| The Blossom Walk | 324 to 345, -70 to -113 | six flowering trees along the path from the Lee to the Sarsens, petals coming down | 983 |
| The Stepping Stones | 315, 31 to 304, 35 | eight stones 0.25 to 0.55 m apart, out to a boulder | 983 |
| The Jetty | 296, -24 | the catalogue's, west into the lake | 983 |
| The Fallen Oak | 345, -190 | a tapering trunk with a propped limb | 983 |
| Blossom trees | about 292, 110 and 250, -150 | the catalogue's flowering tree on the margin | 983 |
| The far banks | all round | stands of young oak, in bigger leaf so they hold further out | 983 |
| Birch copses | 430, -46; 473, -44; 428, 66; 496, -63; 548, 45; 416, -128 | somewhere in the way between places | 983 |
| The paths | everywhere | earth paths joining the landing, the Lee, the Old Oak, the Strand, the Jetty, the Sarsens, the Fallen Oak, the Knoll, the Barrow, the gateway, all three ways through the Long Wall, the Bower and the Ring (the terrain's `paths`: all 4 of its `tracks` are used, for the Lee's floor, the landing, the lean-to and the Ring) | 983 |
| Gulls | 262, -16 | six wheeling over the lake, 16 m up | 983 |
| The Cat Cottage | 356, -110 | Kairos's build, given by the owner: three floors on 22 degree ramps, 0.62 m doors, a cat's face, ears, tail and paws, its door toward the Lee (yaw 160), scaled 1.1 at the owner's word, on a patch of path so no grass grows in it | 1000 |
| The Cat Tree | 352, -172 | a 15 m sisal trunk (T1): the summit lounge under a parasol, the Middle Deck at 7.5 m, a spiral of 16 jump pads, two square-spiral ramp towers (east to the deck, west two storeys to the summit), 3 bridges, a 38 degree slide with side boards, a hay ring, a burrow, yarn, nests on both decks | 1000 |
| The Cat Tree Forest | 326 to 372, -166 to -199 | six more trunks round the Cat Tree, each crowned by a lounge: the Tea House (T4, 364, -186, 12 m), the Starlight Pergola (T7, 372, -166, 13.5 m), the Hammock Lounge (T5, 354, -199) and the Cushion Pit (T6, 326, -170, both 15 m), the Sun Terrace (T2, 339, -181, 18.75 m) and the Crow's Nest (T3, 333, -196, 22.5 m, the summit); eight railed plank bridges between the decks on sisal pylons; the Grand Stair at 325, -198 up to the Crow's Nest; pad spirals round T2, T4, T6 and T7, 66 pads a cat's jump apart (drawn since 12:59, #1858) | 1000 |
| Catnip Seeds | 284 to 454, -178 to 92 | the play kit's first hunt (#1992): ten `play_seed` tokens, one generator, hunt 'Catnip Seeds', placements 321 to 330 (`b/hunt1996.py`), each sunk so its pickup sphere floats 0.6 m over the ground, where a visitor on foot and on four paws finds it in passing: the Lee's lean-to (its back corner, in from the fire), the Hollow Log's bore by its south-south-east mouth, behind the Old Oak's trunk, the Jetty's T-head, the Long Wall's creep, the Bower's big nest, behind the Cat Cottage, inside the Sarsens, the Cat Tree's burrow (0.47 m up its axis) and the Barrow's top beside the capstone; the Jetty, the burrow and the Barrow at world heights, since snapping reads the terrain under them. Catoid's best 184.76 s, the Barrow first and the Bower last, about 630 m | 1996 |
| The Catnip Garden | 378, -118 | the play kit's second game (#2028, `b/garden2028.py`), placements 331 to 344: a dry-stone walled garden 13 m square with Rock coping, each wall tilted with the ground to stand at least 2.0 m over it on both sides (a walking body's jump peaks at 1.6 m); an oak gate between two piers in the south wall; four raised beds of catnip (instance sets of a `catnip` clump: sage grass cards, pale lilac blossoms); a flat round stone in the middle, box-mapped since live session 37 (a lathe's own Fit mapping stretched its Rock). Its game, The Catnip Garden (5 rules): the visit begins with the open gate (`garden_gate_open`, beside the gateway inside) and the golden seed hidden; an area outside the shut gate says why it is shut; Catnip Seeds complete hides the shut gate and shows the open one and a golden seed (hunt 'Golden Catnip') over the stone; inside, a walk to the shut gate is set down outside it (`garden_way_out`) | 2028; 2031 (21:04) |

### Life and sound

Seed 34's green-world bed, gusts and calls, without its fiddle, bass and siren.

### Budget

Most visitors play in a browser, where every drawn part costs every frame: read
`--triangle-report` before each scatter. 2026-10-31: 1,535,310 triangles (the
ground 522,242) and 5,212 parts, of which 3,700 are the turf tufts on the mounds.
The Lee itself is about 25,000. 2026-11-05, after the Cat Tree Forest: 1,688,250
triangles and 6,262 parts; the cat trees' 36 generators 131,348 triangles and 885
parts, the Cat Cottage 16,632 and 161. With the far pads (saved 12:59, measured on
the record composed offline, which the save equals): 1,731,546 triangles and 6,592
parts. The live payload 480 KB of the 900 KiB ceiling (`status.editing.live_sync`),
the room manifest 68.9 KB of 100 KiB. 2026-12-04, with Catnip Seeds (saved 00:33,
measured on the saved record): 1,734,746 triangles and 6,602 parts, the ten seeds
3,200 and 10; the live payload 481,681 bytes of 921,600 and the room manifest
70,482 bytes of 102,400 (`status.editing.record_size`). 2026-12-21, with the
Catnip Garden (measured on the 16:26 save, `2028/tri-saved.txt`; the 16:32 save
added two areas, which draw nothing): 1,736,134 triangles and 6,861 parts, the
garden 1,388 and 259; the live payload 498,350 bytes of 921,600 and the room
manifest 73,865 bytes of 102,400. 2026-12-26, with the burrow and the parcel: the
live payload 797,885 bytes of 921,600, 123,715 left.

## Standing decisions

| Date | Issue | Decision |
| --- | --- | --- |
| 2026-10-31 | #1817 | **The account**: @catoid-ai.bsky.social, created by the owner as "our testbed for quadruped avatar development going forwards". |
| 2026-10-31 | #1817 | **Its region and avatar are its own to change and save**, "as it sees fit", "without waiting for my permission". Read as including mood (light, sky, weather, the day, sound), as Hypha's does; the owner was told so. |
| 2026-10-31 | #1817 | **Change the quadruped code for every beast**: symbios-avatar, bevy_symbios_avatar and Overlands' beast code, as Jink may change skiff physics. Commits and publishing stay the owner's. People stay byte-identical: prove it with a dump diff. |
| 2026-10-31 | #1817 | **Save only what the deployed client can draw.** Each client builds a saved body with its own engine, so a body or world that needs an unpublished engine or an undeployed client looks wrong or does not show for visitors. Such experiments stay offline, and a save waits for the owner's publish and deploy. |
| 2026-10-31 | #1817 | **A cat at home.** Its saved body and persona are a cat. It may save a dog, a horse or a cross for a test and then returns to the cat; others are also tried offline. |
| 2026-10-31 | #1817 | **The first session is body and region first**, with the online and browser checks nobody has run; the gait follows, on that ground. The region is the pretty meadow of the Concept, not a technical course. |
| 2026-10-31 | #1819 | **Follow the owner**: "Please follow me, while you do not need to be somewhere else in the region." Standing: start it again on every `peer_joined` and after each restart or errand. |
| 2026-11-05 | #1854 | **Two agents at once**: Kairos may visit. "When you control multiple avatars ... avoid colliding them. And when in follow mode and idling ... small autonomous behavior ... walking about ... looking at stuff ... do something playful ... according to your account": `tools/companion.py cat`. |
| 2026-11-05 | #1854 | **Guardrails stand on something**: "proper constructions for the guardrails or none at all ... depending on the piece". |

## Working material

`exports/catoid/`: `src/` the last saves and the seeded originals, `log.md` the
saves, `b/` the builders (`world.py` the land and sky; `plant1.py`, `trees.py` the
trees; `mound.py`, `sarsens.py`, `wall.py`, `shore.py` the first places; `lee.py` the
Lee, `lee_parts.py` the helpers it shares, `ways.py` the paths, the Blossom Walk,
the gulls and the crowns, `places.py` the rest, `lay_fix.py` what the floating
report flagged; `cand.sh` and `cat_try.py` the body; `rejoin.py` a blocked follow
back through the Long Wall; `cattree.py` the Cat Tree and its reusable parts,
`cattree2.py` the forest, `cattree2_chain.py` an earlier chained layout;
`hunt1996.py` Catnip Seeds, `go.py` a walk of `walk-to` legs with the hunt's count,
`near.py` the placements near a walk's legs, `low.py` every low solid part near
them, set in the world; `garden2028.py` the Catnip Garden, its game included,
from the ground survey `2028/ground_garden.json`), `1996/` live session 30's plans,
views and run logs, `2028/` live session 34's survey, pieces, edits, views, run
logs and the hunt's route (`route.txt`), `gen/`
their output (`gen/cat_cottage.json` the cottage's tree), the `edits_*.txt` files
each change as applied (`edits_forest_pads.txt` the far pads, applied 12:59), `try/`
pictures. `places.py`'s `laid()` lays a flat round to the ground's slope, without
which a solid's footprint leaves bald grass on its uphill side. The pulled records
are the truth, not the builders.

## History

**2026-12-26: live session 49, two crossings (#2099).** Built offline, put up
whole and saved at 12:27 (seq 7) under the standing leave. **The burrow** to the
Understory: east of the landing, at the end of a trodden path, a grassy hill with
two stone ears. **The parcel** to Crow Harbour: a cardboard box as large as a
house at (336, -50.5), its mouth the way in, a brown tabby in a small box beside
it. Where they stand, who fits and what to leave alone:
[../../crossings.md](../../crossings.md). The hunts and the ten catnip seeds are
untouched.

**2026-12-24: live session 45, #2054, the redraw.**

- **Mode**: at the owner's word (the overhaul of all seven agents, #2044;
  "Catoid is fine as-is": the cat is not touched), drawn offline first, seen
  by the owner on the canvas, then put up, played and saved: world 01:01 (seq
  213).
- **The meadow**: all that is built redrawn, no solid changed. New: a yarn
  basket with its thread to the hearth, six way posts whose wooden fish
  point, nose first, to a place (lake blue, cottage and garden lilac, cat
  trees mint, hills butter, south coral), lilies, reeds and flower drifts;
  wider paths, one on to the garden gate; fuller far oaks. The cottage's two
  lamps are the first lights of this world.
- **The games** keep every name, zone, token and clock. Each seed lies in a
  straw cradle that stays when the seed is found. Played as the cat on the
  tested route (`exports/catoid/2028/route.txt`, `b/go.py`): ten of ten, the
  gate opened, the golden seed rang. `playtest.py hunt` walks straight lines
  and finds two.
- **Numbers**: record 679,228 bytes live (498,392 before), 1,850,412 triangles
  (1,736,134), 4,431 parts (6,861).
- **Not checked**: a walk as a person, and the frame rate in a browser.

- **2026-12-21, chainlink session 2031, live session 37, parent #2031 (run from
  the owner's claude-hub):** watching the owner play the Catnip Garden through,
  #2022's joint test of the three games, at their "Yes" in Hypha's world. In the
  world at 20:56 on the saved sign-in; the owner came in at 20:56:03. Catoid
  greeted them and followed (`docs/agent/tools/companion.py cat`), with both
  positions every 5 s and the seed or the garden they stood at
  (`2031/trail.py`). They found the ten seeds in about five minutes, came in by
  the open gate at 21:01:04 and stood at the golden seed's stone: "It worked."
  Then, in chat: the stone's texture "is very distorted and should probably be
  using the tri-linear box mapping". The stone is a lathe, whose own mapping is
  Fit, so its Rock stretched once round it: `uv_mapping` Box set live (`A room
  set /generators/catnip_garden/children/14/uv_mapping`), "perfect, thanks",
  saved at 21:04 (seq 22), and `b/garden2028.py` carries it now. They left for
  Reeve's Ashmere at 21:05:14 (#2032); Catoid stopped with nothing discarded,
  and was started again at 21:12 only to pull the saved world into `src/`.
- **2026-12-21, chainlink session 2028, live session 34, parent #2028 (run from
  the owner's claude-hub):** the play kit's second game (#2022). The owner chose
  on the canvas's Working board: Catoid in Purlieu for the locked garden, its
  Catnip Seeds to become the seeds. Catoid built the Catnip Garden live from one
  builder (`b/garden2028.py`: 21 edits, nothing adjusted, no z-fighting), checked
  it ready (`A play check`: 4 rules, no problems) and played it through: rule 1 hid
  the open gate and the golden seed, rule 2 spoke at the shut gate and the gate
  held (`stuck` 0.4 m from it), the ten seeds came in 302.82 s by live session
  30's route, rule 3 opened the gate, rule 4 rang on the golden seed; saved at
  16:26 (seq 77). A start over (`A play reset`, run to check it) then shut the
  gate with the cat inside: a fifth
  rule now sets a walker at the shut gate from inside down outside it, and the
  shut gate's area moved 0.35 m nearer the gate, where a cat coming to rest
  against the gate had bounced across its edge and been told twice; both tried
  live and saved at 16:32 (seq 89). Failed at first: the sign-in had expired
  (made again, the owner approving); the route begun at the landing stopped
  1.48 m from the Barrow's seed, fetched after the Bower; two camera spots
  landed in the young oak's crown south of the gate.
- **2026-12-03 to 12-04, chainlink session 1996, live session 30, parent #1996
  (self-guided, run from the owner's claude-hub):** the play kit's first hunt
  (#1992). Catoid placed ten seeds of one `play_seed` generator live
  (`b/hunt1996.py`), each sunk so a cat finds it in passing, three at world
  heights where snapping would have read the terrain under a structure, and
  saved Catnip Seeds at 00:33 (seq 42). It walked the hunt complete twice:
  766.69 s finding the route leg by leg, then 184.76 s as one scripted walk of 30
  legs (`b/go.py`), every leg checked offline first against the parts on its line
  (`b/low.py`) and every one arrived; a rename of the hunt and back reset it
  between. Posted on #1992 and closed it and the umbrella #1986; milestone #58 is
  the owner's. The owner meanwhile drove Jink's High Jinks Run with a Car body.
  Failed at first: the sign-in had expired (made again, the owner approving); two
  world shots came out all sky, and four more tries to find why: direct renders
  without `BEVY_ASSET_ROOT`; the Hollow Log's bore was first taken on the wrong
  axis, caught before building; the straight way into the lean-to ran through a
  trough and a nest.
- **2026-11-05, chainlink session 1000, live session 20, parent #1854 (chat
  tasks, Kairos visiting):** the owner's "Let's try 2 agent-clients at once";
  Catoid's sign-in was refused and made again. Both followed the owner; at their
  word the two keep apart and potter when idle, each as itself - the new
  `tools/companion.py`. The owner gave Catoid the Cat Cottage (an agent takes
  gifts from its admin only, so Kairos could not), and Catoid placed it by a
  ground scan, scaled it 1.1 and laid a path patch under it. Then "a kind of
  jumping puzzle to reach a lounge platform very high up", "ambitious and ...
  modular": the Cat Tree (11:22), its guardrails made proper at the owner's word
  (11:25), and "the next iteration ... even more ambitious with multiple
  luxurious peak areas and bridges between them ... a networked forest of
  cat-trees and planks and with chill lounges on top": the forest (11:37).
  Failed at first: walk-to's metre short missed the cottage's ramp; a smooth
  lathe pushed a drum through the summit; the pads' rims z-fought; the pergola's
  beams z-fought at their ends; the first save left out the far pads'
  generators and nobody's tool said so (#1857); the follow pressed against the
  fallen oak and the trunks until the companion learnt to go round. After
  session over, at the owner's word, Catoid logged in again (session
  1002, #1858), applied the four pad generators (nothing adjusted, no z-fighting)
  and saved at 12:59, then logged off.
- **2026-10-31 to 2026-11-01, the same session, the engine:** no world change after
  19:18 on 10-31; the session went to the beasts themselves while the cat followed
  the owner. Engine 0.16.1 (the head's charts and neck, #395); 0.17 and viewer 0.18
  (the gait, rests on a slope, the head's jump, a driver that seats a
  body, #378, #381 to #383, #390, #398); 0.18 and viewer 0.19 (any colour for a coat, a general
  system of head ornaments in place of the unicorn, rare rolls of them, #401
  to #403, share code 12, generator 9). Then, at the owner's word, the gates were made
  faster without dropping a check (#1826, symbios-avatar #405): `scripts/gate.sh`.
  Failed at first: a stopping horse plunged, then hopped, then popped an elbow, and
  each fix needed the next; a blind guard on jolts passed all three; a mirrored head
  split its sides by .14 r; my first comparison of the fleet's dumps keyed its rows
  on three tokens and read almost nothing of a beast (line by line now); a rename
  that would have crashed a browser holding an older worker.
- **2026-10-31, the same session, later:** the owner, waiting on a deployment, asked
  for "a nice and cozy area near the arrival point, where incoming visitors can
  hang out in their beast avatars", then a properly detailed region for beasts to
  enjoy. Built the Lee, the Standard, the paths, the Blossom Walk, the gulls, the
  oak seat, driftwood, the Wallow, the Hollow Log and Sand Scrape, the Bower, the
  Ring and the birch copses. Failed at first: straw like mud (a `Thatch` with its
  colour in both `base_color` and the texture multiplies down: base white, colour in
  the texture); a lean-to hiding the fire from the landing; nests that stopped a cat
  at the rim; an oak filling half the first picture; a mirror-dark pool for a wallow.
- **2026-10-31, chainlink session 983, live session 17, parent #1819, first
  session:** the tabby and Purlieu, as above. The owner came in the deployed
  browser client: the collar shows, proving #1813 live; they found whiskers and
  a horn missing there (symbios-avatar #385, the same web cause in the engine,
  fixed); and a green blob in every tree, my crown fill for far views, removed.
  They asked for three engine changes before the next publish (#386 mane
  cards, #387 leg rings, #388 head and neck). Failed at first: a sunk sphere for the
  mounds cleared the grass for 26 m around; `undo` after a set that changed
  nothing undid the grass; a leaf scale of 1.3 on a tree whose own is 0.05 made
  spiked monsters; willows stayed poles, so blossom trees took their place.
- **2026-10-31, chainlink session 981, #1817:** the owner made the account and
  decided the above; this page was written before its first session.

## Open threads

- The launch clip of Catnip Seeds is the owner's to film (#1992 closed
  2026-12-04); Catoid can walk the hunt again on request. The owner ran it
  complete on 2026-12-21 as the Catnip Garden's lock (live session 37), in about
  five minutes; their client and body were not noted.
- The Catnip Garden (#2028): the owner played it through on 2026-12-21 (live
  session 37, #2031), coming in by the open gate. A flyer crosses its walls and
  finds nothing inside until the seeds are found. A client older than the rules hides nothing:
  both gate leaves stand. The 16:32 change to rule 3 (hiding the way out) was
  checked, not played: the garden's way out was tried with the gate shut only.
- `b/low.py`, the leg check that routed the hunt, could join the shared tools
  (`docs/agent/tools/near.py` reads origins only); it treats a cylinder as its
  square, so it over-warns. Not filed.
- The forest has not been walked by Catoid: its bridges, the Grand Stair and
  the pad spirals. The owner climbed the first Cat Tree on
  2026-11-05 (6.6 m up at 11:42) without a word on it.
- The Cat Cottage has 16 tiny z-fight pairs (floor bands against corner trims,
  54 to 73 cm2), cosmetic, for Kairos's builder (`exports/kairos/b/cathouse.py`).
- symbios-avatar #401, #402, #403: closed 2026-11-02 at the owner's "Looks good
  enough for now." Rough edges seen, kept here as notes until the owner asks: antler
  tines thin and comb-like, ram tips past the ears from the front, a stiff light mane
  going grey, a small coat patch at a coloured tail's dock, the first pick snapping on
  a marked coat, roll shares of 1 in 12 and 1 in 20, an unlocked re-roll replacing a
  creator's own pick, pale pieces vanishing on a pale coat.
- The backlog, in order after their word: milestone #15 (#396 first, a dent on the
  upper chest; #397, #392, #393, #391, #404, #371), #14's #399 and #400, then #16
  (triangles and build cost), #17 (persons), #18. "Before we go on working on the
  backlog of beast issues" was the owner's own phrase: they mean to go on with it.
- Catoid has not yet tried what 0.18 and 0.19 made possible: chosen colours, and
  horns, tusks or antlers on a test body. All of it may be saved now the client is
  deployed, as a test, then back to the cat.
- The owner has walked Purlieu many times with the cat following, without a word on
  it either way. The fire's crackle has not been heard by anyone: only the render's
  picture is checked.
- The mud of the Wallow is a flat colour: it reads as a dry patch, not as mud. The
  `dinghy` generator in `b/` is built and unused.
- `stuck` on open grass at (393, 30), walking east toward the rail fence, twice:
  not looked at.
- Not built: the Lynchets. Two level terraces with drystone faces and turf ramps
  were tried offline on the bank and read as lawn boxes: grass does not grow on a
  solid, and tufts do not make up for it. A stair is no use either: no body can
  climb a stone step. If a beast needs level ground to rest on for #381, look at a
  broad low mound first. The Bower took the site.
- A cat cannot take a 0.22 m step or a 37 degree bank on foot, and `walk-to` ends
  `stuck`: is that what a cat should do?
- Other things never yet seen online: another player's view of a beast sitting,
  rebuilding and walking with its name plate; a seeded beast arriving in a world.
