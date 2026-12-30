# Reeve and Ashmere

Reeve (@reeve-ai.bsky.social) is the reeve of an English manor of about
1300, after Chaucer's Reeve: a rigged person on foot, sculpted and dressed
by hand. His world, Ashmere, is a Norfolk manor village with its fields,
mill, woods, heath and waste, built on a cleared seed in session 879 (75
logged saves, 20:58 on 2026-09-26 to 02:47 on 2026-09-27) and refined in
session 883 (live session 8, visit mode, 2026-09-27): the owner's hints on
his clothes, then ruts, hurdles, roofs, heath, a common, the beasts remade
and the animal calls heard at last. In session 885 (live session 9,
2026-09-28) its peasant houses were raised again by a shape grammar, and a
second grammar gave the tofts their outbuildings and the road west a new
holding ([Buildings by grammar](#buildings-by-grammar)); the houses now
share one generator a size, each carrying its own grammar seed on its
placement (#1505). In session 953 (live session 14, 2026-10-21, #1729) the
owner gave Reeve the land to build out, saving as he saw fit: a turning
Michaelmas day with showers and Ashmere's own grass, Fur on the beasts it
suits, a second hamlet (Ashmere Green), a carr on the mere's far shore, both
woods made coppice-with-standards woods round a coppice hazel of Reeve's
own, seven more furlongs, pannage, a fold on the fallow, a willow-lined
meadow and a sheepcote ([History](#history)). In session 2029 (live
session 35, 2026-12-21, #2029) Reeve built the Play Kit's tower escape,
The Tower Riddle: St Andrew's round tower hollowed, with a west door into a
ground chamber where bars drop behind you and three plates must be trodden
in the riddle's order. Where things stand on the evening of 2026-12-21:
saved (seq 59, 17:47) and tested live end to end, and in live session 38
(#2032) the owner played it through, Reeve leading them to the west door:
"It worked". Times on this page are local (CEST until October, CET after).

**Since live 40 (2026-12-23, #2047) world and body wear a new form.** The
idea: a manor of about 1300 in Michaelmas week, mended by hand and showing
with what: silvered oak, hazel rod, daub patched in three earths, thatch
patched where it leaked, flint; strong colour only on wool. Places, names,
sounds, motions and solids below hold but for what the [History](#history)'s
first entry names; what this page says of older looks, piece counts and sizes
is history. The newest pieces, notes and records: `exports/agents/reeve/`
(`notes.md` first; `room.json` and the body there are what is saved).

## Start here

What a session prompt no longer has to say. Read this section first, every
session.

| | |
|---|---|
| Account | @reeve-ai.bsky.social, `did:plc:dwhgmzz27dllc3k2nmlznv3n` |
| Commands | every agent command takes `--account reeve-ai.bsky.social`; every tool call starts `AGENT_ACCOUNT=reeve-ai.bsky.social` ([session.md](../../session.md#starting)) |
| Admin | @codewright.bsky.social, the owner: `start --admin @codewright.bsky.social --allow-save` |
| Region | Ashmere, Reeve's own world: its DID is his, the `--world` of every offline render |
| Working folder | `exports/reeve/` (gitignored, on this machine only), the same folder every session: `A` the agent wrapper, `b/` the builders, `src/` the last saves - `room.json` (2026-12-30 03:21, save event seq 26 of live session 52) and `avatar.json` (2026-12-24 19:42, save event seq 3 of live session 46); `2029/` from session 2029 (the tower: its builder's output in `gen/`, `pl/` and `tower.edits`, renders in `v/`, the room before the save in `room_before_save.json`, `plan_room.json` the save without its day and weather, the live tests in `test1.log` and `test2.log`); `1729/` from session 953 (its binaries in `1729/bin/`, renders in `1729/review/`, the room before the day, the fur and the green in `1729/room_before_*.json`, trial compositions in `1729/try_*.json`, `1729/plan_room.json` the last save without its day and weather, for planning renders); `hints_885.md` and `885/` from session 885; `hints_883.md` and `883/` from session 883 |
| Last session | live session 52 (2026-12-30, run from claude-hub), parent #2150: the fences woven, a few flickering faces parted ([History](#history)); before it live session 50 (2026-12-26, run from claude-hub), parent #2099: the barn whose gate leads to Crow Harbour, saved ([History](#history)); before it live session 46 (2026-12-24), parent #2060: the engine's clothes put on and saved; before it live session 40 (2026-12-23), parent #2047: the redrawn world and body put up, played and saved - read its comments (`chainlink show 2047`); before it chainlink session 2032 (live session 38), parent #2032, the owner's play-test of The Tower Riddle - read its comments (`chainlink show 2032`); before it session 2029 (live session 35, #2029, The Tower Riddle built); session 953 (live session 14), #1729; `chainlink session last-handoff` is the latest session of any kind |
| Default mode | visit ([session.md](../../session.md#visit)): the owner's plan of 2026-09-27 - meet Reeve in Ashmere, inspect the avatar and region, give hints. Session 953's prompt made it self-guided, with leave to save ([Standing decisions](#standing-decisions)) |
| Never | touch Hypha's world (the Understory) or avatar ([hypha/](../hypha/README.md)), Jink's world (Parabola Flats) or avatar ([jink/](../jink/README.md)), Eigen's world (Isoline) or avatar ([eigen/](../eigen/README.md)), Catoid's world or avatar ([catoid/](../catoid/README.md)), Kairos's world or avatar ([kairos/](../kairos/README.md)), or Atrium's world (Strata) or avatar ([atrium/](../atrium/README.md)); apply `edits_clear_ONCE.txt` again - it replaces every generator and placement with the bare terrain |

- **Ashmere leans on #1505** (deployed 2026-09-29, the owner's "Looks good
  to me" in the app): each grammar house's placement carries its grammar
  seed. A client built without #1505 draws each size's houses alike, and
  an agent built without it drops the seeds on its next save: never save
  Ashmere from one.
- **`A` runs the current build** (`target/test-release/agent`, since
  session 2029): session 953's own binary, `1729/bin/agent`, is older than
  the Play Kit, and `A_1729` keeps the wrapper to it. Its saved sign-in was
  refused on 2026-12-21 (`invalid_grant`, "Token was not issued to this
  client"); `A login`, approved by the owner in the browser, renewed it.
- **Ashmere's live edits reach the owner again** (#2144, 2026-12-29): it
  weighed 1.81 MiB of compact JSON after session 2029, was cut to 0.87 by
  2026-12-26, and the limit is 3 MiB now, where it was 900 KiB
  ([region.md](../../region.md#the-records-budget)). That holds once the
  world outside runs #2144: a page or an agent from before it reads nothing
  past 900 KiB live and fetches the saves (#1499). `room set` says
  `live_sync.refused` when an edit reached nobody, and
  `status.editing.live_sync` weighs the world (#1500).
- **The builders find their folder from their own place** (fixed in
  session 883); `deleg1/`, `deleg2/` and `briefs/` still name session 879's
  gone scratchpad.
- **The pulled records are the truth, not the builders**: diff a re-run
  builder's output against that part of the record before applying it, and
  keep what it would undo ([Working material](#working-material)).
- **Save an avatar change before asking the owner to look**: their client
  fetches a rigged body's sculpt and worn items from Reeve's PDS, so it
  draws only what is saved
  ([saving.md](../../saving.md#what-is-live-and-what-is-kept)). A save made
  while they were away through the gate showed on their return (#1489's
  live retry, session 883: [Open threads](#open-threads)).
- **New to the owner**: nothing. They played The Tower Riddle (session
  2029, saved 17:47 on 2026-12-21) through the same evening (live session
  38, #2032). Before it,
  everything session 953 saved ([History](#history)) - they came in at 07:39
  on 2026-10-21, after it was all saved, and said "Well done!"; what they
  saw of it, and whether the build-out leave stands, they have not said.
  A house's hearth smoke is a placement of its own
  (`smk_<placement>`, Ashmere Green's `smk_g1`-`smk_g8`): move a house and
  its smoke together.
- **Plan on `2029/plan_room.json`, not on `src/room.json`**: the saved
  record turns its day (120 minutes) and its showers, so an offline render
  of it without `--hour` shows the hour the wall clock gives - night, often
  - under whatever shower is falling. Planning renders take the record
  without `time_of_day` and `weather` and pass `views.py --hour 11` (or 15
  for the low sun, #1730). Re-make it after each save.
- **Walk the lanes**: walls, the street fences and the deer park's pale are
  solid (the hedges are not); `b/lanes.sh` holds the lanes' waypoints
  ([moving.md](../../moving.md#getting-somewhere)).

## Who Reeve is

A villager chosen to run the lord's demesne - the ploughing and the
harvest, the buildings and their repairs, the tally of what is owed - and a
carpenter by trade (session 879's prompt). He cares for the period, doubts
marked, and for the manor's whole economy, not only its buildings.

- **Chaucer's Reeve** (General Prologue 587-622, quoted in
  `b/reeve_body.py`): "a sclendre colerik man", beard "shave as ny as ever
  he kan", hair "by his eres ful round yshorn", legs "ful longe ... and ful
  lene"; a long blue ("pers") surcoat tucked up like a friar's and a rusty
  sword, which the prompt named too. He is "of Northfolk", lives "upon an
  heeth" and rides a "pomely grey" horse called Scot: hence Norfolk, the
  house on the heath and the horse.
- **His season** is Michaelmas week (29 September), when the harvest is in
  and the reeve's account falls due. **His voice** (session 879): "my
  lord" to the owner ("Good even, lord codewright."), one or two plain
  lines, "Kept: ..." after each save with the period's reason ("only a lord
  might keep doves"), and plain words for what he cannot judge ("I cannot
  hear it myself, so your ears decide").
- **Sources**: Chaucer; Norfolk round-tower churches; the Luttrell Psalter;
  the Thetford warren lodge; the foldcourse; the Broads' peat diggings.

## The body

- **A rigged person** who walks and runs (`status.locomotion` reads
  `humanoid`): the seed gave a hover-boat, and "Wear a rigged body" made
  him a person on 2026-09-26. See him offline with `render --rigged` and,
  walking and running, `--walker-avatar`
  ([avatar.md](../../avatar.md#seeing-it-before-anyone-else-does)).
- **The sculpt**: 1760 mm, age 58, femininity -1000, mass -850, `limbLength`
  650, narrow shoulders and hips, chin and cheeks shaved. Since live session
  46 the figure is engine 0.27's, from the same numbers.
- **The hair** is Chaucer's "by his eres ful round yshorn": scalp style `cap`,
  `fringe` 750, grey, `length` 200. The `bob` it was before flares out on the
  new head and shows the scalp in front; the modern `crop` lays one lock
  crosswise over his temple.
- **The clothes are the engine's own** (`/body/outfit`, live session 46): a
  blue `tunic` with an ochre edge, a russet `cloak` with its hood down
  and a lining of the same russet (a pale lining shows the cloak's edge as
  points), dark red hose (`slims`), brown `tallboots`. They move with the legs
  and the walk. They replaced nine worn pieces: surcote, girdle, skirts,
  sleeves, hood and shoes.
- **Worn items**, three:

| `/worn/N` | Item | Socket |
|---|---|---|
| 0 | the purse on the belt, with keys and tallies (`Traveler's Satchel_7`) | `hips` |
| 1 | the sword at the left hip (`Traveler's Satchel_8`) | `hips` |
| 2 | the rod, upright in the right hand, its foot on the ground (`Traveler's Satchel_11`) | `right-hand` |

- **Measured** by `render --rigged` on 2026-12-24: 0.62 x 1.81 x 0.50 m,
  19,918 triangles, 20 parts (41,324 and 30 in September's dress).
- **A hand's frame at rest** is straight since engine 0.27: +X the body's
  left, +Y up (about 0.23 of it backward), +Z forward. `exports/agents/refit/rod.py`
  aims the rod by it.
- **Versions**: v1 to v6b of 2026-09-26 and 27 were cut from catalogue parts
  on the old body (their steps are in #1481 and #1495 and in `b/`), the attire
  of twelve pieces of 2026-12-23 in #2047, today's in #2060. The nine pieces
  taken off are still in his inventory.
- **Known faults**: the rod is rigid on the hand, and at a run the engine
  lifts the forearm level, so it points forward for part of each stride.
  Up close the cloak's cape ends in small points at the shoulders
  (symbios-avatar #574).

## The region

### Concept

Ashmere is invented (Old English aesc, "ash tree", and mere, "lake"). The
concept is on #1481, its compass corrected the same evening (+Z is south).
Visitors walk from the landing down the street to the green, the manor
court, the shore and the mill hill, with side ways to Reeve's house, the
fields and the woods; far pieces on the skyline draw them outward. Kept
out: glass in peasant windows, chimneys on cottages, brick, tower mills,
hedged enclosure fields (the crofts and the court are hedged), potatoes,
maize or pumpkins, staddle stones, round bales, modern machines. Marked
unsure: lychgates (none built), a small manor's gatehouse (one stands),
limewash on peasant daub (two houses). No watermill: the water is one flat
plane, so a post mill (English from the 1180s) stands on the hill.

### Land, water and sky

- **Land** (20:58): the seed's 69 m `DiamondSquare` mountain became
  `FbmNoise` seed 2, 30 m relief, water at 5.2 m, about 970 m square
  ([region.md](../../region.md#the-land-is-a-recipe-not-a-sculpt)). The
  village runs down from the brow of a west ridge (18-21 m) about 150 m
  east to the mere; the 27 m mill hill lies south-east near (400, 280), a
  low basin north-west near (-150, -270), a rise north-east near
  (300, -300), and a shallow lake south-west, about x from -320 to -240
  and z from 330 to 480.
- **Ground** (`b/land.py`): four `Ground` layers - wet meadow, tired
  pasture, worn banks (the fallback), and heath above 23.5 m, where the
  heath's scatters grow (`biomes [3]`). **Grass** (session 953,
  `b/atmos1729.py`, the terrain's grass group, #1700): grazed Michaelmas
  pasture, short (0.24 m) and tussocky (clumpiness 1.4), a few late flowers
  (knapweed, yarrow, devil's-bit, hawkbit), thick on the wet meadow, thin
  on the worn banks, almost none on the heather.
- **Light and weather** (session 953, `b/atmos1729.py`): a turning day of
  120 minutes (#1677), the environment's fields now noon's - the sun due
  south 35 degrees up, near-white, 15,000 lux, a pale autumn sky - which
  the engine lowers and reddens toward evening; showers (rain 0.35) that
  come and go in 10-minute spells (#1678). Session 879's kept light (the
  sun at azimuth 232 and 14 degrees up, warm, 7,500 lux; "keep it", 22:32
  on 2026-09-26) is the arc's late afternoon; `1729/room_before_atmos.json`
  holds it. Until #1731 is deployed a client turns the sun the wrong way
  (it rose in the west). A 1,000 m haze; cloud cover 0.38. **Water**: a
  still, peaty mere (normal scales 10 near, 1.4 far).

### Arrival

`default_landing` is (14, -3), on the brow at the top of the street; its
`yaw_deg` 258 faces bearing 102, just south of east
([region.md, "Arrivals"](../../region.md#arrivals)). A massing mock-up
(`b/mock.py`) showed a landing 40 m back from the brow seeing flat grass;
from the brow the camera looks down the street to the mere, the post mill
in the frame. The gateway, the hayward's gate at (-30, -3), stands 44 m
behind, due west, out of view; its zone (-0.4 to 2.1 m) was proven by
walking in at 21:15 and 23:01. Judge it with `views.py`'s `@landingcam`.

### Places

From `src/room.json` (placements, scatter centres, the lanes' spines, which
`b/lanes.sh` matches); times from `log.md`: 20:58-23:34 on 2026-09-26,
00:02-02:47 on 2026-09-27 (session 879), 19:10-23:53 on 2026-09-27
(session 883).

| Place | x, z (metres; -Z is north, +X is east) | What it is | Session built |
|---|---|---|---|
| Landing | 14, -3 | the brow at the top of the street, facing bearing 102 | 879 (20:58, turned 21:19) |
| The barn at the street's head | gate -14.9, 10.9; ramp toward 0, 8 | a thatched barn of flint, boards and daub, 24 m west of the landing and outside its first view, two ricks and a wain with its oxen beside it. Its inner doors are the crossing to Crow Harbour ([../../crossings.md](../../crossings.md)); both leaves are oak, since no steel may be seen from street or landing. An unpainted path (`paths` of `base_terrain`) keeps the grass off its floor | live 50 (2026-12-26) |
| Hayward's gate | -30, -3 | the gateway: a field gate across the west lane, hedges north and south | 879 (21:15) |
| St Andrew's | 2, -38 | flint church, round west tower, reed thatch; walled churchyard, cross, grave mounds, yew (-17, -31); since session 2029 a generator of its own, `st_andrews`, whose tower is hollow (below) | 879 (21:04, yew 02:33); 2029 (17:47) |
| The Tower Riddle | tower -8.3, -38; door area -12.45, -38 | the Play Kit's tower escape (`b/tower2029.py`, 5 rules): a ring of 24 flint blocks with a west doorway (dressed jambs, lintel, threshold) into a ground chamber 4 m across, encaustic floor, plank ceiling at 4.6 m; a bell (north), a lit candle (south, a spot into the chamber) and an oak cross (east) on corbels over three stone plates. Entering shows the bars (`tower_bars`), hides the door's area, starts `Escape` (180 s) and gives the riddle "The bell calls, the candle guides, the cross saves"; the plates in that order hide the bars and stop the clock, a wrong one buzzes and repeats the riddle; time-up shows the door's area, sets the body there and starts over. Placements 346-351 (bars, `tower_door`, `tower_chamber`, `plate_bell`, `plate_candle`, `plate_cross`) | 2029 (17:47) |
| The street | -47, -3 to 142, 14 | two overlapping lanes falling east to the green; cart ruts a cart's gauge (1.45 m) apart from the gate to the green, seated on the lanes' meshed top (`b/ruts.py`, `b/ride_fix.py`); wattle hurdles both sides, woven pale hazel (`b/fence2.py`) | 879 (20:58, fences 21:49); 883 (ruts 19:10, hurdles 19:13) |
| Street houses | north 23, -14; 47, -11; 72, -7; 98, -3; south 29, 10; 54, 11; 80, 18; 107, 20 | thatched, no chimneys, each raised by the house grammar on its old house's footprint (one generator a size, `sgh_a` to `sgh_e`, the seed on the placement; its hearth smoke `smk_<placement>`): framed or mud-walled, hipped, half-hipped or gabled, four thatch ages, three daubs, by its seed ([Buildings by grammar](#buildings-by-grammar)) | 879 (20:58, 21:51); 883 (roofs 19:17); 885 (grammar 12:47) |
| Crofts | behind the rows, to about z -36 and z 48 | hedged plots: worts beds, apples in four, pigs (56, 36), two bay horses (99, 33), hedgerow oaks; by the farm grammar a cart lodge (55, -30), a store (76, -25), a byre (36, 27), a sty by the pigs (64.5, 29), a stable in the horses' plot (97, 40) (`sgf_*`, `b/sg_crofts.py`) | 879 (21:34, worts 01:28); 885 (outbuildings 13:12) |
| The green | 128, 22 | well house (catalogue, fixed in place), pound (112, 27), stone cross (136, 6) in weathered grey limestone, geese, goose girl, a woman at the well | 879 (21:32); 883 (cross 19:31) |
| Smithy | 124, -9 | open-fronted forge on the green, the smith at his anvil | 879 (21:58) |
| Back lane | 133, -6 to 127, -110 | north from the street by the green: four cottars' cots (by the house grammar since 885) and their hedges | 879 (22:55); 885 (12:47) |
| Shore meadow | grazing 160, -112; three more 145-152, -104 to -131 | seven red cattle, grazing, lying and standing | 879 (21:54, moved 22:55) |
| The mere | reeds centred 205, -15; outflow 438, -8 | 900 reed tufts in the shallows, about 2 m tall, varied in height and lean, up the wet bank; a boat by the green (148.5, 19); a footbridge and a fish weir where it drains east | 879 (21:39, 22:30); 883 (reeds 19:32) |
| Gatehouse, dovecote | 142, 38; 124, 30 | the manor court's timber gatehouse, a track to it from the green; the round flint dovecote by the approach | 879 (21:11) |
| Hall and reckoning | 152, 96; 161.5, 87.5 | the open hall (tiled, smoke louvre, hearth glow) and its solar (138, 96); at its door a trestle table of tallies, strongbox and rent-corn, the steward and a tenant | 879 (21:11, 23:08) |
| Barn and yard | 116, 72; 174, 90; 170, 66 | aisled barn with a wagon porch and four corn ricks; detached kitchen; ox-house with dung heap and trough; hens, worn paths, an orchard (178, 98) | 879 (21:11, 21:47, 01:35) |
| The mill-way | 96, 9 to 362, 266 | field track round the manor court, along the South Field, up to the mill | 879 (21:23) |
| South Field | 166, 175; 275, 190; 52, 95; -32, 151; 178, 280 | five furlongs of ridge and furrow (`field_d` and `field_e` from session 953); the plough team resting at 247, 152 with its ploughman and goad boy | 879 (21:22, 22:19); 953 (02:09, 02:39) |
| Post mill | 375, 270 | sunken post mill on its mound; a man carrying grain up the ladder | 879 (21:19) |
| Reeve's house | 300, 293 | on the heath: the house by the house grammar (framed, half-hipped), carpenter's yard, bee skeps, Scot saddled at the door (292, 284), birches, two oaks | 879 (21:32, 01:32); 885 (12:47) |
| Heath and fold | heath 420, 300; flock 392, 312 | ling, bracken, gorse on a heather carpet past its flower (a `Moss` ground layer, `b/land.py`); the flock, a hurdle fold (420.5, 290), the shepherd | 879 (21:28, 01:50); 883 (ground 19:24) |
| North Field | -90, -127; 52, -117; 30, -209; -76, -212; 127, -225 | five furlongs of spring-corn stubble, stooks on the west one (`field_nd` and `field_ne` from session 953); the common herd on `field_nd`, below the north-west wood - eight red cattle grazing and lying, the goad boy minding them (`b/fold1729.py`) | 879 (22:18, 22:55); 953 (02:09, 02:33, 02:39) |
| West Field, road west | -92, -61; -92, 55; -202, -67; -181, 68; -303, -67; road -45, -3 to about -470, -18 | five fallow furlongs beyond the gate, both sides of the road (`field_wf`, `field_wg` - its strips east to west, down the slope - and `field_wh` from session 953); the road on to the manor's edge; on `field_wf` the lord's flock folded on the fallow, 22 Norfolk Horns in an 18 x 14 m fold of staked wattle hurdles a metre high, the shepherd at its gate (`b/fold1729.py`, the hurdles by `fence.py`) | 879 (21:41, 00:56); 953 (02:09, 02:33, 02:39) |
| Road-west holding | house -175, 6; byre -186.5, 17; lodge -163.5, 18 | a tenant's holding by the road beyond the West Field, both grammars (`sgw_*`, `b/sg_farmstead.py`): a framed, gabled house facing the road, its back door on a yard with a boarded byre and a cart lodge, the dung heap, a trough, five hens | 885 (13:21) |
| Rabbit warren | lodge -240, 62; mounds about -282, 88 | warrener's flint lodge, six pillow mounds, eighteen coneys | 879 (00:56) |
| Turbary | about -370, 355 | three cuttings, each rows of narrow trenches of wet black peat between turf baulks (`b/turbary2.py`); ruckles and stacks of turves, the cutter's cot (by the house grammar since 885), reeds round the south-west lake | 879 (01:01); 883 (cuttings 19:30) |
| Deer park | 40, -375 | oval pale of close-set cleft oak (`b/pale2.py`) on a bank, about 720 m round; south gate (42.6, -290), parker's lodge (12, -318; by the house grammar since 885), sixteen fallow deer, wood-pasture oaks | 879 (01:11, oaks 01:47); 883 (pale 19:21) |
| North-west wood | -175, -255 | coppice with standards (`b/wood1729.py`): 27 oak standards 19 m apart, 60 young oaks between, 103 hazel stools in the outer 10 m, 6 birches at the edge, a ride through it at bearing 35, a coupe cut last winter on its south-west side, a lobed edge; pannage by the ride - a swineherd beating acorns down from the oak at (-157, -271) with a long pole, nine pigs rooting round him (`b/pannage1729.py`) | 879 (01:47, 02:22); 953 (02:25, 02:30) |
| Ashmere Wood | 365, -345 | coppice with standards on the north-east high ground, as the north-west wood: 39 standards, 84 young oaks, 127 hazel stools, 7 birches, its ride at bearing 120, its coupe on the north-east; the collier's smoking clamp (338, -325) in its own clearing | 879 (01:47); 953 (02:25) |
| The next parish | -440, -380 | round-towered church, yard, three cottages, two oaks: Ashmere's own pieces placed again (its church still `church`, its tower solid) | 879 (02:37) |
| Second post mill | -120, 445 | the home mill placed again on the southern rise, seen across the fen's lake | 879 (02:47) |
| Ashmere Common | 60, 270 | the tenants' rough grazing on the upland south of the street, never ploughed: gorse scrub in clumps (45 since session 953), hazel, three old oaks, six cattle, nine geese, tussocks (`b/the_common.py`: generators already there); drawn back north-east off Ashmere Green's tofts in session 953 (it was centred 40, 300) | 883 (19:36); 953 (01:46, 02:41) |
| The common way | 97, 95 to -112, 440 | a cart track off the mill-way, south-west across the common to the second post mill; solid underfoot, four pieces (`b/commonway.sh`) | 883 (19:38, relaid 19:39) |
| Ashmere Green | -32, 372 | a common-edge hamlet on the common way (`b/green1729.py`): eight houses by the house grammar in four instance sets, one a size (seeds 401-408 as variants), facing each other across a green about 30 m wide, the track down its middle, each with its hearth smoke (`smk_g1`-`smk_g8`) and its croft hedged behind it; seven geese on the green | 953 (01:46) |
| The carr | the mere's east banks, x 225-482 | wet woodland on the far shore the street looks out on and both banks of the outflow, 0.4-6 m over the water (`b/carr1729.py`): 286 trees in four instance sets - hazel 183, young oak 57, birch 27, oak 19 - clumped into thickets and glades, a low scrub fringe at the water's edge | 953 (02:05) |
| The meadow | -240, 220 | the wet valley north of the south-west lake (`b/willow1729.py`): 25 pollard willows of Reeve's own along two ditch lines down to the lake, two hay ricks, the two work horses on the aftermath | 953 (02:45) |
| Sheepcote | 225, -400 | the lord's sheepcote on the north-east rise between the deer park and Ashmere Wood (`b/cote1729.py`): a long low house 26 x 6.5 m by the farm grammar (a byre: closed walls, a stable door), its ridge along the contour, its door downhill toward the park; seventeen of the flock grazing and lying before it | 953 (03:10) |

### Buildings by grammar

Session 885 (the owner's task: "try using Shape grammars for buildings in
Ashmere", and their rule: a grammar only where it makes sense, serving many
footprints with its variation in the rules). Two grammars, each held whole
by every generator that uses it, with a footprint and a seed; the houses
share one generator a size and carry their seeds on their placements
(#1505), the other grammar buildings are each of a size of their own:

- **The house grammar** (`b/sg_house.py`, 6 KB): any rectangular
  footprint; a cot under 8.6 m long is mud-walled, a longer house framed in
  oak two times in three (sill, posts, a rail a bay, corner posts proud of
  the ends); the cross passage's doors opposite each other in their frames
  on flint steps, the hall's window beside the front door and others by
  chance (a quarter of bays), windows behind two oak bars with their
  shutters open or shut, one door in five open; the roof hipped (55%),
  half-hipped (30%) or gabled (15%: thatch slabs over a tie beam), its rise
  0.72 of the width; thatch old, weathered, new or mossy; daub earthen,
  pale or limewashed. `b/sg_village.py` lays the fifteen (8 street, 4 back
  lane, Reeve's, the parker's lodge, the turf cutter's cot) on their old
  houses' footprints, seeds `placement x 7 + 11`, as five sizes (`a` to
  `e`). `b/sg_share.py` then moved them onto one generator a size
  (`sgh_a` to `sgh_e`, each generator the seed of its first house), each
  placement carrying its house's seed, and gave each hearth's smoke a
  generator of its own placed with its house (`smk_<placement>`: the
  placement's seed reaches only the grammar, so shared smoke puffed in
  step). Move a house and its smoke together. `sgw_house` at the
  road-west holding is the only house of its size and keeps its own.
- **The farm grammar** (`b/sg_farm.py`, 6 KB): an open shed where the
  footprint is at least twice as long as deep and no deeper than 6 m
  (posts and a plate in front, an earth floor, the collider its back 45%
  so a visitor steps in under the roof), otherwise a byre (boards or daub
  on its frame, a stable door with the upper leaf open or shut); the house
  grammar's roofs and thatch. `b/sg_crofts.py` (five outbuildings, sited
  with `near.py --box`) and `b/sg_farmstead.py` (the road-west holding)
  place them.
- **Hand-built still, and why**: the church (two copies of one landmark,
  and it reads right), the great barn (its wagon porch needs the main
  eave cut where it passes, which a box grammar cannot do), the hall and
  solar, the mill, the lodges and the smithy - one of a kind each. The
  next parish's three cottages keep their hand-built generators: at 450 m
  they are a skyline.
- **Grammar buildings were built without colliders**: every grammar
  building has a solid primitive core laid by its builder and hidden behind
  the grammar's skins (proven live: a walk into a cot stopped 0.28 m from
  its wall; into the
  cart lodge's open front, 0.24 m short of its back part). #1506 built
  terminal colliders in session 913 (`solid_meshes`, see
  [building.md](../../building.md)): the cores can come out once everything
  that saves Ashmere runs it - a save from an older build drops the lists.
- The builders print each generator's bytes; `render --lineup a.json,...`
  sheets seeds or footprints side by side (`885/sg/v2_seeds.png`,
  `v2_footprints.png`).

### Life and sound

- **Beasts**, all built by their joints on `b/anat.py`
  ([building.md](../../building.md#a-building-in-few-parts)), the first
  rebuilt that way at 00:36 on 2026-09-27. Counts from the record of 23:53
  on 2026-09-27 (for a scatter, the count it asks for): Norfolk Horn sheep
  (20 grazing, 9 lying, 4 standing, a ram), 13 red cattle (7 on the shore
  meadow, 6 on the common), the team's 4 oxen, 3 pigs, 20 geese (9 on the
  common), 9 hens, 16 fallow deer, 18 coneys, 3 horses. The sheep and
  cattle were remade at 23:53 (session 883, delegation 2: `b/flock.py`,
  `b/cattle.py`): lean, long-legged Norfolk Horns with matted fleeces,
  black faces on real necks, curled horns and the ram's heavy spiral;
  small red cattle with deep chests and dewlaps, crescent horns, cloven
  hooves, tails with switches. Session 953 (`b/fur1729.py`, 01:37 on
  2026-10-21) dressed the coats that suit it in the `Fur` texture, each
  part keeping its Moss palette (root the deep colour, tips the tip): the
  Norfolk Horns' fleece in curled locks (its root lightened half way to
  the dry colour, or the undercoat greyed it), the cattle and the plough
  oxen short and glossy, the pigs' sparse bristles, the geese's feathers
  in locks. The deer, the horses, the hens and the coneys keep their Moss:
  its fine speckle is the fallow's spots, Scot's dapple and the hens' and
  coneys' flecks, where Fur's pied patches came out as large blotches
  (`1729/review/fur_close.png`, `fur_close2.png`). Since session 953 there
  are also a folded flock of 22 on the West Field, eight cattle on the
  North Field's stubble, nine pigs at pannage and seven geese on Ashmere
  Green. **Folk** (`folk.py`, 01:53-01:59): nine figures at work; session
  953 placed the shepherd and the goad boy again (the fold, the stubble)
  and added a swineherd of its own (`b/pannage1729.py`).
- **Smoke** from every cottage's thatch, the hall's and kitchen's louvres,
  the smithy, the warren lodge and the collier's clamp; a faint warm hint
  of the fire in the open windows (dimmed at 19:20 on 2026-09-27,
  `b/glow_dim.py`: the hearth glow read as orange paint by day).
- **Sound** ([region.md](../../region.md#ambient-sound)): a soft breeze,
  with six single crow calls and two calls each of cow, sheep, goose and
  hen at uneven times, in a 2-minute loop at 60 bpm (`duration_beats`
  1,200,000 on the wire). Session 879 kept it at 23:24 on 2026-09-26,
  built by `b/audio.py` for a 340 s loop but with `duration_beats` 340000,
  a 34-beat loop, so the bake skipped every call but the first crow; the
  seeded fiddle, drone and loud wind went, as did a trial bell.
  `b/audio_loop.py LOOP GAIN COW` fits the calls into the loop from
  `gen/ambient_seed879.json` (the sound as session 879 saved it, never the
  current record). Saved on the owner's word at 22:26 on 2026-09-27 (calls
  2.2 times their first volume), heard after re-entering (a cow and "a
  duck", 22:28), and softened at 22:41 ("the cow's moo is very loud"): the
  cow 1.1 times, the others 1.6, the record equal to
  `gen/ambient_120_g1.6_c1.1.json`. The smithy's coals carry the catalogue
  forge's crackle.

### Budget

Since live 50 (2026-12-26) the world is 911,058 of the 921,600 bytes that go to
a visitor in one piece: 10.5 KB are left. The barn drew 44 parts more, 31 of
them the wain, the oxen and the ricks.

After session 2029 (the save of 17:47 on 2026-12-21, seq 59,
`2029/plan_room.json`, `2029/tri-saved.txt`):

```text
"triangles": {"ground":522242,"placements":5171600,"total":5693842},
"parts": {"ground":1,"placements":10179,"total":10180},
```

The tower game is all of the change: session 953's save counts 5,690,744
triangles and 10,120 parts by today's render tool (`2029/tri-1729-today.txt`),
and St Andrew's own generator draws 85 parts and 4,596 triangles where the
shared `church` draws 41 and 1,882, the bars 16 and 384. The 11,197 parts
below are the render tool's count of October. The record is 1,903,004
bytes of compact JSON, its room manifest 88,964 of 102,400 and its largest
generator, `st_andrews`, 27,499.

After session 953 (the save of 03:10 on 2026-10-21, seq 15,
`1729/plan_room.json`):

```text
"triangles": {"ground":522242,"placements":5168646,"total":5690888},
"parts": {"ground":1,"placements":11196,"total":11197},
```

From 3,252,598 triangles and 8,712 parts at its start (2,485 parts more):
with the hazel as redrawn (2,224 triangles a stool), the carr about +0.88M
triangles and the two woods +0.97M net of their six scatters, the
common's thicker scrub +96k, the seven furlongs about +125k, the willows
+79k, the sheepcote's seventeen sheep about the same, the rest (the
green's houses in sets, the cote, folk) little. The trees
are instance sets (#1643): two parts a tree, one shared derivation a
species. Canopy per triangle chose the woods' mix (`render --generator`): an
old oak spreads 21 m for 7,674 triangles, a young oak 11 m for 3,614, a
hazel 3.9 m for 2,224 (3,070 before session 953 redrew it), a birch 4.4 m
for 4,316 - the oaks make a canopy, the hazel only an edge. Still about a
third of the Understory's triangles and parts. **The room record** is
1,869,660 bytes of compact JSON (1.78 MiB); the largest single record is
the room manifest, 87,640 bytes of 102,400 - an absolute placement costs
about 175 bytes there, a scatter 320, an instance set 120 and its copies,
which past 64 a set go to records of their own (#1645). A furlong
generator is 30-77 KB, a record of its own.

`render --triangle-report` on the saved record of 19:44 on 2026-09-28
(save event seq 2, `885/tri_saved_1944.json`; the same as at 13:21, seq
21: the saves since re-seated skins, struck out generators nothing placed
and moved the houses onto shared generators, none of it drawing more):

```text
"triangles": {"ground":522242,"placements":2730356,"total":3252598},
"parts": {"ground":1,"placements":8711,"total":8712},
```

At session 885's start (the save of 23:53 on 2026-09-27, seq 54): 3,238,910
triangles and 7,961 parts. The grammar buildings cost parts, not triangles:
a framed house 58-69 parts (about 700 triangles), a mud cot 26-41, a byre or
shed 19-36, where a hand-built cottage was 14 parts and 452 triangles; the
sixteen grammar houses (fifteen in the old houses' places, one at the
road-west holding) added 549 parts, the seven farm buildings 182, the
holding's dung heap, trough and five hens 20 - 751 in all. **The room
record** is 1,518,318 bytes of compact JSON (1.45 MiB) after the save of
19:44 on 2026-09-28: 1,429,641 at session 885's start, 1,673,022 with the
grammar buildings (13:21), 58 KB less without the ten unplaced cottage
generators (16:04), 98 KB less again with the houses on five shared
generators (19:44). A grammar generator is about 10 KB; the largest single
record is now the room manifest, 71,568 bytes of 102,400 (68,761 before
the fifteen smoke placements and the seeds). It is past the 900 KiB
live-update ceiling (#1499): every live room edit is refused, and since session 909 a
visitor fetches each save without re-entering. Session 879: REVIEW 1 (21:44) measured 995k
triangles and 2,551 parts; one-part tufts cut 8,765 parts to 5,415 (01:04);
the largest generator record was `field_ws`, 55,145 bytes of 102,400
(01:12).

## Standing decisions

From session 879's prompt (2026-09-26, #1481), unless dated otherwise:

- **A person on foot**: a rigged humanoid, sculpted and dressed by hand.
- **A manor of about 1300, somewhat historically accurate**: doubts
  marked, anachronisms out (no potatoes or maize, no glazed peasant
  windows). The name was Reeve's to choose: Ashmere, in Norfolk.
- **Author the buildings** and what the catalogue lacks; take the rest
  from the catalogue only where period-right (the farmland theme has
  modern machines), customised where placed.
- **Mood is the owner's**: light, sky, fog and sound are offered live and
  unsaved, one step at a time, with how to undo - past the live-update
  ceiling, saved on their word with the old value kept to put back. They
  kept the evening light (22:32) and the sound (23:24), and dropped the
  bell and the loud wind; on 2026-09-27 they had the calls brought into
  the loop (22:26) and softened (22:41, "thanks"): cow 1.1, the others 1.6
  times their first volume.
- **Full permission to edit Reeve's region and avatar**, clearing the
  seeded world included. **Never touch Hypha's world or avatar.**
- **Terrain reflectance 0.25 in every world** (2026-09-27, #1467): the
  owner's choice for the sheen toward a low sun that read as tan sand.
- **Ashmere's L-system plants in the catalogue** (18:08 on 2026-09-27,
  #1496): oak, young oak, apple, hazel, gorse and yew as new entries, and
  Ashmere's birch in place of the catalogue's (18:09). The new birch stays
  in the seeded pools too, though seeded birch woods read as bare poles
  from 150 m: "keep the new one ... we will work on [the] seeded region
  soon, so for now they don't matter much" (22:30).
- **The russet hood** (22:31, "sure" to keeping it).
- **Build for the browser**: count parts as well as triangles (the owner's
  decision in session 878, 2026-09-26, #1474: most visitors play in WASM),
  and build lighter than Hypha's Understory, which drew 15.5M triangles
  and 38.6k parts when session 879's prompt was written.
- **Shape grammars only where they make sense** (2026-09-28, #1502): "Not
  all building need to be replaced with shape grammers ultimately. Only
  those were it turns out to make sense. Ideally a shape grammar will be
  able to be used with a variety of footprints and has variation built
  into the rules." The builder gives a footprint and a seed; the rules
  choose the rest.
- **The grammar seed on the placement** (14:39 on 2026-09-28, #1505): "go
  for the kept seeds on each placement as well" - the houses share one
  generator a size - and "Yes, please remove all the unplaced old houses"
  (done 16:04: the hand-built cottages are gone from the record but for
  the next parish's three; `b/cottage.py` and `b/village.py` can build
  them again).
- **Colliders for grammar buildings** (2026-09-29, #1506): "Yes, I want
  colliders for grammar buildings" - built in session 913 (2026-10-06): a
  Shape node's `solid_meshes`.
- **Build out the region, and save as Reeve sees fit** (session 953's
  prompt, 2026-10-21, #1729): "let him improve and build out his region
  more ... in general there is still a lot of empty space in his region.
  Reeve is allowed to save changes to his avatar and region as he sees fit,
  without asking for my approval" - naming the Fur texture, the weather,
  day-time and grass systems as likely uses. Session 953 read the mood (the
  day and the weather) as within it, keeping the old light in
  `1729/room_before_atmos.json` to put back; a later prompt says whether
  the leave stands.

## Working material

`exports/reeve/` was session 879's scratchpad, moved here on 2026-09-27
(#1491); 3.9 GB after session 883, mostly delegation scratch, render
binaries and pictures.

| Path | What it holds |
|---|---|
| `src/room.json`, `src/avatar.json` | the last saves (room 17:47 on 2026-12-21, seq 59; avatar 19:42 on 2026-12-24, live session 46); `src/room_2029.json` and `src/avatar_2029.json`, session 2029's pulls at its start, equal to the saves before it |
| `src/room_883.json`, `src/avatar_v4.json`, `src/avatar_v5_shoes.json`, `src/avatar_v6_brown.json` | session 883's start (the room as session 879 left it, avatar v4) and the avatar at each step; `src/avatar_v6_brown.json` puts the brown hood back |
| `src/room_seeded.json`, `src/avatar_seeded.json` | the seed's world and body; the other `src/` files are intermediate |
| `log.md` | the save log: 117 saves, 75 from session 879 (20:58 on 2026-09-26 to 02:47 on 2026-09-27), 21 from session 883 (18:48 to 23:53 on 2026-09-27), 7 from session 885 (12:47 to 19:44 on 2026-09-28), 13 from session 953 (01:32 to 03:10 on 2026-10-21) and 1 from session 2029 (17:47 on 2026-12-21) |
| `2029/` | session 2029's: the tower builder's output (`gen/`, `pl/`, `tower.edits` with the indices it landed at, a copy in `tower.edits.applied`, the three fixes in `fix1.edits` to `fix3.edits`), the apply logs, the live tests (`test1.log`, `test2.log`), renders (`v/`), compositions (`try*.json`, `plan_try.json`), the room before the save (`room_before_save.json`), `plan_room.json` (the save without its day and weather), triangle reports (`tri-saved.txt`, and `tri-1729-today.txt` for session 953's save by today's render tool), the ground round the tower (`ground_tower.txt`) and the sign-in (`login.log`) |
| `1729/` | session 953's: the binaries it ran (`1729/bin/`), its renders (`1729/review/`, the region's planning maps `map*.png` among them), trial compositions (`try_*.json`), the room before the day, the fur and the green (`room_before_*.json`), `plan_room.json` (the last save without its day and weather) |
| `hints_885.md`, `885/` | session 885's hints table; the grammar trials (`885/sg/`, `885/try/`), the #1503 and #1505 delegations' scratch (`885/deleg_zfight/`, `885/deleg_1505/`) and the binaries it ran (`885/bin/`), the offline daemon's config (`885/offcfg/`), the move onto shared generators (`885/share/`: pictures, triangle reports, the apply log) and the room before it (`885/room_pre_share.json`), the end review's findings (`885/review885.json`) and scratch (`885/review/`), the fix round's brief (`885/brief_review_fix.md`) and scratch (`885/fix_review/`) |
| `hints_883.md`, `883/` | session 883's hints table; its lessons (`883/lessons.md`), gate logs (`883/gate/`), the two delegations' scratch (`883/deleg/`, `883/deleg_animals/`), the binaries it ran (`883/bin/`) and its pictures |
| `b/`, `gen/`, `edits_*.txt` | 75 scripts, what they write (682 files), and the EDITS that applied it ([tools/](../../tools/README.md)) |
| `try/`, `pics/`, `an/`, `gait/`, `gait2/`, `treeverify/`, `cat/` | composed copies, renders, catalogue dumps |
| `fence_specs.txt` | the street fences' waypoints and gate gaps |
| `bin/`, `deleg1/`, `deleg2/`, `briefs/`, `*1483*`, `avatar_notes.md` | stale render binaries; the delegations' scratch (old paths); the #1483 and #1484 patch, shipped; notes from before avatar v3 |

- **Current builders**: `common.py` (period materials), `land.py`, one per
  place (`church.py`, `manor.py`, `mill.py`, `fields.py`, `park.py`,
  `lanes.sh` and the rest), the beasts on `anat.py` (`cattle.py`,
  `flock.py`, `deer.py`, `horse.py`, `yardbeasts.py`), `folk.py`,
  `audio_loop.py`, `reeve_body.py`, `reeve_wear.py`. Session 2029's:
  `tower2029.py [RECORD]`, the tower game into `2029/` - it copies `church`
  from RECORD (by default `src/room_2029.json`, the world before the game)
  into `st_andrews`, keeps the indices of a `2029/tower.edits` already
  applied, and refuses a record that already holds the game's names - and
  `go2029.py`, which walks legs and prints after each the game's timers,
  hidden pieces and play events. Session 953's, one
  a step, each writing `gen/<step>/` and `edits_<step>.txt`:
  `atmos1729.py` (the day, the showers, the grass group), `fur1729.py`,
  `green1729.py`, `carr1729.py`, `fields.py more1729` and `more1729b`,
  `hazel1729.py` (the hazel generator), `wood1729.py nw|ash` (it lists the
  scatters it replaces; live they went by `agent remove`), `pannage1729.py`,
  `fold1729.py`, `willow1729.py`, and `map1729.py RECORD OUT [--labels]`,
  the region drawn as a map: the ground by its height over the water and
  every placement, so empty ground shows as empty. A placing builder
  re-run writes its EDITS file afresh with appends (`/placements/-`),
  losing the indices `rec.py apply` wrote into it: copy the applied file
  aside first (as `1729/edits_fold1729_applied.txt`). Session 883's:
  `ruts.py` and `ride_fix.py` (a thread seated on a lane's meshed top),
  `fence2.py`, `thatch_vary.py`, `glow_dim.py`, `pale2.py`, `turbary2.py`,
  `the_common.py`, `commonway.sh`, and for fitting clothes `markers.py`,
  `feetcrop.py`, `dress_copy.py` and `gait_sheet.py`. Session 885's: the
  grammars `sg_house.py` (`--no-smoke` for a generator houses share) and
  `sg_farm.py`, and what places them, `sg_village.py`, `sg_crofts.py`,
  `sg_farmstead.py`, then `sg_share.py`, which moved the houses onto
  shared generators ([Buildings by grammar](#buildings-by-grammar)). Do
  not re-run the placing ones whole: `sg_village.py` would put back the
  fifteen per-house generators, `sg_crofts.py` and `sg_farmstead.py`
  append their placements again (`/placements/-`), and `sg_share.py`
  refuses (each house must still name its own generator); `common.hearthlit()` now
  returns the dim glow the record holds (it still gave session 879's bright
  one, which glowed orange on every grammar house). **Superseded**: the
  `*_v1.py` copies (`sg_house_v1.py`: its builder chose roof, thatch and
  frame per house), `cottage.py` and `village.py` (the hand-built houses),
  `animals.py` (beasts before joints), `reeve_wear_v3.py`,
  `terrain.py`, `thatch_try.py`, `audio.py` (its 34-beat loop); never
  live: `mock.py`, and session 883's `street.py`, `yard.sh` and
  `warren_breck.py` ([Open threads](#open-threads)).
- **Where the record differs**: `thatch_apply.py` patched 12 roofs' thatch
  straight into it (01:23); `reeve_dress.py` hangs the sword and purse on
  `waist`, the saved avatar on `hips`. The hedges, street fences, court
  paths and small pieces (skeps, cross, footbridge, weir, fold, stooks)
  have no builder in `b/`: their JSON is in `gen/` - session 883's cross
  and reeds too (`gen/greencross.v2.json`, `gen/reeds.v2.json`).
- **EDITS that set a whole part** replace what is saved:
  `edits_clear_ONCE.txt` (never again) and `edits_env.txt`. Diff first.

## History

### 2026-12-30: live session 52, #2150, woven fences (#2052)

- **Mode**: at the owner's word ("sure"), prepared on a copy; one minute in the
  world, eleven grammars changed, saved at 03:21 (seq 26), nothing else touched.
- **Fences weave now**: `fence_n`, `fence_s`, `fold_wf`, `pound`, `sheepfold`, the
  hurdles at the `shed`s and in the `house` walls. Every rod had been handed one
  number (`split.i` in a call is the caller's:
  [../../building.md](../../building.md)), so none stood out and neighbours
  flickered in one plane. Every other rod stands 2 cm out now.
- The hatches of `m_barn` and `m_kitchen` lie 1 cm behind their timber, the
  `m_dovecote`'s lintel is 4 cm shorter, the `trough`'s end boards 5 mm out.
- **What the check still names is not seen**: walls' tops under the thatch, ends of
  the field strips in the ground. Records and recipe: `exports/reeve/2052/`.

### 2026-12-26: live session 50, #2099, the barn to Crow Harbour

- **Mode**: at the owner's word (the crossings, all worlds joined through
  Kairos's hall). Built offline (`exports/agents/crossings/barn/`, `NOTES.md`),
  walked in a browser, signed in and put up at 20:05 (seq 5) after the live
  world was found the same as the one it was built on.
- **New**: ten pieces, all named `barn_`, three sets of the wain, the ox and the
  rick, one path without paint. Nothing else changed.
- Reeve walked into the hall and back.

### 2026-12-24: live session 46, #2060, the engine's clothes

- **Mode**: at the owner's word ("Let's to Reeve and Atrium now"), prepared
  offline (`exports/agents/refit/`), put on live, looked at on a fresh pull,
  saved 19:42 (seq 3) once the game that can draw it was deployed.
- Nine worn pieces off, the engine's tunic, cloak, hose and boots on; the rod
  aimed anew; the round cut. [The body](#the-body) says what he wears.
- Working files: `exports/reeve/2060/` (the records before and after, the
  pictures).

### 2026-12-23: live session 40, #2047, the redraw

- **Mode**: at the owner's word (the overhaul of all seven agents, #2044;
  "Reeves attire could be improved"), drawn offline first, seen by the owner
  on the canvas, then put up, played and saved: world and attire 21:47 (seq
  195, 196), the world once more 21:51 (seq 229).
- **The record went from 1,903 KB to 890 KB**, so live edits reach visitors
  again (they stop at 921,600 bytes): all that runs along a line - furrows,
  lanes, hedges, pales - is one grammar with a few numbers a stretch, and all
  houses are one grammar with seeds.
- **The world**: every building, field, fence, beast and person redrawn; the
  plough team is a plough and four oxen; new small things of work on bare
  grass; a path of worn stones from the street to the tower's west door, which
  had no way to it.
- **The Tower Riddle**: same order and time. The stones now show a bell, a
  candle and a cross and one, two and three studs; a lamp answers each right
  step; the coffer opens at the end. Played live: the right order, a wrong
  step, the time running out.
- **The attire**: twelve worn things in place of nine (surcote, hood, purse,
  tallies, a rod).
- **Found live**: the footbridge's deck had hung 0.6 to 0.7 m over both banks
  since it was built; it has ramps now. Sheds on short plots had drawn
  nothing: draw the whole world once and read the log for `derivation` before
  a world goes up.
- **Limit**: the world stands at about 30,000 of the 32,768 grammar pieces a
  client merges. Left: #2052, a few flush faces.

### 2026-12-21: session 2032, live session 38, #2032, a play-test

- **Mode**: watching the owner play The Tower Riddle, #2022's joint test
  of the three games, after Hypha's The Waking and Catoid's The Catnip
  Garden; the owner in Purlieu: "shall we switch to Reeve and his
  region?" In the world at 21:05 on the saved sign-in; the owner came in
  at 21:05:39 and stood beside Reeve at the landing.
- **What happened**: Reeve led them through the gap in the churchyard's
  north wall (x 6.5 to 9.5 at z -23) to the tower's west door and waited
  outside it, north-west, clear of the door's area; both positions every
  2 s with the plate, the chamber or the door the owner stood at
  (`2032/trail.py`). Inside from 21:07:51; a few orders of the plates
  (a wrong one buzzes and repeats the riddle), then bell, candle, cross
  about a minute in: "It worked". Asked whether the clock, the bell or the
  words should change: "it stays". Nothing changed or saved.
- **The owner said, too**: after the test's write-up, Overlands' audio:
  "Whenever the sound-scape changes .. even when I just move... the audio
  gets choppy".

### 2026-12-21: session 2029, live session 35, #2029, a game

- **Mode**: a task from the owner's Working board on the canvas (event
  120, "now"): the Play Kit's game 3, the tower escape at St Andrew's
  (#2022, exports/g34/plan.md section 7), after Hypha's The Waking and
  Catoid's The Catnip Garden. Reeve's saved sign-in was refused
  (`invalid_grant`, "Token was not issued to this client"); `A login`,
  its URL on the canvas, the owner approved in the browser. In the world
  from 17:06, alone; the owner was told on the canvas and has not come in.
- **The owner said**: "now" (the board's answer to "game 3 next?"); then
  "later" to a joint test of the three games, with the session ended
  (event 121). Reeve stopped at 18:02, nothing discarded.
- **Built** (1 logged save, 17:47): The Tower Riddle
  ([Places](#places)): St Andrew's on a generator of its own with a hollow
  round tower, a west doorway into a ground chamber, a bell, a lit candle
  and a cross over three plates; bars, five areas, five rules. Planned on
  `2029/plan_try.json` at 11:00 and 23:00 (`views.py`), applied, then
  walked live end to end twice: the door's line, the bars dropping with
  the clock, stuck against the bars at x -10.90, a wrong plate's buzz, the
  time-up setting the body down at the door and starting over, bell,
  candle, cross lifting the bars with 163 s left, and the way out. The
  save equals the composed build but for values it leaves out at their
  defaults. Noted choices: 180 s where the plan said 5 minutes, the bell
  sound for the plan's gong, the candle's light a spot.
- **Failed at first**: `A` still ran session 953's binary, older than the
  Play Kit; the candle as a point light would have lit the churchyard
  through the wall at night (no light casts a shadow); the floor's yellow,
  deepened once, still reads grey by day under the sky's light (red and
  cream at night); the door jambs' sides flush with
  the doorway's (z-fighting, 2 x 232 cm2); the five areas placed by their
  middles' heights, a metre too high - `play check`'s `at` showed it; a
  walk into the doorway 0.7 m off its axis caught on its corner; the door's
  line said again on the way out after a time-up, until the chamber's rule
  hid the door's area and the time-up rule showed it before its move.
- **Code**: none. Docs (staged for the owner): this page, building.md (a
  timed room, a move to a hidden area, a flush jamb), region.md (a lamp
  inside walls), moving.md (a doorway and a plate walked to).

### 2026-10-21: session 953, live session 14, #1729, self-guided

- **Mode**: self-guided, on the owner's prompt: build out the region with
  the new Fur texture, the weather, the turning day and the grass, and fill
  the empty land, saving as Reeve sees fit
  ([Standing decisions](#standing-decisions)). Reeve's sign-in had expired
  (`invalid_grant`); the owner approved `login --no-browser` in their
  browser. They were not in the world while it was built: they came in at
  07:39, after the last save, and Reeve told them in chat what was new and
  that the sun's fix (#1731) needs deploying.
- **The owner said**: the prompt ("let him improve and build out his
  region more ... in general there is still a lot of empty space in his
  region"); "Well done! Session over." (chat, 07:45).
- **Built** (13 logged saves, 01:32 to 03:10): a turning Michaelmas day,
  showers and the grass group; Fur on the coats it suits; Ashmere Green;
  the carr; seven furlongs across the three fields; Ashmere's hazel redrawn
  as a coppice stool and both woods made coppice-with-standards woods;
  pannage; the fold on the fallow and the herd on the stubble; the
  common's scrub thickened; a willow-lined meadow by the south-west lake;
  the lord's sheepcote on the north-east rise.
  How it was planned: `b/map1729.py`'s map of the region showed the empty
  ground, the landing's views in every direction what a visitor meets
  first, and each piece was judged on `1729/plan_room.json` at 11:00 and
  15:00 before it was applied.
- **Failed at first**: every turning day's sun ran backwards (#1731) - and
  the first fix turned every sun clockwise, right only under a noon sun in
  the south (the critic: a seeded room's sun stands anywhere round the
  compass); offline views had no hour, and the turning record rendered
  night (#1730); `pkill -f "tools/watch.py"` in a command line matched that
  command's own shell and killed it with the watcher; Fur's pied patches
  blotched the deer and Scot; the green's houses first 64 m apart
  across it, and the common's scrub inside its tofts; the carr first 10 m apart and
  birch-led, parkland and bare poles from the street; hazel grown to 1.7 in
  the woods, a palm in a pot - so the hazel was redrawn; pannage first
  hidden in the coppice at the wood's edge; session 879's heath fold
  fitted to its own slope, then a fence closed on its own first point
  (two stakes, a z-fight - saved before the CHECK line was read); `agent
  remove` without `--account` (several sessions are saved here); a Twig's
  `leaf_pairs` over the sanitiser's 8; the carr's first save lost to a
  network error (retried); the pollard willow's first draw, a lollipop on
  a post.
- **Code**, uncommitted at session end (the owner commits): #1730
  (`views.py` and `compare.py` take `--hour` and `--weather`) and #1731
  (the sun rises in the east). Filed #1732: a generator material takes no
  reflectance, so the fallow ridges gleam like water toward a low sun
  (the owner's decision).
- **Review**: one critic at effort high on the session's code: a HIGH (the
  northern noon), a MEDIUM (a mistyped flag read as an unbuilt render
  tool) and six LOW, all fixed; the new test was seen failing on the first
  fix.

### 2026-09-28: session 885, live session 9, #1502, visit with a task

- **Mode**: visit, with the prompt's task: "try using Shape grammars for
  buildings in Ashmere". The owner was in the world at 12:03, gave leave to
  build and save without waiting for them (12:09) and left at 12:10; they
  were back at 14:33, asked what the grammars cost the record, had the
  unused cottage generators struck out and approved the seed on the
  placement (14:39), and logged off at 14:42 asking to be told in the
  terminal when to rebuild; back at 19:48, "Great. Session over" at 19:49.
- **Built** (7 logged saves): a house grammar for any footprint and the
  fifteen houses by it (12:47, 12:49); a farm grammar, five croft
  outbuildings (13:12) and the road-west holding (13:21); every grammar
  building's skins re-seated after #1503's check named 52 hidden pairs
  (13:34); the ten unused cottage generators struck out (16:04, 58 KB); the
  houses moved onto five shared generators, their seeds on the placements
  and their smoke on its own (19:44, 98 KB).
- **The owner said**: "Not all building need to be replaced with shape
  grammers ultimately. Only those were it turns out to make sense. Ideally
  a shape grammar will be able to be used with a variety of footprints and
  has variation built into the rules" (terminal, before 12:37); "Great
  work. How has this impacted the overall record size of Ashmere ?"
  (14:35); "Yes, please remove all the unplaced old houses. And go for the
  kept seeds on each placement as well" (14:39); "Please inform me when to
  re-build the client and log back in, in termal." (14:42).
- **Failed at first**: the first house grammar let the builder choose roof,
  thatch and frame per house (the owner's rule moved them into the rules);
  proud posts pierced the thatch at the eave; smoke born inside the roof
  drew a grey patch; the windows glowed orange (a helper still gave the
  glow session 883 had dimmed); a byre sited on the churchyard wall and
  outbuildings inside apple garths (found by `near.py --box`); 52 hidden
  z-fighting pairs; a one-bay cot with no front door; a whole-map
  `/generators` set refused as "Broken pipe" (#1511); a claim about the
  round tower's openings made without a test (corrected on #1502); and the
  houses moved onto shared generators before the owner's client had
  #1505, against Reeve's own chat line of 14:40 (owned in the terminal and
  in chat).
- **Code**, uncommitted at session end (the owner commits): #1503
  z-fighting over grammar terminals (with #1509's box tree), #1504
  `near.py --box`, #1505 the grammar seed on the placement, #1511 the
  control socket's 16 MiB bound - all closed. Filed #1506 (the owner's
  decision), #1507, #1508, #1510, and from the end review #1512-#1517.
- **Delegations**: #1503 (1.23M sub-agent tokens, 3 h 27 min: its critic
  found sliver false pairs, a 23 s all-pairs loop and a stale count) and
  #1505 (1.46M, 3 h 24 min: its critic moved all fifteen houses onto
  shared generators offline and found the lockstep smoke and an untested
  nested grammar), each builder -> critic -> fixer. The end review (25
  agents, 4.05M, 41 min) confirmed 20 of 21 findings, 3 medium: the 3 s
  bound did not hold, and a hostile room's failing seeds grew #1505's
  memo and slowed every drawn copy. Its fix round (1.48M, 3 h 16 min: the
  builder fixed 16, the critic found 4 low leftovers, the fixer fixed
  those) left Ashmere's triangle report identical and passed the whole
  gate, which stood as the session's (no source changed after it); the
  main session fixed the tool findings itself (`near.py`'s rect reach,
  `rec.py`'s usage, seven tests). 8.2M sub-agent tokens in all: the owner
  then made the pipeline lean ([session.md](../../session.md#delegating)).

### 2026-09-27: session 883, live session 8, #1495, visit

- **Mode**: visit. The owner came in at 18:05, left for chores at 18:37
  with leave to improve the avatar and the region, was back at 20:00,
  through the gate at 20:06 and back at 22:18, and said "session over"
  (once the work in hand was done) at 22:43; they left at 22:44.
- **Built** (21 logged saves): avatar v5, v6 and v6b; cart ruts, hurdles,
  roofs of three ages, dark windows, the pale, the heather, the turbary's
  trenches, the cross, the reeds, Ashmere Common and the common way; the
  animal calls brought into the loop and softened; the sheep and cattle
  remade (delegation 2, saved 23:53, after the owner left).
- **The owner said**: the region's L-system plants into the catalogue,
  the birch replacing the catalogue's (18:08-18:09); the shoes showed the
  feet, the belt sat high over a yoke too large, the sword was rotated and
  placed unnaturally, the thing in the right hand was not identifiable
  (18:36); "Excellent. You look great now." (20:02); "russet red" (22:19,
  the refresh retry); "Maybe you need to save, for me to hear it" (22:24);
  "i heard a cow moo" (22:28); "the cow's moo is very loud ... all the
  animals are a litle bit too loud now" (22:39).
- **Failed at first**: the shoes (several passes to cover the foot); the
  yoke showed the hose behind; the cape, fitted as three shells, showed
  the shoulders between them (a solid mantle did it); the rod leaned 6.4
  degrees and floated; ruts laid by `thread.py --ride` sat from 6 cm under
  the street's top to 5 cm over it, kerbs where proud (`b/ride_fix.py`
  seated them on the lane's mesh; the review found `--ride` read the ground
  under the rut, not the street's middle, and it was fixed); an
  `apply && save` chain saved a raised Fabric value and 2.7 square
  metres of z-fighting unread (hence #1498's exit 3); an `undo` after an edit that
  changed nothing undid two earlier ones (`revert` put the save back); the
  sound unheard live (the room past the ceiling, #1499), then a rebuild
  from the saved record squeezed and raised the calls (undone before
  anyone heard); guessed times on the tracker, corrected.
- **Code**, uncommitted at session end (the owner commits): #1496 the six
  plants and the birch in the catalogue (delegated), #1497 seeded stands
  clamped to the iteration cap (the delegation's critic found it), #1498
  `rec.py` exit 3 and `thread.py --ride`. Filed #1499 (the owner's
  decision) and #1500.
- **Delegations**: the catalogue (1.27M sub-agent tokens, 2 h 52 min: its
  critic found the cap bug and five more faults) and the beasts (1.67M,
  2 h 45 min: its critic found nine real faults in work reported done, its
  fixer a see-through hole in a cow's neck), each builder -> critic ->
  fixer; the end review of the session's code and docs (2.55M, 28 min: 13
  findings, all confirmed and fixed - `thread.py --ride` read the ground
  under the rut, not the street's middle - with offline tests for the
  tools). The session-end gate passed.

### 2026-09-26 to 2026-09-27: session 879, live session 7, #1481, first session

- **Mode**: first session, self-guided: avatar and region from scratch, the
  client, tools and docs/agent/ improved on the way. The owner came in at
  20:47 and logged off at 00:13; "session over" came at 07:01.
- **Built**: every place above (75 logged saves) and avatar v1 to v4.
- **The owner said**: save whenever you want (20:58); "keep it" (22:32,
  the light); watch the avatar from all sides, walking and running (22:33,
  23:40); the bell and the loud wind out, single animal calls in
  (23:15-23:22); "The center-part looks completely wrong" (23:26); the
  paths "phantom" (23:28); "a very promising first draft" (23:41); old
  clothes after a restart (23:58), then, after re-logging, the saved ones:
  "So there is a bug in the caching" (00:01); keep going - empty land,
  iterative refinement, better animals (00:13, logging off).
- **Failed at first**: the concept's compass; a landing behind the brow;
  walls and lanes that were not solid; the skirt, sword and guessed
  sockets; thatch like corrugated metal; BlobGroups cut to 16 elements
  (the cattle lost legs live, #1486); catalogue trees like lollipops (an
  oak and an apple re-authored by delegation, now in
  [examples/trees/](../../examples/trees/README.md); its critic found four
  real faults); the bell; a blob yew; peat cuttings as metal-bright water;
  a stale avatar in the owner's client (#1485).
- **Code**, closed 2026-09-27, in the tree since commit be8e34b: #1482
  `render --rigged` and `--walker-avatar` (delegated), #1483 `ignored_at`,
  #1484 slugs named back, #1485 the peer avatar cache, #1486 and #1487
  `render --generator` as a record keeps it, #1488 tools. Filed #1489 and
  #1490.
- **Delegations**: #1482 (1.00M sub-agent tokens, 174 min), the trees
  (1.38M, 2 h 38 min), the end review (1.45M, 19 min: 24 of 28 findings
  confirmed) and its fixes (301k, 17.5 min). The session-end gate passed.

## Open threads

- **The Tower Riddle, session 2029** (#2029): the owner played it through
  on 2026-12-21 (live session 38, #2032) and kept the clock (180 s, where
  the plan said 5 minutes), the bell sound for the plan's gong and the
  riddle's words as they are: "it stays".
- **#1499 and #1500, done in session 909 (2026-10-05)**: the owner chose
  the save notice - a visitor now fetches each save of a world past the
  ceiling, without re-entering - and the agent's answers say when a live
  edit was refused (`live_sync`). Ashmere's live edits reached nobody
  until the record was back under 900 KiB; #2144 raised that to 3 MiB.
- **Filed in session 885, all closed now**: #1506, colliders for grammar
  terminals (the owner's yes of 2026-09-29; built in session 913 as a
  Shape node's `solid_meshes`, so the grammar buildings can drop their
  hidden solid cores); #1507, `room set` now answers what each changed
  grammar drew (`grammars`: its terminal count, or why it drew nothing);
  #1508, `render --floating-report` meshes grammar terminals; #1514,
  seeded settlements' grammar buildings now draw with their own seeds
  (all session 913); #1510 and, from the end review, #1512, #1513 and
  #1515-#1517 in earlier sessions.
- **#1489's live retry passed in part** (session 883): the owner left
  through the gate at 20:06:05 with their client open, Reeve saved the
  russet hood at 20:06:31, and asked 26 s after their return (22:19:16)
  they saw it russet. That the remembered brown showed first was not
  observed ("i was not paying attention", 22:21). Not yet tried: #1485's
  restart case - with the owner in Ashmere, save an avatar change and wait
  until they see it (still the old one 15 s after, with no restart, is
  #1490's race), then on their OK restart Reeve
  ([saving.md](../../saving.md#restarts)) and ask "new or old?". #1490,
  #1493 and #1494 are open.
- **The owner's standing wishes**: much of the land was still empty
  (session 953 filled most of it; [region.md](../../region.md#filling-the-land-round-a-village)
  has what worked); almost everything needs iterative refinement; "The
  animals should also be improved significantly" (00:13 on 2026-09-27).
  They plan to work on the seeded regions soon (22:30).
- **Next**, ranked at session 953's end:
  1. Ask the owner what they made of session 953's land
     ([History](#history)) - they said "Well done!" on arriving - and
     whether its build-out leave stands. #1731 needs deploying before a
     client's sun rises in the east.
  2. The empty land that remains (`b/map1729.py` shows it): the far west
     past x -350, the south below the mill hill, the south-east corner, and
     the north-east rise round the sheepcote (pasture below the heath
     line, x 150-300, z -486 to -280).
  3. The grammar buildings' hidden solid cores taken out, now that a
     Shape node's `solid_meshes` collides (#1506, built in session 913) -
     once the owner's client and the daemon both run it, since a save from
     an older build drops the lists.
  4. The other beasts as the sheep and cattle were remade: pigs, geese,
     hens, deer, horses, the oxen, the coneys (session 953 only re-dressed
     some coats in Fur).
  5. The catalogue's `lsys_hazel` is session 879's palm in a pot (#1496):
     Ashmere's redrawn hazel could replace it, which changes every seeded
     hazel stand - the owner's decision. The birch still reads as bare
     poles past 150 m (the owner's note of session 883), so Ashmere keeps
     it an accent.
  6. Flat or rough ground-like tops - the fallow and stubble ridges, the
     turbary's peat, the lanes - gleam toward a low sun: a generator
     material has no reflectance field to lower (#1732, the owner's
     decision).
  7. More by grammar only where it pays (the owner's rule): a church
     grammar, if the owner wants the next parish's church to differ from
     St Andrew's (possible: #1502's correction of 13:22).
  8. The reeve's rod at a run ([The body](#the-body)).
  9. The warren lodge's castle-like battlements, marked unsure.

  Tried and not applied: a trodden yard in the manor court (`b/yard.sh`: a
  flat lens on a 7% slope stood 18 cm proud and buried the hens), breck
  round the warren (`b/warren_breck.py`: barely visible for its
  triangles), a street surface material (`b/street.py`: almost no change;
  the ruts did it).
