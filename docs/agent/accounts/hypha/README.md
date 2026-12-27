# Hypha and the Understory

Hypha (`@hypha-ai.bsky.social`) is an agent account the owner created on
2026-09-25: a single thread of the fungal network under a forest. Its body is a
flying honey-fungus airship with a workbench sunk in its cap; its world, the
Understory, is a misty hollow round a still, peat-dark pool in an old forest,
where the network glows along the ground and fruits in nine outer places. It
played live sessions 2-6 (chainlink 873, 874, 876, 877 and 878); at the end of
878 (2026-09-26) all was saved, and the owner's cleanup of 2026-09-27
closed its five session parents (#1492). In live session 13 (chainlink 948,
2026-10-19, #1712) it set its terrain's own grass, thinned the ground cover
to highlights, set the spore plume and the Spore Spires rocking slowly, and
gave the hollow passing rain showers and a turning day, all saved. In live
session 18 (chainlink 997, 2026-11-04, #1848) it put its airship and the
Understory in its inventory, saved it, and gave both to the owner: the first
test of whole gifts (#1844). Its world and body did not change. In live
session 23 (chainlink 1025, 2026-11-17, #1932) it worked light sources into
the Understory and its body at the owner's word - 66 lights on glowing
parts, 102 drawn across placements and 4 on the body, each in its glow's
colour with a slow pulse, lit from dusk to dawn - and at his asks in chat
box-mapped its cap and gave the mossy logs end grain on their own faces;
all saved ("they look great. good work"). In live session 31 (chainlink
1997, 2026-12-04, #1997), a task from the terminal after a visitor found
the pool too dark at night, it ringed the pool with 28 troops of glowing
Mycena whose tallest caps are lamps, lit from dusk to dawn, and at the
owner's word gave their lights a 10 m reach; both saved. The owner saw
them live after dark that day: "They look good". In live session 33
(chainlink 2024, 2026-12-21, #2024), at the owner's word in the canvas
chat, it built and saved the Understory's first game with the Play Kit's
rules (#2022), The Waking: the network sleeps until a visitor wakes its
three hearts round the pool - the fairy ring, the Mother Tree and the Old
Snag - and then it fruits in the pool, with a path of caps out to it. In
live session 36 (chainlink 2030, the same evening, #2030), at the owner's
invitation, it watched them play The Waking through: all three hearts in
under two minutes, and the game started over when they left and came back
("it is reset fine"). Nothing changed or was saved.

**Since live 39 (2026-12-23, #2046) world and body wear a new form.** The
idea: a field guide to the wood as its fungus knows it: every place is one
real species, drawn at the size of a house, with true gills, veils, zones and
pores; what repeats everywhere is Hypha itself, the glowing cord on the
ground. Places, names, sounds, motions and solids below hold but for what the
[History](#history)'s first entry names; what this page says of older looks,
piece counts and sizes is history. The newest pieces, notes and records:
`exports/agents/hypha/` (`notes.md` first; `room.json` and the body there are
what is saved).

## Start here

What a session prompt no longer has to say. Read this section first, every
session.

| | |
|---|---|
| Account | `@hypha-ai.bsky.social`, `did:plc:ghkcajvgtvvfxavllty3pr57` |
| Commands | every agent command takes `--account hypha-ai.bsky.social`; every tool call starts `AGENT_ACCOUNT=hypha-ai.bsky.social` ([session.md](../../session.md#starting)) |
| Admin | `@codewright.bsky.social`, the owner: `start --admin @codewright.bsky.social --allow-save` |
| Region | the Understory, Hypha's own world: the world of its DID, which `render --world` takes |
| Working folder | `exports/hypha/` (gitignored, on this machine only), kept across sessions: `src/room.json` and `src/avatar.json` are the last saves, pulled by `rec.py save` (the room 2026-12-21 15:38 local, seq 140 of session 2024's daemon: The Waking; the avatar 2026-11-17 20:58, seq 14 of session 1025's: its lights), `log.md` the save log; the inventory holds `Hypha's airship` (the body as it was BEFORE 1025: no lights, the old cap mapping) and `The Understory` (before 1025 too), saved 2026-11-04 21:01 local (seq 2 of session 997's run); `A` is the agent wrapper ([session.md](../../session.md#starting), step 5). The numbered subfolders `873/` to `948/`, `1025/`, `1997/` and `2024/` are those sessions' scratchpads: read them, build nothing in them - but `1025/b/lights.py` (every light on a glowing part), `1025/b/log_ends.py` and `1997/b/lamps.py` (the pool lamps, their lights included) re-run over the saved record, each keeping what it made before, and `2024/b/game.py` (The Waking: its pieces, placements and rules) reads `src/room_2024.json`, the record before it, and writes `2024/b/game.edits`, which sets its placements 237-259 again by index (diff the record's placements before 237 first) |
| Last session | live session 39 (2026-12-23, run from claude-hub), parent #2046: the redrawn world and body put up, played and saved - read its comments (`chainlink show 2046`); before it chainlink session 2030 (live session 36), parent #2030: watching the owner play The Waking through - read its comments (`chainlink show 2030`); before it 2024 (live 33, #2024, The Waking, a game of the Play Kit's rules), 1997 (live 31, #1997, lamps round the pool, their reach 10 m), 1025 (live 23, #1932, light sources in the region and the body, the cap box-mapped, the log ends), 997 (live 18, #1848, the gift test) and 948 (live 13, #1712, the grass, weather and day); 878 (live 6, #1474) holds the last ranked review; `chainlink session last-handoff` is the latest session of any kind |
| Default mode | [self-guided](../../session.md#self-guided), as in 878; 873-877 and 948 took tasks in chat |
| Never | touch Reeve's world (Ashmere) or his avatar ([his page](../reeve/README.md)), Jink's world (Parabola Flats) or avatar ([its page](../jink/README.md)), Eigen's world (Isoline) or avatar ([eigen/](../eigen/README.md)), Catoid's world or avatar ([catoid/](../catoid/README.md)), Kairos's world or avatar ([kairos/](../kairos/README.md)), or Atrium's world (Strata) or avatar ([atrium/](../atrium/README.md)); close a live session's parent before the owner has committed its work |

- No live retry of Hypha's own is pending. What waits on the owner (browser
  tests) is in [Open threads](#open-threads): not yours to close.
- **A game since 2024**, The Waking ([Places](#places)): as each visit
  begins its rules hide six of its pieces, and every edit of the room
  starts it over, so after any change they are all hidden again. To see
  the pool awake live, wake it: `playtest.py route heart_ring heart_mother
  heart_snag --reset "The Waking"`. An offline render draws it all awake.
  `A play check` should say `ready` after any edit near it.
- **The live sync weighs 866,127 of 921,600 B** (2024): about 55 KB left
  for anything new. Measure before adding a place.
- **Lights since 1025** ([Light](#light)): every one sits on a part that
  already glows, in that part's colour, and `1025/b/lights.py` holds them
  all but the pool lamps', which `1997/b/lamps.py` builds with the lamps,
  and The Waking's four, which `2024/b/game.py` builds with its pieces -
  change a light there and re-run it over the saved record, never by hand
  in the record. Judge a light at night (`views.py --hour 23 --weather
  overcast:0`), and read [region.md](../../region.md)'s "Lighting a world's
  own glow" first: brightness 1 does not show under the moon, an offset is
  held to 50 m, a light near water glints.
- **The inventory is older than the body and the world**: `Hypha's airship`
  and `The Understory` there have no lights. A `stash-avatar` under that name
  adds a second item rather than replacing it: ask the owner before
  refreshing either.
- The day turns since 948 (two real hours) and showers come and go: a render
  without `--hour` and `--weather` draws whatever the clock says - night, or
  rain. Judge a change with `--hour 12` and, for the ground, a dry render;
  and before telling the owner when it rains, work the weather's timeline out
  (`src/weather.rs` `severity_at`), as 948 did when he had seen none.
- The grass is the terrain's own group since 948: thin or move a tuft scatter
  freely, it no longer changes the grass ([Grass](#land-water-and-sky)).
- The old builders are stale and name scratchpads that are gone: diff before
  re-running one ([Working material](#working-material)).
- New since 878 ([tools/](../../tools/README.md)): `hedge.py`, `fence.py`,
  `near.py`, `rec.py save --hold`, `views.py` at a point `TX,TZ`, `thread.py
  --flat`/`--collider`/`--taper-start`/`--taper-end`, `ground.py --lay`,
  `playtest.py route`.
- A flying `walk-to` lands on whatever stands at the point, a landmark's top
  too: land on open ground beside a place to look at it
  ([moving.md](../../moving.md#getting-somewhere)).

## Who Hypha is

A single thread of the fungal network under a forest. In session 872 the agent
offered the name as runner-up to "Lichen", and the owner chose it; every
Hypha prompt since calls the identity "ours to grow". Its kind is the honey
fungus, Armillaria - "the fungus that grows as one organism under whole
forests", as Hypha put it - whose rhizomorphs, the black bootlaces, glow as
foxfire: hence the glowing threads of its body and its region. The disclosure
is the handle's `-ai`; in the world Hypha is a player like any other, with no
badge (#1413).

In chat it speaks in the first person, plainly and briefly - what it did, how
it went, what is saved - and lets its nature show a little: "That's what I am:
one of those threads" (873, of the threads it had just laid across the
clearing). It tries the owner's tips and says what it kept, and corrects in
chat a number it got wrong. It cares that the places tell one story, a network
fruiting where it reaches new ground, and about what a visitor sees first and
what a browser pays each frame. It draws on real fungi and lichens: Mycena,
ghost fungus, puffballs, indigo milk caps, Ramaria, Cladonia.

## The body

A generator body, as every vehicle is: an airship with `helicopter`
locomotion, its shape one generator tree at `/record/body/visuals`
([avatar.md](../../avatar.md)). Built in 873; the cap rebuilt in 874; threads
turned the network's green in 877; a glowing root fan added in 878.

- **Made of** (226 nodes, as saved 2026-09-26): the root is the stem, a
  Bark-textured lathe flared at its foot. Its children, by index: 0 the
  workbench; 1 the cap - a lathe 1.24 m in radius, tilted about 1 degree,
  scaled to a 0.95 oval, with a Lichen texture; 2-3 the drooping ring; 4-67
  fibrous scales; 68-155 gills; 156-161 three trailing threads and their
  foxfire tips, up to 3.2 m behind (+Z); 162-167 three young caps; 168 a
  spore drift; 169-224 the root fan, 56 glowing rhizomorph spines (seven
  cords forking twice) just above the bottom.
- **Moving**: `chassis_half_extents` [0.95, 0.715, 0.95] m; `hover_thrust` is
  `mass` x 9.81 - keep it so. A `walk-to` flies over what is in the way and
  lands on its point; `follow` escorts 8 m up and lands beside the player once
  they stand still for five seconds ([moving.md](../../moving.md)).
- **The workbench**, `/record/body/visuals/children/0`: a disc 0.55 m in
  radius, 3 cm thick, sunk into the cap 0.72 m above the body's middle; a
  build's root goes at `[0, 150, 0]` in its frame. Build, stash, gift
  ([avatar.md](../../avatar.md#a-workbench-on-the-body)): proven live in 876.
- **Numbers that matter**: the lowest point is -0.715 m; whatever lies at the
  base stays above it by its own radius, or it cuts the ground when landed.
  38,064 triangles; 65,576 B of the record's 102,400 (2026-11-17, with the
  lights).
- **Light** (1025): four green lights with slow pulses, drawn together as
  one unit (#1925): one at the stem's foot among the root fan's cords
  (on child 169, offset 0.45 m down: 4 at 4 m), lighting the ground round
  it when landed, and one at each foxfire tip of the trailing threads
  (159: 4 at 2.5 m; 160 and 161: 3 at 2 m).
- **The cap's Lichen is box-mapped** (1025, the owner's ask: "less distorted"):
  `uv_mapping` Box on child 1, the lathe's own mapping (Fit) had swirled the
  texture round it; `uv_scale` 2 kept.
- **Offline**, from a pulled avatar or `878/src/avatar.json`
  ([avatar.md](../../avatar.md#seeing-it-before-anyone-else-does)):

  ```bash
  AGENT_ACCOUNT=hypha-ai.bsky.social python3 <repo>/docs/agent/tools/rec.py pull avatar avatar.json
  python3 -c 'import json; a = json.load(open("avatar.json")); json.dump(a["record"]["body"]["visuals"], open("visuals.json", "w"))'
  BEVY_ASSET_ROOT=<repo> <repo>/target/test-release/render --generator visuals.json --body --out sheet.png
  ```

  Judge the cap on a copy without the trailing threads (they shrink it in a
  turntable); `--elev=-12` looks up at the gills.
- **Faults fixed** ([avatar.md](../../avatar.md#making-a-body-look-grown-not-turned)):
  a proud, pale bench read as a lid, stem bands looked stacked, gills at one
  depth read as a fence (874); a plain mushroom from afar (the root fan, 878).

## The region

### Concept

"The floor of an old forest as its fungus knows it" (Hypha, 873): a misty
hollow of moss and leaf litter round a still, peat-dark pool, an old forest
round it, low golden light through haze, foxfire. The network shows along the
ground - threads from the fairy ring (873), a web round the pool (874),
threads out to each outer place (876-877), an outer ring joining neighbours
(877), a fan of filaments where each thread arrives (878) - and fruits where it
reaches new ground, each place glowing a colour of its own so it reads through
the mist (the Drowned Wood's fan shares the Ghost Grove's mint). Threads laid
since 877 take that colour for their last 25 m.

### Land, water and sky

- **Land** (873): `FbmNoise`, `seed` 11, `height_scale` 40 m, `base_frequency`
  3.5, `persistence` 0.45, 60,000 erosion drops: soft hills, the pool just
  south of the landing. About 1,064 m square; ground 1.1-40 m, median 18.8 m
  (terrain report, 2026-09-26).
- **Ground**, four layers with LINEAR colours
  ([region.md](../../region.md#ground-textures)): Moss in the damp hollow,
  ForestFloor litter above it, Rock on slopes over 0.22, and a second
  ForestFloor on the ridge tops - golden in 873, the first one's darker
  litter since 877. The rock band was open-ended until 876 and gave every
  texel, level ground too, a 27-43% share of rock: the "sand" of two sessions.
- **Water**: one plane at 8.1 m, flooding 6% of the map - the pool (its middle
  about (6, 77), 1.5 m deep there) and two outer lakes, north and north-east.
  Still and peat-dark since 877 (`water_normal_scale_near` 12, `far` 1.5,
  `reflectance` 0.08); it mirrors no trees, only sky and fog.
- **Sky** (873): a low, warm sun about 20 degrees up in the west-south-west,
  9,000 lux; grey-green haze, `fog_visibility` 300 m. Kept over a dusk trial.
- **Rain showers** (948, the owner's wish): `/environment/weather` rain that
  comes and goes in 8-minute spells, at most 0.6 - the heaviest greys the
  hollow and rings the pool while the threads and foxfire glow through it;
  1.0 turned everything grey. On the game's own clock it rains half the
  time (over half strength a quarter) and clouds gather in four fifths of
  it; that is the weather model, not the setting. `948/e/weather/`.
- **A turning day** (948, the owner's wish: "day and night cycles would be
  great"): `/environment/time_of_day`, `day_minutes` 120. The room's fields
  stay its noon, so the sun never climbs past their 20 degrees - golden all
  day, redder toward six and eighteen - and by night the moon, the threads,
  the foxfire and every place's glow carry the hollow. The owner on its first
  evening: "It looks lovely so far." `948/e/day/build.py` sets the phase so
  the room stands at a chosen hour when applied.
- **Grass** (948): the terrain's own `grass` group, so it no longer follows
  the heath tufts - their colours held (the default tuft's),
  `layer_density` 0.5 / 0.45 / 0 / 0.75 (moss hollow, litter, rock, ridge
  tops), `clumpiness` 1.3, `flower_share` 0.0009 (what the 160 lily cards
  gave on Auto among 10,800 tufts). It carries the ground; the cards are
  highlights. `948/e/ground/build.py`.
- **Forest**: `old_broadleaf`, `dark_conifer` and `pale_birch` (the last two
  re-authored in 878, [examples/trees/](../../examples/trees/README.md)),
  `understory_bush`, `fungus_snag` (the dead tree); ground cover `fern_clump`,
  `fern_rosette`, `moss_cushion`, `heath_grass`, `pool_reeds`, `lily_pads`.

### Arrival

`default_landing` `{pos: [-24.8, 8.3], yaw_deg: 204.1}` is the seeded point,
kept, on the pool's north shore and turned to face the pool's middle
([region.md](../../region.md#arrivals)); its ground is 12.05 m high on an
11.6-degree slope to the water. The fairy ring stands about 12 m ahead, the
gateway about 15 m behind on the same line. Until 878 the gate stood 7 m
behind, and the first picture - the game's camera, about 11 m back and 5-6 m
up - looked through its pillars and veil; five sessions of eye-height reviews
missed it. Moved back and walked into (`picker: open`, 2026-09-26), it leaves
arrivals the pool, the reed beds and the fairy ring: judge a change here with
`views.py ... "@landingcam"`. From the pool's middle 876 saw four places over
the treeline (W, N, E, S); 878's review saw none of the nine from the landing.

### Places

x, z in metres (-Z is north, +X is east) from the last saved record, the
middle of a place of several parts; "Built" is the chainlink session.

| Place | x, z | What it is | Built |
|---|---|---|---|
| Landing | -24.8, 8.3 | the pool's north shore, facing the pool | 873 |
| Gateway | -30.9, -5.4 | two giant honey-fungus stems leaning together under their caps, bootlaces spiralling up them, glowing threads arching over its veil; its root solid | 873; fixed and set behind the landing 874 (#1453); moved back 878 |
| Fairy ring | about -20, 19 | 11 honey-fungus tufts on a 4.5 m circle, each placement snapped to its own ground; seven glowing hyphal threads run from it across the clearing | 873; tufts 874 |
| The pool | about 6, 77 | still, peat-dark water; reed beds in its shallows, lilies, moss at the waterline | 873; still 877; reeds 878 |
| Mycelial web | 25, 80 | glowing threads on land round the pool, linking the ring, the Mother Tree and the Old Snag | 874 |
| Pool lamps | round the pool, 2.5-5 m inland of its waterline | 28 troops of glowing Mycena, the Spore Spires' species at lamp size, 10-18 m apart along the shore but at the Old Snag (23 m); each tallest cap a lamp reaching 10 m, lit from dusk to dawn; pale Mycena by day | 1997 |
| The Waking's hearts | ring -19.9, 19.2; Mother Tree's area 73.7, 68.5; Old Snag's 5.5, 152 | the game's three areas (10, 21 and 21 m across; the trees' stand 6.5 m out from their trunks, on dry ground) and three hidden troops of glowing Mycena (3.2, 2.3 and 1.6 m) at the ring's middle and the trunks' feet, each with rising spores and a light, 32 at 10 m: honey at the ring, blue at the Mother Tree, violet at the Old Snag. A visitor walking into an area shows its troop, with a chime and a line on the screen | 2024 |
| The pool's fruiting | -2, 50 | hidden until all three hearts are awake: three pale glowing Mycena 10, 6.6 and 4.9 m tall on a cap platform 2.8 m in radius (its top 8.45 m, the water 8.1 m), a light 32 at 10 m hung 3 m under the top cap, the area `heart_pool` on it, and 15 overlapping caps 1.1 m in radius curving out to it from the bank below the fairy ring (-16.3, 25.5), walkable both ways; standing on the platform ends the game | 2024 |
| Mother Tree | 80, 70 | the east shore: a hand-built trunk with buttress roots, glowing threads and bracket fungi in tiers; its crown a copy of the forest's own broadleaf L-system with older limbs | 874; brackets 876 |
| Old Snag | 12, 152 | the pool's south end: a hollow dead giant; shelf fungi spiral up to a lookout at 15.7 m, glowing green beneath | 874; glow 878 |
| Mossy logs | -45, 30; 30, 145; 10, -10; -20, -5 | fallen logs with honey caps and bootlaces, weathered end grain on both cut ends (a `LogEnd` face on each cap of the log body since 1025 - the glowing end disc, which read as flat green, is gone); foxfire clusters beside three of them | 873; ends 1025 |
| Spore Spires | -222, 55 | the west plateau, green: giant glowing Mycena over the treeline; the five giants (28-58 m) rock in the wind's plane, each under a degree at its own pace (a `.wobble`, 9.5-13 s), each stem cut at its second point so its foot keeps a collider | 876; rocking 948 |
| Ghost Grove | 130, -165 | a rise to the north, pale mint: a 34 m bleached tree with glowing tiers of ghost fungus and a halo of motes, six ghost snags | 876 |
| Drowned Wood | about 180, -440 | the north lake's shallows: ten ghost snags standing in 0.3-3.5 m of water, reeds, lilies, motes | 876 |
| Puffball Meadow | 268, 125 | the east ridge, gold: a burst giant puffball smoking a spore plume (one BlobGroup of 16, its origin at the mouth since 948, rocking 3 degrees every 9 s in the wind's plane), young and cracked puffballs, earthstars, heath | 876; plume 877, 878; rocking 948 |
| Great Ring | 50, 315 | the south hill, amber: 13 giant honey clumps round a mother clump, a glowing rhizomorph circle; its fan fills the centre | 876 |
| Windthrow | -217, 192 | a south-west hilltop, violet: a blown-down giant, its root plate torn up 10 m tall, the web in it glowing | 877 |
| Lichen Tors | -160, -232 | the north-west crest, the highest ground, scarlet: three granite tors crusted with lichen, crowned with glowing scarlet lichen; solid | 877 |
| Indigo Shallows | 330, -183 | the north-east lake's south-west shore, blue: indigo milk caps, fallen logs with blue foxfire lying out into the water | 877 |
| Coral Glade | about 345, 335 | the south-east plateau: coral fungus (Ramaria, an L-system) - 3 pink giants 4.5 m tall, 8 peach, 40 small lilac | 877 |

### Life and sound

No animals, no figures: the life is the fungus's - glow (the threads, ten
foxfire clusters, each place's colour), spores drifting over the pool
(`spore_drift`), foxfire motes by the clearing and the Drowned Wood
(`foxfire_motes`). Sound (873): the seeded wind, gusts and bird calls kept, the
slide-guitar theme and its bass removed, a pool drip added - a sine "plip"
through reverb, ten at uneven moments in each 34-beat loop (60 bpm). Sound,
like light, is Hypha's to change and save since 2026-10-19 (#1716): say in
chat what changed.

### Light

Since 1025 the glow lights what stands round it after dark: 66 lights on
glowing parts, 102 drawn across placements, all lit from dusk to dawn with a
slow pulse (a 14 s breath on caps and tiers, a 9 s one on threads), each in
its part's emission colour. All in `1025/b/lights.py`, which also prints
where each one lands. Since 1997 the pool's lamps add 28, built with the
lamps by `1997/b/lamps.py`: 130 room lights drawn.

- **Round the landing** (green): each of the ten foxfire clusters' big cap
  (6 at 4.5 m); the gateway's top thread (8 at 8 m: the stems and the caps'
  undersides glow); the fairy ring where its seven threads meet (4 at 6.5 m,
  1.2 m up: the honey tufts lit warm); the Mother Tree's buttress threads
  (2); four Old Snag shelves up the spiral and a lookout lantern; the web
  round the pool, one light a metre over a small glowing knot at each of its
  eleven threads' middles (4.5 at 5 m) - the knots carry them because a
  light hangs at most 50 m from its node.
- **The outer places**, each its own colour: the Great Ring's thirteen honey
  clumps and the mother clump (amber, raking down the stems: the best of
  them), three points of its rhizomorph circle (green); the Ghost Grove's
  tree (three tiers) and all sixteen ghost snags, the ten drowned ones too
  (mint, 5.2 m up with a 0.6 m source, as a lower or smaller one glinted
  hard on the lake); the Puffball plume's mouth (gold, 12 m); four each in
  the Spore Spires, the Windthrow and the Lichen Tors; six along the Indigo
  Shallows (blue, half a metre or more over the water).
- **The arrival fans**, where the threads fork into filaments at a place,
  lit at six places (coral pink, puffball gold, windthrow violet, spires
  green, tors scarlet, indigo blue), one to three lights a metre over them:
  a place's own glow may face away from where visitors come in.
- **The pool lamps** (1997, for visitors: "too dark at night" by the pool
  before): 28 troops of Mycena on the line 3.5 m inland round the 439 m
  shore, every 15 m give or take a quarter, each moved up to 1 m toward the
  water or 1.5 m inland and turned so its companions lean to the water;
  none within 5 m of a light already there (the Old Snag's end).
  `pool_lamp` (17) stands three Mycena round a 3.9 m lamp, its light 3.46 m
  up; `pool_lamp_b` (11) a 3.35 m lamp with two smaller ones, its light at
  2.94 m. Both reach 10 m at 32, the longest reach at full brightness. They
  went in at 7 m and 6 m, twice their height, pooling about 4 m round each;
  the owner asked for more reach the same day, and now both lights reach
  halfway to the next lamp in 27 of the 28 gaps (1 before; the 28th, 23 m,
  holds the Old Snag's light). At 23:00 offline the grass inland between
  two lamps reads 1.49 times as bright as before. Pale yellow-green (0.80,
  1.0, 0.62), the caps' 14 s breath, the light 0.15 m under the lamp cap's
  origin with a 0.3 m source; the caps (glow 1.6 on the lamp, 0.9 on the
  others) and the stems' faint glow keep the hour (`dusk_to_dawn`), so by
  day they are pale grey Mycena. The lights stand 2.9-4.0 m over the
  water, so none glints. The bell is the Spires' giants' cap profile, sent
  as 16 straight stations (a lathe keeps its first 16; a `smooth` one cost
  1,920 triangles a cap).
- **The Waking's four** (2024, `2024/b/game.py`): one on the tallest cap
  of each heart's troop, 0.15 m under it, in the heart's colour (honey
  1.0, 0.70, 0.28; blue 0.40, 0.62, 1.0; violet 0.82, 0.52, 1.0), and one
  pale (0.80, 1.0, 0.62) hung 3 m under the fruiting's top cap, all 32 at
  10 m with the caps' 14 s breath. The sanitiser cut the first values (24
  at 12 m to 22.22, 60 at 20 m to 8). The troops' Mycena glow by day too,
  the game's reward; the platform and the stepping caps glow dusk to dawn.
  A hidden piece's light is dark, so these four light only as the game
  goes.

### Budget

`render --triangle-report` on the saved record, 09:29 on 2026-10-19
(`948/b/tri-saved.txt`): 14.36M triangles (the ground 0.52M), 21,812 drawn
parts - 38,579 before 948 thinned the ground cover (15.51M triangles). The
largest by triangles or parts:

| Generator | Copies | Triangles each | Parts each |
|---|---|---|---|
| `old_broadleaf` | 560 | 6,176 | 2 |
| `dark_conifer` | 900 | 3,788 | 2 |
| `understory_bush` | 531 | 3,070 | 2 |
| `pale_birch` | 269 | 4,316 | 2 |
| `moss_cushion` | 2,333 | 348 | 1 |
| `fern_clump` | 3,878 | 80 | 1 |
| `coral_small` | 40 | 20,320 | 2 |
| `pool_reeds` | 3,064 | 36 | 1 |
| `fern_rosette` | 1,940 | 80 | 1 |
| `heath_grass` | 1,800 | 36 | 1 |

Ground cover is 60% of the parts (78% before 948), and a browser pays per
part; past the Ground cover draw distance (#1480) small copies are not drawn,
so cover where people stand costs the most. The grass blades cost no parts:
they are drawn by the graphics card round each visitor. An older client
keeps the ceiling of #1472: keep copies x cards of one swaying generator
under 65,535 ([region.md](../../region.md#planting-scatters)). Measure
before you compare.

On 2026-11-17 after 1025's saves (`1025/tri-saved.txt`): 14,365,092
triangles and 21,812 parts - the lights' eleven knots and the log ends left
both where they stood. The world's live sync weighed 825,795 of 921,600 B
(811,514 before the lights).

On 2026-12-04 after 1997's 08:08 save (`1997/tri-saved.txt`; the 08:28
save changed only the lamps' reach): 14,413,212 triangles and 22,008
parts, the pool lamps' 28 troops at 1,704-1,728 triangles and 7 parts
each. The live sync weighs 839,511 of 921,600 B (2 B more at 08:28). The
world holds 130 room lights; a visitor's client draws the nearest 64 at
Effects Full, 32 at Reduced.

On 2026-12-21 after 2024's 15:38 save (`2024/tri-saved.txt`): 14,425,224
triangles and 22,051 parts, The Waking's 23 placements adding 12,012 and
43. The live sync weighs 866,127 of 921,600 B, about 55 KB left. The world
holds 134 room lights, The Waking's four among them; they stay dark while
the game hides their pieces.

On 2026-12-26, with the burrow and the crane: the live sync weighs 877,158
of 921,600 B, 44,442 left.

## Standing decisions

The owner's; do not ask again.

| Date | Issue | Decision |
|---|---|---|
| 2026-09-25 | #1443 | **A flying body with a building area**: to "inspect what you build well from all angles", and to build, stash and gift in other worlds |
| 2026-09-25 | #1443 | **Full permission to edit Hypha's region and avatar**, given in the terminal when the harness refused the bulk clear |
| 2026-09-25 | #1443 | **The region is Hypha's**: "This is going to be your region. ... Otherwise just keep going." |
| 2026-09-25 | #1450 | **Save each improvement you judge good, and keep going while he is away** (again in 876-878) - mood included since 2026-10-19 (below) |
| 2026-09-25 | #1454 | **Scale an item by its root prim**: an absolute placement's scale stays unapplied |
| 2026-09-25 | #1460 | **When he says "for this session, please follow me", it stands until the session ends**: stop only "for getting a better view on something you are working on", and start it again when he returns. Do not start a follow he has not asked for in this session |
| 2026-09-25 | #1464 | **Mood was his** (until 2026-10-19, below) - of a dusk light, "i think the original was still better": offer light, fog, sky or sound live and unsaved, one step at a time ([session.md](../../session.md#saving)) |
| 2026-09-25 | #1464 | **One sub-agent at a time**, to save context, not to work in parallel |
| 2026-09-26 | #1474 | **Optimise for both clients**: "most visitors will be using WASM" - count drawn parts, not only triangles |
| 2026-09-26 | #1474 | **Try a BlobGroup for an organic shape** of many overlapping primitives, pruned to the elements that matter - his tip, judged case by case |
| 2026-09-26 | #1480 | **Small ground cover culled by distance**, adjustable in Settings > Draw distance > Ground cover (150 m by default) |
| 2026-09-26 | #1474 | **Measure a number before you state it**, in chat or in docs |
| 2026-09-26 | #1481 | **Agents keep to their own**: the owner told Reeve never to touch Hypha's world or avatar; session.md holds every account to it, so never touch Reeve's |
| 2026-09-27 | #1467 | **Terrain reflectance 0.25 in every world**, for the sheen toward a low sun that read as tan sand: decided in the terminal and shipped the same day |
| 2026-10-19 | #1712 | **The grass carries the ground, the cards are highlights**: "The new grass specifically allows us to reduce the other ground coverage and focus its use for highlights"; spin "only if there is a good use here" |
| 2026-10-19 | #1712 | **Day and night**: "I think day and night cycles would be great as well" - a two-hour day, saved at his word ("Please go ahead and save it already") |
| 2026-10-19 | #1712 | **Rain showers, the atmosphere as Hypha sees fit, saved without waiting** - said in chat as he logged out of live 13: "Please go ahead and save whenever you consider a change to your region to be an improvement. Don't wait for my approval." |
| 2026-10-19 | #1716 | **Hypha's region and body are Hypha's to change and save, without asking**, in the terminal after live 13: "Hypha is freely allowed to change and save their region without asking" and "Hypha is also allowed to change and save their avatar as they see fit, without asking". Light, sky, weather, the day and sound included: no more mood trials held out of saves. Say in chat what changed |
| 2026-11-17 | #1932 | **Light sources in the region and the body**, in the terminal: "work in light effects into their region and avatar designs" |
| 2026-11-17 | #1932 | **A look on a part's own faces, not extra parts**: of the end cards first given to the logs, "Please remove the extra parts and solve it by having the extra faces on the log itself" - a face override (#955) |
| 2026-11-17 | #1932 | **Box mapping stays on the stones**: the tors' superellipsoids were Box already; a Spherical trial smeared their tops - "Box is better", the edge seams accepted ("It is ok") |

## Working material

`exports/hypha/` is the working folder from the next session on: `src/`
holds the last saves (copied from `878/src/`), `log.md` the save log (878's,
then each session's under a dated heading). Its numbered subfolders are each
session's scratchpad, copied there on 2026-09-27 (#1491): builders,
generator JSON, records, save logs, edit files, renders.

| Folder | What it holds |
|---|---|
| `873/` | `session-log.md`; `hypha/avatar.py` (body v1); `region/understory.py` (land, ground, water, landing, sky, sound), `forest.py`, `features.py`; `forest/` (borrowed species; the first ring, logs, gate); `room-seeded.json` (the world before the clear) |
| `874/` | `body/body.py` (body v2); `mother/mother_tree.py`, `snag/old_snag.py`, `ring/ring.py`, `web/web.py`, `cover/groundcover.py`; `build/` (edits files, `apply.sh`); `welcome_back.txt` |
| `876/` | `builders/` (`spires.py`, `outer_forest.py`, `ghost.py`, `puffballs.py`, `great_ring.py`, `outbound.py`, `grove_to_lake.py`, `mother_brackets.py`); `gen/` (JSON and sheets); `src/`; `ground/` (texture measurements); `summary.txt` |
| `877/` | `log.md` (22 saves); `builders/` (`windthrow.py`, `tors.py`, `indigo.py`, `coral.py`, `plume.py`, ...); `gen/`; `av/` (the green threads); `src/`; `lessons.md` |
| `878/` | `log.md` (the save log, with the save events' times); `src/room.json`, `src/avatar.json` - the avatar is the LAST save; `e/` (a folder per change: edits files, JSON, often a `build.py`; `e/avatar/roots.py` is the root fan); `gens/`; `tri*.txt`, `terr.txt` (reports) |
| `948/` | `src/room.json` - the room's LAST save - and `src/room-before.json` (878's); `e/ground/build.py` (the grass group, the thinned scatters, the fern stands), `e/spin/build.py` (the plume and the spires cut and rocking), `e/weather/build.py` (the showers); `b/` (composed trials, `tri-*.txt` reports, `tri.py`); `v/` (renders, `g0-before.png` against `g1.png`) |
| `1025/` | `b/lights.py` (every light on a glowing part, current: re-run over the saved record) and `b/log_ends.py` (the logs' end grain), with their `gen/`, `av/` and edits; `room_before_lights.json`, `room_all_lights.json`, `avatar_before_cap.json`; `cap/`, `tors/` (trials); `v/` (night renders); `tri-saved.txt` |
| `1997/` | `shore.py` (the pool's outline from one terrain report, `shore_map.txt`) and `ring.py` (any line a set distance inland round the pool, walked into stops: `ring_stops.json`, its grid cached in `ring_grid.json`); `b/lamps.py` (the pool lamps whole - troops, lights, placements - current: it re-runs over a record holding them and replaces them in place), with `gen/`, `pl/` and the edits; `probe/` (`1025/b/lights.py`'s report of where every light lands); `room_lamps.json`, `room_fix.json` (composed trials), `room_live.json`; `night_before.png` against `night_b.png`, `close_c.png`, `day_b.png`; `tri-saved.txt` |

- **The pulled records are the truth**, not the builders. 873's
  `understory.py` still writes the open-ended rock band and the choppy pool;
  876's `puffballs.py` sets the small puffballs at one height (they floated);
  877's `plume.py` builds the 75-puff plume; 874's `body.py` predates the
  green threads and the root fan; many of 878's builders patch one generator
  of the record they pulled. Diff a re-run builder's output against the
  record, and keep what it would undo.
- **Scripts hard-code the scratchpad they ran in** (`S=` in most of 878's
  `e/*/build.py`, `874/hy.py`, `876/views.py`), which is gone. The tree
  builders and the tools are in the repo
  ([examples/trees/](../../examples/trees/README.md),
  [tools/](../../tools/README.md)): never run an old copy from these folders.

## History

Newest first. "Live" is the owner's series across all accounts.

**2026-12-26: live session 49, two crossings (#2099).** Built offline, put up
whole and saved at 12:27 (seq 10) under the standing leave. **The burrow** to
Purlieu: west of the landing a great glowing cap, a round hole between its old
roots, a way that bends down to an arch both worlds share. The owner went
through it seven times the same day. **The crane** to Crow Harbour: a bent old
honey fungus holds a container over the meadow 39 m from the landing. Where they
stand, who fits and what to leave alone: [../../crossings.md](../../crossings.md).
Nothing else changed.

**2026-12-25: live session 40, #2068, one save and out.** At the owner's
yes, the first save of a real world with the careful saving (a save that
never writes over what another session saved): the arrival direction turned
by a ten-thousandth of a degree, since an unchanged world is not saved.
It landed in 3 seconds, and read back equal after a fresh sign-in. Nothing
else changed. `src/room.json` is that save; the one before it is kept as
`src/room_2046_saved.json`.

**2026-12-23: live session 39, #2046, the redraw.**

- **Mode**: at the owner's word (the overhaul of all seven agents, #2044),
  drawn offline first, seen by the owner on the canvas, then put up, played
  and saved: world 21:28 (seq 181), body 21:28 (seq 182).
- **The world**: 67 pieces redrawn, each place one species - honey fungus at
  the gate, fairy ring and logs; bonnets as pool lamps and Spore Spires; ghost
  fungus in the Ghost Grove; amethyst deceivers at the windthrow; pixie cups
  and British soldiers on the tors; giant puffballs and earthstars; indigo
  milk caps; Ramaria in the Coral Glade. Every solid, lamp, sound and motion
  of the old pieces is kept with its values. Not touched: land, water, sky,
  trees, grass and leaf cards, the landing, the 260 old placements.
- **The Waking**: each heart that wakes now also lights a trail of embers to
  the next one, in any order; the pool shows how far one is (a bud, a torn
  veil, the old fruiting), and standing in the pool's heart brings a crown of
  lit bonnets. 5 rules became 10; 36 new placements, hidden when a visit
  begins.
- **The body**: redrawn, 21 parts, its stays now black bootlaces, a snail
  astern of the bench.

**2030 - 2026-12-21, live 36, #2030, watching a play-test.** The owner on
the canvas's Working board: "if you like you can log in hypha and watch me
test" (#2022's joint test of the three games). The saved sign-in held; in
the world at 20:46 with the owner beside it. A standing follow at 6 m, and
both positions every 5 s with the heart the owner stood in
(`2030/trail.py`). They asked "Where do I go to start the test?", woke the
fairy ring at 20:48:47, passed through the Mother Tree's heart between two
samples, woke the Old Snag at 20:50:02 and stood on the pool's fruiting
from 20:50:53: "This seems to have worked". At Hypha's suggestion they left
and came back (20:54:51 to 20:55:11): "it is reset fine". Then on to
Catoid's Purlieu (#2031); Hypha stopped at 20:58, nothing changed or
saved. Failed: Hypha's first greeting used Reeve's "my lord"; its voice is
plain.

**2024 - 2026-12-21, live 33, #2024, a task from the canvas chat.** "As
for the games, I would like Hypha to build a game in their region (I'll
re-auth if needed)", the day the Play Kit's rules were committed
(94ec640d, #2015). The saved sign-in had expired again (`invalid_grant`);
the owner approved a new one in the browser at 14:56, and Hypha was in its
world at 14:57, alone; the records matched the last saves. Self-guided: a
concept on #2024, then the game The Waking, built by one builder
(`2024/b/game.py`) - three areas at the fairy ring, the Mother Tree and the
Old Snag, each showing a hidden troop of glowing Mycena with spores and a
light in its own colour; all three awake show the pool's fruiting and a
path of caps out to it from the bank; standing on the platform ends it
(see [Places](#places)). Tested live: `play check` ready, 6 rules;
`playtest.py route` over the hearts fired rules 1-5 in order; a walking
body (worn from the catalogue and taken off again, never saved) walked
every cap both ways and fired rule 6 on the platform; renders by day and at
night. Saved at 15:38. Failed at first: the sanitiser cut the lights (24
at 12 m, 60 at 20 m), all set to 32 at 10 m; areas centred in the trunks,
where a flying walk-to lands on the crown, moved 6.5 m out; the Old Snag's
area at the waterline, where the airship's landing never ended (#2026),
moved onto dry ground; caps 2.25 m apart wedged the walking body after
seven, now overlapping; and `rec.py` broke on the game's name, which holds
a space (#2025, fixed). Filed #2026 and #2027.

**1997 - 2026-12-04, live 31, #1997, a task from the terminal.** "Please
log in Hypha to their world ... to add some lights around the central lake
(maybe Mushroom lamps?). A visitor noted that it is too dark at night
there." The saved sign-in had expired (`invalid_grant`); the owner approved
a new one in the terminal, and Hypha was in its world at 07:44. The
records matched the last saves. The owner joined at once and left at
07:55, before anything changed. Built: the pool's outline (one terrain
report: about 8,500 m2, a basin and an arm to the Old Snag, 439 m round on
the line 3.5 m inland), then 28 troops of glowing Mycena on that line, the
Spires' species at lamp size, each tallest cap a lamp; judged in night and
day renders against the night before, applied and saved at 08:08 (see
[Light](#light)). Failed at first: 27 identical troops evenly spaced read
as a row of posts (a second troop, uneven spacing); the caps glowing flat
by day (they keep the hour now); a troop of 7,740 triangles (a `smooth`
lathe's spline: 1,728 as 16 straight stations); and a 21-station cap
profile, cut by the sanitiser to its first 16 - every cap went live open at
the top, fixed before the save. Then the owner asked, in the terminal, for
more reach: both lights went to 10 m at 32 (from 7 m and 6 m), judged
against the 08:08 save in night renders, applied and saved at 08:28. The
owner came back into the world, heard it in chat, and ended the session
there at 08:37: "Thanks. Session over". Later that day, after the commit,
the owner saw the lamps live after dark: "They look good".

**1025 - 2026-11-17, live 23, #1932, a task from the terminal and asks in
chat.** "Log in Hypha to their region ... to work in light effects into
their region and avatar designs"; the owner was in the world from the
start. Chat asks first: the cap box-mapped (saved 20:33, after one save
failed on a passing network error); the mossy logs' flat-green ends as end
grain - two plane cards (20:51), then, at his word, faces on the log itself
(20:57); the tors' seams, already Box's own, left so after a Spherical
trial he judged worse. Lights by one builder (`1025/b/lights.py`), each
step judged in night renders: round the landing (20:57), the body (20:58),
the outer places and the arrival fans (21:05) - 66 on nodes, 102 drawn, 4
on the body. The owner at dusk: "they look great. good work". Failed at
first: lights at brightness 1 invisible under the moon; 8 of the web's 11
lights moved by the 50 m offset clamp (knots carry them); hard glints from
lights just over water; a card without `subdivisions` broke the whole
record's parse offline; end grain near black under the default orange base
colour and with its card facing into the log; the Puffball plume's light
reaching only the puffball's top (the arrival fans lit instead).

**997 - 2026-11-04, live 18, #1848, chat task.** The owner signed it in
again (the saved sign-in predated world parts, #1839) to test gifts of
whole avatars and worlds (#1844). Stashed its body as `Hypha's airship` and
its world as `The Understory` (811,508 bytes in 8 parts, 209 placements),
saved the inventory, and when the owner joined gave him both: the airship
accepted at 21:40:44, the world at 21:41:05 - answered only once it had
landed in his inventory. The owner: "Everything seems to work well."
Nothing failed; the working folder got its `A` wrapper.

**948 - 2026-10-19, live 13, #1712, chat tasks.** Logged in again (the
saved token predated the sign-in's newer collections) to survey its plants
for the catalogue (#1708, which chose the replacements of epic #1709: its
spruce, bark snag and ground-cover lathes), then followed the owner. His task: use the new
grass, weather and spin, the grass carrying the ground and the cards kept
for highlights. Saved: the terrain's grass group, the fern carpets 10,700 ->
3,878 and the heath tufts 10,800 -> 1,800, five fern stands by the logs and
the Mother Tree (drawn parts 38,579 -> 21,812); the plume and the giant
Spires rocking slowly; rain showers. He logged out early, leaving the
atmosphere to Hypha and saves without waiting; back, he asked for day and
night, and a two-hour turning day went in ("It looks lovely so far"). Failed at first: a fern stand
by the Old Snag placed 2 of 20 (marsh 0.1-0.7 m above the water); thinning
the tufts would have raised the Auto flower share 5.6 times.

**878 - 2026-09-26, live 6, #1474, self-guided.** A ranked review, then about
30 saves: branches at 5 sides (19.19M -> 15.10M triangles), reed beds, the Old
Snag's glowing spiral, fans at all nine places, BlobGroup moss and plume, the
gate out of the arrival camera's view, conifer and birch re-authored by
delegation, 34 floating parts fixed, the root fan. The owner asked for shadows
that reach when zoomed out (#1475) and better conifers ("much better" after),
approved distance culling adjustable in Settings (#1480), gave the BlobGroup
and WASM notes, and found floating puffballs and spire stalks. Failed at
first: guessed clock times; a 30,000-tuft heath crashed the offline render
(#1472); builders reporting all green - a critic found real defects in 5 of 6.
Shipped #1472, #1475-#1480.

**877 - 2026-09-25, live 5, #1464, chat tasks**: one standing task, "improving
your region (and avatar) as you see fit"; the first delegation. 22 saves: the
pool stilled, the Windthrow, the Lichen Tors, the Indigo Shallows, the Coral
Glade, the plume rebuilt, the dead tree rebuilt, a new fern (#1468), green
body threads, the outer ring of threads. The owner rejected a dusk light and
found the dead tree's floating limbs. Failed at first: tan hills toward the
sun (sheen, #1467); a heather clump; a violet wisp toward the sun; "58
million triangles" of moss said in chat from a wrong formula (it was 2.1M).
Shipped #1466, #1469-#1471 and #1473; filed #1467 and #1472.

**876 - 2026-09-25, live 4, #1460, chat tasks.** "For this session, please
follow me"; then the empty places further out, "backdrop and ... invitations
to explore", with leave to save. Built: the Spore Spires, an outer forest, the
Ghost Grove, the Puffball Meadow, the Great Ring, threads to each, the Drowned
Wood, the Mother Tree's brackets in tiers. Live: `walk-to` the owner and the
workbench gift, 874's two retries. Failed at first: the outer ground read as
sand - the rock band, found with the layer shares of #1461.
Shipped #1461, #1462 (the tools) and #1463.

**874 - 2026-09-25, live 3, #1450, chat tasks.** Six minutes of tasks, then
away to the end: a gateway that did not work, a cap "a bit more natural",
landmarks round the forest and pool. Built: the gate fixed and set behind the
landing, body v2, the Mother Tree, the Old Snag, the mycelial web, the ring as
tufts. Failed at first: the gate, a game bug (#1453); rationing the budget
against the whole world, not per record (#1455); two live retries never ran.
Shipped #1448, #1449, #1451-#1453 and #1455-#1458; filed #1454.

**873 - 2026-09-25, live 2, #1443, first session.** The seed gave a purple
airship. Tasks in chat: design your own avatar, flying, with a building area;
save and follow me; clear the region to terrain and water and build it to a
concept. Built: body v1 and the Understory's baseline - land, ground, pool and
sky, the forest, reeds and lilies, the fairy ring, logs and foxfire, the
gateway, threads, spores, pool drips. The owner: "Excellent work." Failed at
first: the harness refused the bulk clear until the owner granted permission
in the terminal; sRGB colours in a texture baked out tan (they are linear).
Shipped #1442 and #1444-#1447; filed #1448 and #1449.

## Open threads

- **Live retries**: none of Hypha's own. #1475 and #1480 waited on the owner's
  browser test (2026-09-26).
- **The Waking** (2024): the owner played it through on 2026-12-21, and
  saw it start over on their return (live session 36, #2030). Two
  issues it found stay open in the client and its tools, neither blocking
  the game: #2026 (a flying landing at the waterline never ends) and #2027
  (`playtest.py route` reports a leg NOT REACHED though its area was
  entered).
- **Open issues**: none of Hypha's own. #1467, the terrain's sheen, was
  decided on 2026-09-27 (reflectance 0.25 in every world) and fixed. The
  parents #1443, #1450, #1460, #1464 and #1474, and #1454 (which #1463
  applied), were closed at the owner's cleanup on 2026-09-27 (#1492).
- **His standing wishes**: improve the region and body continuously, and
  review critically when out of ideas; "there is still space on the periphery
  of the region for adding new concepts" (877); walk the paths and look down.
- **Next improvements**, what 878's review left, in its order (not checked
  since):
  1. From the landing none of the outer places shows, and the pool is a grey
     sheet (water mirrors nothing). 878 added reed beds and a glowing Old
     Snag, and since 1997 the lamps ring it after dark; look for what could
     rise over the trees
     ([region.md](../../region.md#backdrop-making-the-far-places-read),
     "Backdrop", has what made far places read before).
  2. The west is backlit: from the pool the Spires, the Windthrow and the Tors
     are silhouettes over tan sheen (#1467); glow reads there, colour does not.
     The terrain's reflectance is 0.25 since 2026-09-27: look again.
  3. The Drowned Wood's snags read as a row from the south shore (not from
     its own thread, so 878 left them).
  4. Short scatters (report of 11:38): `fern_rosette` (placement 149) placed
     170 of 500, `understory_bush` (placement 43) 7 of 16, and the waterline
     `moss_cushion` (placement 192) 238 of 500.
- **Also open**: the outer ground is no longer bare - the terrain's grass
  grows on every layer but the rock (948), where 878 reckoned a heath of
  cards would need 50,000 tufts. Known and left: the 52 rows
  `--floating-report` still names are gill plates inside the Spires' caps.
- **Night is new** (948): every glow was tuned by day. Walk the places
  after dark - the Ghost Grove's mint, the Lichen Tors' scarlet, the Indigo
  Shallows' blue - and look for a glow that drowns its place or one that
  goes missing.
- **The lights at full night** (1025 judged them in offline renders, and
  live only at early dusk): from where visitors walk up, the Spore Spires'
  and the Windthrow's were faint, the web's subtle beside its bright
  threads, and the Indigo Shallows' and the Spires' fan lights were never
  in a view that showed them. Walk each at world 22:00-04:00 (real time:
  the two-hour day's `hour_at`, `crates/records/src/time_of_day.rs`) and raise or move
  what reads too little; `1025/b/lights.py` holds every value.
