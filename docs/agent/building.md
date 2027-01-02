# Building

The agent edits its own world only. Edits are live for everyone at once and
kept only once saved ([saving.md](saving.md)).

## Three ways to build

- **A catalogue entry:** `A place <slug> --at X Z --yaw D`. Search with
  `A catalogue <words>` - it matches names AND descriptions, so search by
  material and mood (`corrugated`, `rust`, `scrap`, `salvage`, `plank`,
  `marble`) as well as by the thing (`garage`). The listing has no sizes:
  `render --catalogue-sizes <words>` sizes all its hits in one run (below).
- **A building of your own:** write a generator as JSON with
  `A room set /generators/<name> '<json>'`, then `A place <name> --at X Z
  --yaw D`. `place` takes a generator already in the record by its name.
  Every placement of one generator shares it: editing the generator changes
  every copy, and a catalogue entry placed twice is one generator - unless
  it holds a course gate, which gets a generator of its own each time (see
  "Courses and hunts").
- **A thing in your inventory** (#1855) - a gift you accepted, a build you
  stashed: `A place "<item name>" --at X Z --yaw D`, the name exactly as
  `A inventory` lists it. It lands as a drop from the Inventory window
  does: the item's tree is copied into `/generators` under its name and
  the stash keeps the item. `place` looks a name up in the world first,
  then the inventory, then the catalogue; `--inventory` asks the inventory
  alone, for an item whose name the world already holds. A different tree
  the world holds under that name is never overwritten: the item is kept
  as `<name>_2`, the answer's `adjusted` says so, and a second placement
  shares that same `_2`. A whole avatar or world item is refused with the
  verb it is for (`wear`, `load`); a misspelt name is answered with the
  names it could have meant (`cat_cottage` names "Cat Cottage").

`place` answers `placed`: `index` and `pointer` (`/placements/N`), `name`
(the generator's key) and `generator` (its pointer), `from` (`world`,
`inventory` or `catalogue`), `at` and `yaw_deg`. One that copied a tree into
the record adds `record_size`, and `live_sync` when the world is past the
live ceiling, as a `room set` does; a tree that alone would be a record past
what a save can write (900 KiB) is refused. Placed from the world while the
inventory holds a different tree by that name, it adds `inventory_differs`.

A placement can be bigger or smaller than its item: `A room set
/placements/N/size 15000` draws that one at 1.5 times, colliders and all
([region.md](region.md) has the details). `A placements` shows `size`
where it is not 1.

A path, a fence, a hedge, a row of trees or lamps: `A lay fence --points "0,0
12,0 12,-8"` lays one thing through those points ([region.md](region.md),
"Laid along a line").

A hill, a level place to build on, a river bed, a ramp or a bay in the
ground itself: `A shape add level --points "40,-12"` ([region.md](region.md),
"Shaped by hand").

Many catalogue pieces at once are a script's job: `render --catalogue <slug>
--dump` prints exactly the generator `A place` writes, so a script can set
it in `/generators` once and write an absolute placement per piece (a yaw
of b degrees is the rotation `[0, sin(-b/2), 0, cos(-b/2)]`, scaled) into
one edits file for `rec.py apply`. Eigen's 150-piece fringe went in that
way (session 956, `exports/eigen/b/fringe956.py`; [region.md](region.md),
"A city: the road network", has the rule that chose the spots).

An unplaced generator is kept but drawn nowhere: a safe place to try JSON.

Words go on a `sign` generator: its `source` is
`{"$type": "network.symbios.sign.text", "text": "Welcome", "face": "plain",
"align": "center", "color": "#2b2118", "size": 100}`. Only `text` is needed:
up to 200 characters, `\n` for a new line, twelve lines at most. `face` is
`plain`, `light` or `typewriter`; `align` is `left`, `center` or `right`;
`size` is percent of the largest letters that fit the panel, so words never
run off it - shorter text is larger text. An opaque sign paints its
`base_color` behind the letters; one with `alpha_mode` Blend shows the
letters alone, on whatever is behind it. Read back, the source is a
`sign.url` starting `https://words.invalid/`: the same words in the form an
older Overlands keeps when it saves (it shows the board bare). Edit the text
after its `#`, or write the plain form again. The catalogue has three pieces
ready: `signpost`, `message_board` and `paper_note`; each placed copy is an
item of its own, so set the words in its generator. A sign's other sources
are images (a URL, an uploaded blob or a profile picture). A sign is read
from a few steps away, so let the place itself say what it can: a glowing
thread to follow, a landmark in view.
`A undo` takes it out again.

## The JSON

The record's wire form, as the World Editor's Raw JSON tab shows it:

- Every decimal is a whole number of ten-thousandths (1.5 m is `15000`);
  rotations are quaternions `[x, y, z, w]` scaled the same way. A value with
  a decimal point is refused.
- A primitive:
  `{"$type": "network.symbios.gen.cuboid", "size": [x, y, z], "solid": true,
  "material": {...}, "transform": {"translation": [...], "rotation": [...]},
  "children": [...]}`. `solid` is required; it means "has a collider" -
  everything is drawn either way.
- **A solid lathe's collider is a hull**: the convex hull of its profile
  turned to 8 angles (`lathe_hull_points` in
  `crates/records/src/mesher/sweeps.rs`), so a waist fills in. A convex lathe
  drawn at `resolution` 8 with `smooth` false has its mesh's vertices at
  those same angles, so it is exactly its own collider. That is how Jink's
  Mound (an octagonal frustum of earth) gives a car what it shows; a
  rounder lathe is drawn up to 8% of its radius outside what the car rides.
- **A `smooth` lathe swings past its points** on a long straight run into a
  corner: the Cat Tree's 15 m trunk, its wall one long segment up to the
  summit's shoulder, bulged a 1 m drum out through its own summit deck (live
  session 20). Give a long wall a point every 2 m or so, or draw it with
  `smooth` false.
- **A lathe or a spine keeps its first 16 points** (`MAX_SWEEP_POINTS`, the
  sanitiser's): the rest are dropped, and `rec.py apply` counts the edit as
  adjusted. A cap profile of 21 stations that went out along its underside
  and back over its dome lost the top of the dome: Hypha's 28 lamp caps went
  live open at the top (live session 31). Resample a long profile to 16 in
  your builder, keeping its corners.
- **A `smooth` lathe costs about four times the triangles** of the same
  profile in straight stations: its spline cuts every segment several times
  over. A lamp's 0.8 m bell cap at `resolution` 16 drew 1,920 triangles
  smooth from 11 stations and 480 as 16 straight ones, and a troop of three
  Mycena fell from 6,048 to 1,728. For a small part seen from afar, sample
  the curve once in the builder and send it with `smooth` false.
- Kinds used so far: `cuboid` (`size`), `cylinder` (`radius`, `height`,
  `resolution` 3..128, axis along +Y), `sphere` (`radius`, `resolution` =
  icosphere subdivisions 0..6: 20 x (n+1)^2 triangles - 80 at 1, 720 at 5; `render --generator` prints the count), `torus`
  (`major_radius`, `minor_radius`; lies flat, axis +Y - a quarter turn about
  X stands it on its tread).
- `torture` reshapes a primitive: `hollow` (the bore as a fraction of the
  radius: a sphere becomes a shell), `profile_cut` `[begin, end]` (a sphere's
  latitude band: `[5000, 10000]` a dome, `[7500, 10000]` a shallow cap - a
  dish), `path_cut`, `taper`, `bend`, `twist`. Read `TortureParams` in
  `crates/records/src/pds/generator.rs` for the rest. `shear` `[x, z]` slides the part's
  top (its +Y face) along its own X and Z in metres, linearly with its own
  Y, at most 10 m: turned so its own Y runs along a ramp and its own Z
  points up, a cuboid sheared `[0, rise]` is a rail, a stringer or a ramp
  whose ends stand vertical, where a tilted cuboid's ends lean with the
  slope and leave wedges at every joint (Strata's ramp rails, the owner's
  idea, live session 25). A tortured part collides as the convex hull of
  its deformed mesh, so a sheared box's collider follows it exactly.
- **Children are placed relative to their parent's centre**, turned by the
  parent's rotation; the parent's `size` does not scale them, but its
  `transform.scale` does - a flattened root flattened a whole log into its
  soil bed. Work in absolute positions in a script and subtract the root's
  position last; a root with no transform (a tiny part hidden inside
  another) keeps every child's offset a plain world-frame one.
- **A part's scale is its `transform.scale`.** A `scale` key on the node
  itself is no field: the record drops it and `ignored_at` names it. Eigen's
  forecourt (session 956) drew four car canopies and four planter shrubs as
  round 1 m spheres until its helper put the scale in the transform.
- **A child does not follow its parent's `torture`**: taper, bend and bulge
  reshape the parent's own mesh only. The Understory's dead tree (40 copies)
  tapered its trunk to half width at the top and placed its limbs for the
  untapered radius, so its top limbs floated free of the trunk - the admin
  spotted it from the ground. Place anything "on the surface" of a deformed
  part at the deformed radius at its height (a lathe makes that easy: its
  radius at any height is yours to compute), and start a limb INSIDE the
  trunk, not at its surface.
- **An organic shape from many overlapping primitives wants a BlobGroup**
  (the admin's tip, session 878): one mesh from up to 16 soft shapes melted
  together, so the creases where spheres meet disappear.
  `{"$type": "network.symbios.gen.blob_group", "resolution": 12, "solid":
  false, "material": {...}, "elements": [{"shape": {"$type":
  "network.symbios.blob.ellipsoid"}, "position": [x, y, z], "rotation": [0,
  0, 0, 10000], "radii": [rx, ry, rz], "subtract": false, "blend": b}]}` -
  the shape is a `$type` object (`sphere`, `ellipsoid`, `capsule`, `box`,
  `cylinder`, `cone`, `torus`), `blend` is how far from contact an element
  starts melting in (metres x 10 000), `subtract` carves. Caps: 16 elements,
  `resolution` 8-48 cells along the longest axis. Its triangles grow with
  the grid, not the element count: a moss cushion of 6 ellipsoids was 512
  triangles at 12 cells, 888 at 16, 1,972 at 24 (the six separate spheres
  it replaced: 492) - measure with `render --generator` before scattering
  it thousands of times. Two kept: the Understory's moss cushions (six
  domed ellipsoids: soft mats, not a pile of pebbles; grid 12 at first,
  then 10 - 348 triangles, indistinguishable in world views, 555k fewer
  over 3,083 copies; grid 8 broke each mat into small lumps) and the
  Puffball plume (75 spheres regrouped as 8 blobs of 9-10 by height, each
  its own colour step; `blend` 0.55 of each puff's radius melted a string of
  beads into one rising column). The admin's next step was better still:
  drop the puffs that add nothing inside the mass and fit ONE blob - 16
  ellipsoids, one per height band (bands growing with height, as the column
  widens), each sized to the puffs in its band. Fitted straight up the
  middle it came out a smooth horn; each nudged sideways by a quarter of its
  radius round a 137.5-degree spiral, sizes varied +-15%, `blend` 0.38 of
  its radius, it billows and twists like rising spores - 1 part instead of
  8, the meadow 68k -> 27k triangles. Two blobs of 16 showed a lump where
  they met. A 41 m blob at the 48-cell cap has 0.85 m cells, so its thin
  base stays a wisp.
- **The generator's origin stands on the ground** at the placement's point:
  local y = 0 is the ground there. On dunes or a slope, sink walls about a
  metre below 0 so no gap shows under them.
- **A part can give off light** (#1921): `"light": {}` on any node is a
  warm lamp every visitor's client draws, lighting what stands round it;
  its colour, brightness, reach, a spot's aim and cone, dusk to dawn and a
  flicker or pulse are in [region.md](region.md) ("A node can give off
  light"). A light on a turning node turns with it, and on a sliding or
  swelling one moves with it. The catalogue's lamps,
  lanterns, torches and beacons carry lights already (#1923), so a copy of
  one brings its light along. Put a light on the part the eye reads as the
  lamp and make that part glow: a light on a flame hidden inside an opaque
  lantern reads as an unlit lamp beside its own pool, as nothing here is
  see-through but alpha cards (#1927, the owner's rule). An instance set's
  copies draw no light (nor sound, turn, slide or swell): a lamp meant to
  light stands in
  a placement of its own (Kairos's yard masts, live 22).
- **A face of a primitive can wear its own material** (#955) - the owner's
  way to end a log, not an extra part (live session 23): `"faces": [{"face":
  {"$type": "network.symbios.face.top"}, "material": {...}}, ...]` on the
  primitive; a cylinder's faces are `.wall`, `.top` (+Y) and `.bottom`. The
  face's material is whole, not a change to the prim's. Hypha's mossy logs
  wear the `LogEnd` texture (an alpha card: one round slice of pith, rings
  and bark rim, clear outside an outline 0.85-0.95 of the way to its edges)
  on both caps of their Bark-walled body. A cylinder's cap carries metre UVs
  from -r to +r about its middle, and a material maps them as `uv_scale` x
  (p + `uv_offset`), so `uv_offset` [5000, 5000] (0.5 m) at `uv_scale` 1
  puts the slice's middle on the cap's and its rim (r = 0.42 m) inside the
  slice: no hole. On a plane instead (the catalogue's woodpile), a card is
  one more drawn part.
- **A material's default base colour is an orange brown** (0.6, 0.4, 0.2),
  and the base colour multiplies the texture: a textured material left
  without `base_color` came out dark red, near black in shade (Hypha's log
  ends, live 23). Write `"base_color": [10000, 10000, 10000]` when the
  texture's own (linear) colours should show, as the Bark and Lichen
  materials in the Understory do.
- **The seams on a rounded box's edges are Box mapping's own.** A
  superellipsoid, a cuboid, a bevel, a wedge or a BlobGroup with no
  `uv_mapping` is already `Box` (tri-planar): each triangle takes the axis
  its normal leans into most, so a patterned texture jumps along a rounded
  edge where the axis changes. The owner asked to switch the Lichen Tors'
  stones "to Box" to lose those seams (live session 23); they were Box.
  `Spherical` ran over the edges without a seam but smeared the stones'
  flat tops ("Box is better"), and `Fit` laid a few flat bands across each
  stone. Check what a part resolves to before changing it: a revolved
  prim's default is `Fit`, the flat family's `Box`.
- **A turned shape wearing a tiling material wants Box.** A lathe with no
  `uv_mapping` is `Fit`: its texture goes once round it, so a Rock,
  DryStone or bark pattern stretches. The Catnip Garden's round stone, a
  Rock lathe 1.3 m across, was "very distorted" to the owner until it got
  `"uv_mapping": {"$type": "network.symbios.uv.box"}` (live session 37,
  "perfect").
- **Box mapping counts each face from its own part's middle**, so two
  parts side by side start their patterns in different places: on the +Z
  face u = x, v = -y, on the -Z face u = -x, v = -y (x, y from the part's
  middle), then `uv_scale` x (uv + `uv_offset`). A gate's lintel centred
  4 m higher than the wall panels beside it showed its concrete bands half
  a tile out of step, a seam on three sides (the owner, live session 25).
  To run a piece's texture on from a whole panel's, give it `uv_offset`
  `[xc, yp - yc]` (its middle at (xc, yc), the panel's at (0, yp)) and its
  -Z face, whose u runs the other way, a `side_nz` face override with
  `[-xc, yp - yc]` (Strata's `exports/atrium/b/shell_walls.py`
  `wall_parts`).
- **A `plane` needs its `subdivisions`** (0 for a plain quad): written
  without it, the room record fails to parse whole - the render tool
  panicked on `missing field subdivisions` for a generator with one card.
- **A part can turn** (#1604): `"spin": {"axis": [0, 0, 10000], "terms":
  [...]}` on any node but terrain, water or a road network. Every visitor's
  client turns the node, and everything below it, about `axis` - a direction
  in the node's own frame, after its rotation; leave it out for up - while
  `transform` stays the pose on record. Up to 4 terms, summed:
  `{"$type": "network.symbios.spin.constant", "rate": 300000}` (30 deg/s; a
  minus turns the other way), `.swing` (`amplitude` deg either side, one
  full swing every `period` s, starting `phase` deg in), `.wobble`
  (`amplitude`, `period`: a wander that never repeats a beat), `.roll`
  (`radius` m: turns with the part's own travel, as a wheel does), `.steer`
  (`gain`, `limit` deg: follows its parent's turning, as front wheels do;
  `"follow_yaw": true` reads that turning about the parent's own up - its
  yaw - so a part turning about a raked axis, a steering wheel on its
  column, follows the turn and not the vehicle's lean),
  `.speed` (`idle` deg/s plus `gain` deg per metre travelled forward: a
  propeller), `.lean` (`gain` deg per m/s^2, `period` s: leans against its
  carrier's speeding up and slowing down - 58400 is a real pendulum),
  `.wind` (`amplitude` deg: sways in the world's wind, the one its trees
  sway in) and `.vane` (`facing`, scaled like the axis - `[0, 0, 10000]` is
  the part's own +Z - the direction that turns to point downwind: a flag, a
  windmill's head) and `.opens` (`turn` deg, left out 95, `near` m, left out
  2.4: turned by so much while a visitor or a person who lives there is so
  near to the part's own place, and back behind them - a house door; put its
  origin on the hinge, hang the leaf, its boards and its handle under it, and
  let the sign of `turn` send it to the side nobody stands on; who has sat
  down or stood still for four seconds holds it open only from half as near).
  A room behind a door is dim by itself (#2174): every client feels how much
  sky each square metre under a solid roof sees, past the solid walls round it,
  so leave the panes of its windows and its door without a collider, and give
  it a lamp. The map has one number for each square metre, the lowest storey's
  that one can stand in (1.9 m high): a room over another, or over a space
  under the house that high, takes that one's light. For `.lean` and `.wind` a positive number means the part HANGS from its axis
  (its bottom swings), a negative one that it stands on it (its top moves);
  "forward" for `.speed` and `.steer` is the parent's +Z. A node turns
  about its own ORIGIN, so put the spin on a part centred on the pivot - a
  hub, an axle - stood unturned, and nest the blades under it. A turning part
  and everything under it has no solid collider. Everything stands still while
  the World Editor has a selection; deselect to watch it.
- **A part can slide** (#1935): `"slide": {"axis": [10000, 0, 0], "terms":
  [...]}` on any node a spin may sit on. Every visitor's client moves the
  node, and everything below it - its light and its sound too - along
  `axis` (a direction in the node's own frame after its rotation, as a
  spin's; leave it out for up), in metres whatever the node's own scale -
  though an ancestor's scale stretches it, as it does the node's place: a
  part inside a sub-assembly scaled 0.1 slides a tenth as far - while
  `transform` stays the place on record. Up to 4 terms, summed: `.swing`
  (`amplitude` m either side, one swing every `period` s, starting `phase`
  deg in), `.wobble` (`amplitude`, `period`), `.wind` (up to `amplitude` m
  when the world's wind blows along the axis, downwind positive, further in
  a stronger wind), `.bounce` (`height` m, one hop every `period` s, back on
  its place between hops; `phase` 180 is a whole hop) and `.belt` (`speed`
  m/s, a minus runs the other way; `length` m before it jumps back to its
  place; `start` m along the run) and `.waves` (`span` m, how long the part
  is: it lies on the water it is in, up and down with the drawn waves and
  leaning as they do, whatever the axis; still on dry ground; what the waves
  alone move stays solid, where it rests - any other motion takes a part out
  of the physics) and `.opens` (`by` m, left out 0.95, and `near` m as a
  spin's: a sliding door, a shutter that goes up). A buoy bobbing 0.3 m every 4 s is
  `"slide": {"terms": [{"$type": "network.symbios.slide.swing", "amplitude":
  3000, "period": 40000}]}`. A conveyor of four crates is four crates at ONE
  place, each with `{"$type": "network.symbios.slide.belt", "speed": 5000,
  "length": 40000, "start": S}` along the belt's axis and S 0 (left out),
  10000, 20000 and 30000: they ride as one stream a metre apart at half a
  metre a second, and each jumps back 4 m when it reaches the end - hide
  both ends of the run inside the machine. A belt's crates spaced along the
  run with no `start` jump back all at once and leave the run half empty.
  A `.roll`, `.speed` or `.lean` spin on a belt part, or on a part under
  one, feels the jump back as a lurch: keep them off belt parts.
  Distances are held to the tree's ceiling on a part's size, 100 m in a
  world and 16 m on a body. A slide reads the spin's clock and copy offset,
  so a spin's swing and a slide's of one period and phase peak together.
  Worked examples in the Catalogue: `carousel` (eight horses swinging on
  their poles, phases 45 degrees apart, on a turning top), `crate_conveyor`
  (six crates at one place on one belt, under a press whose bounce has the
  crates' interval for its period) and `gantry_crane` (three swings nested:
  gantry, trolley, hook); `render --catalogue <slug> --dump` prints each
  one's JSON.
- **A part can swell** (#1935): `"swell": {"weights": [0, 10000, 0],
  "keep_volume": true, "terms": [...]}` on the same nodes. Every visitor's
  client breathes the node's size, and everything below it with it. The
  terms sum to an amount, a share of the authored size (1000 is a tenth),
  and each of the node's own axes grows by the amount times its weight
  (0 to 10000; leave `weights` out for an even swell), never below a tenth
  of its size. `"keep_volume": true` makes the other axes give back what one
  takes: weighted up only, the part stretches up as it squeezes in - squash
  and stretch - and with equal weights it does not change at all. Up to 4
  terms: `.swing` (`amount` either side, at most 9000, `period`, `phase`),
  `.wobble` (`amount`, `period`) and `.wind` (up to `amount` in a gust,
  and further in a stronger wind - up to twice that - whichever way it
  blows). A mushroom cap that breathes every 3 s,
  squashing and stretching, is `"swell": {"weights": [0, 10000, 0],
  "keep_volume": true, "terms": [{"$type": "network.symbios.swell.swing",
  "amount": 1500, "period": 30000}]}`. The Catalogue's `gantry_crane` is a
  worked example: its hoist cable hangs from a hidden reel node whose origin
  is the cable's top, swelling `"weights": [0, 10000, 0]` with the hook's
  period and phase and an amount of the hook's swing over the cable's
  length, so the cable's end rides on the hook (`render --catalogue
  gantry_crane --dump` prints it). A cable centred on its own node needs no
  reel: slide it with the hook's term at half the hook's travel and swell it
  along its length by the travel over its length, at the same period and
  phase, and its top stays under the trolley while its foot rides the hook
  (Kairos's plate crane, tower cranes, gantries and body, live session 24,
  `exports/kairos/b/motion.py`).
- **Moving parts that read** (Kairos's workshop, yard and body, live
  session 24):
  - A hook over a working area travels UP from where it hung: raise its
    place by the amplitude, swing about it and shorten the cable by as
    much, so its lowest point is where it was - a build on Kairos's plate
    never meets it. A `bounce` would hop like a ball.
  - A gate on a slide is no gate. Its leaf never collides, and a `bounce`
    lingers at the top of its hop, so leaves parked open at their place
    stood shut across the yard's roads 59 % of each cycle while visitors
    walked through them. Leave gates still.
  - A long glowing plume reads as a solid spike, as nothing here is
    see-through but alpha cards: 7.4 m exhaust cones at emission 5 came out
    as white ice-cream cones. A short saturated core in the nozzle's ring
    (2.7 m, emission 2) reads as an engine firing; swell it along its
    thrust axis (weights 0.2, 1, 0.2) with a quick wobble for the flutter.
  - A slide's axis is in the node's frame after its rotation: a part stood
    up a quarter turn (a hook ring, a drum) slides sideways along a
    parent-frame direction written as it is. Turn the direction by the
    inverse of the node's rotation first.
  - A belt's rest place hidden inside an infeed box (both ends of the run
    in boxes) keeps its coincident crates out of the z-fighting check and
    out of sight; under Effects Off the belt then stands empty.
- **A slide and a swell are for looking at**, as a spin is: a sliding or
  swelling part and everything under it has no solid collider, both stand
  still while the World Editor has a selection, and an instance set's
  copies draw neither (nor a turn, a light or a sound). A visitor's Effects
  setting calms them: Reduced moves a slide and a swell half as far and
  runs a belt at half speed over its whole length - a turn keeps its
  motion - and Off holds all three still. A light or a sound
  on a sliding part moves with it: a lamp on a bobbing buoy bobs. The World
  Editor's Slide and Swell sections, under Spin on every part, set all of
  it, writing values already on the wire's grid.
- **Values the sanitiser clamps, not wraps** (each said only as an
  `adjusted_at`; Atrium's Strata, live session 25):
  - a spin, slide or swell `phase` over 360 becomes 360, the same as 0: the
    Works' 450 and 540 put staggered arms in step until set to 90 and 180.
    Write phases in 0..360.
  - a spin's constant `rate` is held to 1440 deg/s either way
    (`MAX_SPIN_RATE_DEG`): Atrium's drone props written at 1800 came back
    at 1440. Four turns a second already blurs a prop at 60 frames.
  - a Brick texture's `aspect_ratio` is held to 4.0: Strata's library
    shelves, book spines drawn as bricks at 5.0, came back as 4.0 (live
    session 26); a ChainLink's `cell_count` came back as 16 from 32, so a
    17 m fence panel draws diamonds about a metre across.
  - every primitive dimension, a world's as a body's, is held to at least
    1 cm: the Sump's 8 mm cable radii came back as 10 mm.
  - a BlobGroup ELEMENT's position is held within 100 m of its group's
    origin: two seedling rows written in world coordinates (z 157-161) under
    a group moved back by its own transform were pulled to z 100 and met,
    a z-fighting pair. Stand the group where its elements are and keep them
    as offsets.
  - `hollow` stops at 0.95, and a water node takes no `solid` (dropped as
    ignored, harmlessly).
- **Width for a walking body**: a person's capsule (radius about 0.2 m) drifts
  off a straight line as it walks; a 1.3 m lane past a conveyor's end, clear
  to a line check, stopped the live walk (Strata's Works). Keep 2 m or more
  on any way people should use, and check walks as a corridor, not a line.
- **A generator nests at most 16 levels** (`MAX_GENERATOR_DEPTH`,
  crates/records/src/pds/sanitize/limits.rs); the sanitiser drops what lies deeper and says
  so only as an `adjusted_at` ending in `/children`. A chain of animated
  joints runs out fast when each joint is a spin stub under a still stub
  for its rest turn: Kairos's giant arm (live 21) reached depth 18 at its
  fingertips and lost them on the first apply. Put a rest turn on the spin
  stub itself when the spin turns about the rest's own axis, give a joint
  with no rest pose one stub, hang caps and tips beside a segment's geometry
  rather than under it, and count the depth before applying.
- **A moving part must clear what it sweeps, not only where it rests**
  (Kairos's spaceship yard, live 21): a still render hid three faults the owner
  saw at once - crane loads hanging a metre off their hook rings and dipping
  into the structures on their slew path, two cranes at one height meeting tip
  to tip, and welding arms reaching through the hull. Hang a load from the
  ring it turns with as one joined chain, so it cannot drift off it; give
  cranes whose circles overlap different heights (the yard: 40, 60 and 68 m);
  and sweep every moving part over its WHOLE swing, every joint together and
  every pair of moving parts at every pair of angles, against everything in
  reach. The yard's sweeps (exports/kairos/b/yard_crane_pairs.py,
  yard_weld_sweep.py) found 2.1 m least clearance between cranes and kept the
  arms 0.12 m off the hull.
- **A spin on a body, and proving it** (Jink, session 955): `.steer` counts
  forward along its parent's +Z, as seeded vehicles are drawn, so a body
  drawn nose at -Z reads driving forward as reversing - give it a NEGATIVE
  gain, and check from above mid-turn (`render --driver ... --drive-keys
  "W@1.6 W+A@1.2" --drive-lead 2.2 --elev=80`) that the wheels point into the
  bend. A `.roll` on a round tyre and a round hubcap shows nothing: put a
  feature across the hub (a knock-off spinner bar). The sanitiser raises a
  spin's `period` under 0.5 s to 0.5 and a radius or a thickness under 1 cm
  to 1 cm. A still render cannot show a turn: film it (`render --world ...
  --frames 7 --fps 12.5 --keep-frames`, the clock advancing a frame a
  frame) and measure the part's change between frames against a still
  neighbour - a windmill's rotor changed 11 grey levels a frame where its
  tower changed 0.1. Restructure a placed piece for a spin from the record
  as it was before any spin (a re-run over a copy that already turns nests
  a second stub), and check `render --generator` draws the same box before
  and after.
- **`.wind` bends at the foliage's pace**, the room's `cloud_speed` times
  0.35 radians a second: a 2.4 s sway in the Understory's 7.6 m/s wind,
  right for a sign or a banner and a wag on anything tens of metres tall.
  A long `.wobble` rocks a big thing instead - the Understory's 40 m spore
  plume 3 degrees every 9 s, its 28-58 m Mycena under a degree every 10-13 s
  (#1712). To keep a collider under a turning part, cut the part: each
  Mycena stem split at its second point keeps a solid foot standing, and the
  rest - its points rebased to the cut, the cap nested under it, the spin on
  it - turns about the cut. Rebasing by translation alone draws the same
  shape while the spin stands still: check the `subject size` line of
  `render --generator` before and after.

Write buildings as a script that prints the JSON (every number derived from
a few named dimensions) and keep it: the same script rebuilds after a
restart and makes a fix one edit rather than twenty.

## Frames and yaw

`--yaw` is degrees clockwise seen from above: 0 turns a thing's front (its
local -Z) to world -Z, 90 to +X. Design a building with its door on local
-Z and give the yaw the door should face. With `t = -yaw` in radians, a
point `(x, z)` in the building's frame lands at

```text
world_x = at_x + x * cos(t) + z * sin(t)
world_z = at_z - x * sin(t) + z * cos(t)
```

Keep that as a helper and place everything else - dressing, fences - in the
building's frame through it.

**A catalogue piece's front is its local -Z as well**, so `place --yaw B`
turns it to bearing B, as it turns a building's door. Session 895 read three
from four sides in the world: the bleachers' seats, the owner monument's
screen and the floodlight mast's lamps all look along local -Z. This page
said the opposite after session 893 (front +Z, place at B + 180): two
bleachers set that way sat their crowd facing away from the Jump Line for a
day, the arrival saw their slatted backs and read them as solar panels, and
the scoreboard showed the arrival its blank back. Check every piece that
must face something once it is placed: `views.py` from four bearings 15 m
out (a `render --catalogue` sheet does not say which axis a tile looks
along).

## Materials

- **Ask for the texture you had to fake** (the owner, 2026-11-19: "I want
  all agents to contribute texture generator requests as they see fit
  during their work as builders"). The texture engine's crate keeps one
  standing issue for them: symbios-texture #30. When no generator draws
  what a place needs and you fake it - books as a stretched Brick,
  stacked containers as container-sized Brick cells, a lit facade as
  grammar panes - add a comment there: what it is for, the world and the
  place, what you faked it with (generator, settings, the builder file),
  and what the generator should vary. `cd
  /home/codewright/Workspace/symbios-texture && chainlink comment 30
  "..."` in one command (chainlink has no `--dir`). A builder sub-agent
  lists its requests in its report, and the main session posts them.
- **Borrow them.** Place a catalogue entry with the look you want (or find
  one in the record) and `A room get /generators/<slug>`: its `material`
  objects carry textures and weathering you would not guess. `undo` the
  place if you only wanted the material. The post-apocalyptic `scrap_wall`
  alone holds two corrugated rusts, rusted steel plate, grey plank and tyre
  rubber.
- A field left out takes its default (a roughness of 0.5 is the default and
  is dropped from what the world keeps).
- `uv_scale` is repeats per METRE of surface, whatever the part's size:
  `0.5` lays a 2 m tile, `6` a 16 cm one.
- **A texture's colours are multiplied by `base_color`.** Borrow a catalogue
  material with both set, as `straw_bales` has, and its 0.6 straw comes out at
  0.36: Catoid's nests read as mud until `base_color` went white and the colour
  stayed in the texture alone (LINEAR there, sRGB in `base_color`).
- Colour is the admin's call. Keep one material per visible surface; two
  shades side by side read as a patch, and the lighter corrugated rust read
  as "too bright and yellow" next to the darker one.
- **A texture has a shape of its own**: a `Plank` texture on a round trunk
  read as square tiles; `Bark` on a lathe runs its furrows round it unless
  `uv_rotation` is 90. A `Plank`'s boards run along U, stacked up V, and
  since symbios-texture 0.8 (#1388) its grain runs along them; before, it
  ran across every board, so a plank surface tuned by eye before then may
  read differently now. Surface detail belongs in a texture, not in extra
  nodes: the `Lichen` texture made lichen-crusted granite where 200 disc
  patches read as polka dots ([region.md](region.md), "Backdrop").

- **Checks and stripes are an `Encaustic` checkerboard**: `"pattern":
  "Checkerboard"`, `scale` 2 (cells a tile), `color_a` and `color_b` the two
  colours (LINEAR), `grout_width` 0.02 and `color_grout` one of them; the
  squares are then `1 / (2 x uv_scale)` metres. One cuboid is a chequered
  start line or banner, and one flattened spine along a bend is a red and
  white kerb (session 893's circuit). Its `glaze_roughness` caps at 0.15.
- **Leaves, panels and house fronts** are three more textures, written as the
  `source` of a `Referenced` one: `"texture": {"$type": "Referenced", "source":
  {"$type": "network.symbios.sign.texture", "kind": "foliage", "leaves": 20}}`.
  Only `kind` is needed. `foliage` is a hedge, or a wall grown over: `leaves`
  end to end across a tile, `leaf_width`, `fingers` (1 a plain leaf, 5 ivy),
  `hang` (0 every way, 1 all down), `cover`, `color_deep`, `color_leaf`,
  `color_accent` with its share `accent`. `panel` has a `style` (`enamel`,
  `hull`, `container`, `tech`), `across` and `down`, `ribs`, `rivets`, `lamps`,
  `hazard` stripes and its colours. `facade` is a whole front with `bays`
  across and `storeys` up, one tile of it, `lit` the share of rooms with a
  light on; give its material `emission_color` white, `emission_strength` 2 and
  `dusk_to_dawn` and the rooms light up at night. Colours are LINEAR. Read
  back, the source is a `sign.url` starting `https://texture.invalid/`: the
  form an older Overlands keeps when it saves (it shows the plain
  `base_color`, so set that to the texture's rough colour in sRGB; here the
  texture alone carries the colour and `base_color` does not tint it).
- `uv_rotation` turns a texture with its relief: a board or a slate turned by
  90 is still lit from the side the sun is on.
- **A texture field outside its envelope is pulled in, and the answer says
  so** (`adjusted_at`): a Fabric `thread_count` of 6 became 8, its floor, on
  every fence panel (session 883). The render tool keeps a record as a
  fetched one is kept, so an offline picture already shows the pulled value;
  write the kept value into your builder so the next run is what you saw.

## A building in few parts

Session 879 built a village of about 1300 (eight houses, a church, a manor
court, a post mill) in about 13 parts a house, because a browser pays per
part ([region.md](region.md), "Planting: scatters"). What did it:

- **A whole roof is one cuboid.** A `torture` `taper` of `[0.99, 0]` pulls
  the top of a cuboid to a ridge along its local Z: a gable roof. A second
  taper, `[0.99, hip]` with `hip = 1 - ridge length / roof length`, shortens
  the ridge: a hipped roof, the thatched cottage's shape. The sanitiser keeps
  a taper at most 0.99 (a 1 % ridge, invisible) - write 0.99, or every set
  answers `adjusted_at`. A gable wall under a gable roof is the same shape in
  the wall's material, 2 cm inside the roof.
- **A thatch reads thick at the eave** with a band under the roof: a flat
  cuboid 0.3 m deep, 1 cm inside the roof's bottom edge, in the same thatch
  (the tapered sides alone come to a knife edge).
- **A texture can draw the structure.** Timber framing: a `Brick` texture in
  stack bond (`row_offset` 0), a wide `mortar_size` (0.13) in dark oak and
  daub-coloured bricks - posts, rails and panels on ONE wall part. Its
  `aspect_ratio` runs the other way from its name: a tile draws `scale` rows
  and `round(scale x aspect_ratio)` columns (at least one), and a tile is
  square in metres, so unturned (`uv_rotation` 0) under 1 is FEWER columns
  than rows - panels wider than tall (`scale` 4, `aspect_ratio` 0.5: 4 rows,
  2 columns, each panel twice as wide as it is tall) - and over 1 gives the
  tall panels of close studding (2.0: 4 rows, 8 columns). Flint rubble:
  `Cobblestone` with dark `color_stone`, pale `color_mud` (the lime mortar)
  and a wide `gap_width` (0.22), about 10 cm stones (`scale` 8 at
  `uv_scale` 1.3).
  Furrows, woven wattle: a `Thatch` texture's parallel straws in soil or
  hazel colours, `layer_count` 2 (its minimum) with `layer_shadow` 0 to lose
  the courses. On a spine the straws run ACROSS its length; `uv_rotation` 90
  turns them along it. On a roof, `uv_rotation` 90 runs the straws down the
  slope (unturned they read as planks) - and turns the texture's shadowed
  courses down the slope with them: at `density` 18, `layer_count` 10,
  `layer_shadow` 0.7 every Ashmere roof read as corrugated metal from the
  street. Four variants tried on the real houses (session 879): `density`
  9, `anisotropy` 12, `warp_strength` 0.35, `layer_count` 4, `layer_shadow`
  0.15, `normal_strength` 4.5 at `uv_scale` 0.9 reads as straw; courses
  left across the slope (`uv_rotation` 0) read as wooden shingles.
- **Four textures draw what once took parts** (symbios-texture
  0.8, #1574). `RoofTile`: clay barrel or pan tiles - `barrel` 0 a pantile's
  wave, 1 Roman, Spanish or kawara caps over pans, `glaze` 1 for a glossy
  kawara; V runs down the slope, as an image does, so mind `uv_rotation` on
  a roof part. `LogWall`: round logs with chinking - a cabin wall in ONE
  part, `uv_rotation` 90 for a palisade's upright logs, `bark` the share
  still in bark. `DryStone`: irregular unmortared stones with deep dark
  gaps - field walls, folds, terraces (`Ashlar` is the cut, mortared one).
  `Fur`: drawn strands hanging down V - `curl` 1 is a sheep's fleece,
  `patches` with `color_patch` a Holstein's or a piebald's markings - for
  beasts, and for garments: the Body tab's texture picker offers all four.
  Sheet a lineup before choosing a scale. A coat already in `Moss` keeps
  its palette as Fur: Moss's deep colour as `color_root`, its tip as
  `color_tip`, so dark legs stay dark (`exports/reeve/b/fur1729.py`). Fur
  wins on a long or crimped coat - a fleece in locks (lift its root half
  way to Moss's dry colour, or the undercoat greys it), bristles, a
  glossy short hide - and loses on a speckled one: Moss's fine speckle
  made a fallow's spots, a dapple grey and a hen's flecks, where Fur's
  `patches` came out as large blotches (session 953, judged close, Moss
  beside Fur).
- **Borrow a texture's field names from upstream**, not from memory: the
  `Moss` colours are `color_deep`, `color_tip`, `color_dry` - a guessed
  `color_base` was dropped without a word and the yew kept the default green;
  since #1483 `room set` and `avatar set` answer `ignored_at` with each such
  key's pointer. The mirrors are generated from
  `symbios-texture` (`~/.cargo/registry/src/*/symbios-texture-*/src/<name>.rs`).
- **A small free-standing thing shows its root.** The 5 cm solid root
  `wire.solid_root` makes is hidden inside a building's walls, but under an
  animal it drew as a coloured dot at its feet. A thing with no solid part
  needs no solid root: give it a 1 cm one in the ground's colour.
- **A wall that is not `solid` is walked through.** Every part is drawn
  whether or not it is solid; only a solid one collides. Ashmere's first
  builds were all `solid: false`, and a visitor walked straight through the
  houses, the church and the barn. Make the walls, plinths and towers solid
  (roofs, hedges and small props can stay drawn only), keep the generator's
  root solid ([region.md](region.md), "a gateway must be proven"), and prove
  it by walking at a wall: `walk-to` through it ends `stuck` a body's radius
  short of its face. A solid fence (`tools/fence.py --solid`) keeps people to
  a street and its gates.
- **Animals are built by their joints.** A body of ellipsoids on four
  straight capsules read as a sheep from far off, and the admin's verdict
  was "the animals should be improved significantly". What made them read
  up close (session 879): each leg a chain of truncated `cone` elements
  from joint to joint (shoulder, elbow, knee, fetlock, hoof; hip, stifle,
  hock), each cone narrower at its lower end, so the knee and the hock are
  where two cones meet at an angle - the cow's hind leg zig-zags as a real
  one does; hooves a dark cone of their own; a head built in its own frame
  (poll to muzzle) so one head can hang grazing, alert or lying; horns,
  ears and a tail as small chains; bony hips and pins on a straight back
  line for cattle. Poses are separate generators (graze, head up, lie:
  belly spread on the ground, legs folded, one hind leg out), several
  scatters over one pasture. A scatter's copies do not avoid another
  scatter's, and a small circle bunches them body into body: set a few
  resting ones by hand, outside the grazing circle.
- **A BlobGroup keeps 16 elements; the rest are dropped.** A whole cow in
  one group was 34 elements: the world kept the body and drew no legs, no
  head, and said so only as `adjusted_at` naming `/generators/cow/elements`
  (a whole list named there means it was cut). Group by place and colour,
  16 or fewer each: body; legs and tail (three cones a leg - a small box, so
  fine cells: in a whole cow's 4 cm cells a 9 cm cannon came out a post);
  head and neck; the dark (hooves, nose, eyes); horn - 5 parts, 7-8k
  triangles a cow. A Norfolk Horn sheep is fleece, black (head and two cones
  a leg) and horn: 3 parts, 3,700 triangles. Make the builder refuse a
  group past 16 (an `assert`), and read each group's triangles on its own:
  a horn group's small box at 36 cells was 2,300 triangles, at 18 it is 400
  and reads the same. `render --generator` now draws the file as a record
  keeps it and names the cut (#1486); before, its sheets showed the whole
  cow.
- **A BlobGroup meshes on a grid over the box round every element's
  bounding sphere**, padded by the largest blend: a cell is that box's
  longest side over the `resolution` (8 to 48), and what is thinner than
  about two cells melts away. The sphere is generous - a box's is its
  half-diagonal, so a 9 m box reaches 4.5 m out on every axis, up and down
  too - and long elements far from the group's middle make the box, and so
  every cell, much larger than the shape drawn. Session 883's turbary rim -
  four 0.45 m wide turf baulks round a 9 m peat cutting, as one group -
  drew nothing at resolution 18 and needed 0.8 m wide boxes at 48 to show;
  boxes blended where they meet at the corners swelled into knobs. A long
  thin thing is a spine or a cuboid, not a blob.
- **Folk at their work, built the same way**, read as people from 15 m and
  give a place its life: a shepherd leaning on his crook at the flock's edge,
  a woman with a bucket at the well, the ploughman at the handles and a boy
  with a goad by the lead oxen, the smith at the anvil, a steward at a table.
  Four groups a figure: clothes (a cone skirt from waist to hem - knee for a
  cote, ankle for a kirtle - a chest, shoulders, sleeves as two cones an
  arm), skin (face, neck, hands), legs and shoes, a hood with its cape or a
  headcloth; what they hold is a fifth (a thin staff as a plain `cylinder`:
  a 4 cm blob cone broke up on a 1.7 m group's cells). Stand each where its
  work is and turned to it, and the scene explains itself; about 8k
  triangles and 5 parts a figure.

## Buildings by shape grammar

A `network.symbios.gen.shape` node derives a building from a CGA shape
grammar (the `symbios-shape` crate: its README under
`~/.cargo/registry/src/*/symbios-shape-0.4.1/` lists every op, and
`src/world_builder/shape.rs` is how the world draws one). Session 885 raised
Ashmere's sixteen peasant houses from one grammar and its farm buildings from
a second (`exports/reeve/b/sg_house.py`, `sg_farm.py`, and `sg_village.py`,
`sg_crofts.py`, `sg_farmstead.py` placing them): read those first, they carry
every trap below in their comments.

**Seventy-two street grammars to read** (#1598): every theme's street
house, long block and low building is a `.cga` file,
`crates/catalogue/src/items/<theme>/street_{house,block,low}.cga`, each written to
one set of conventions (`crates/catalogue/src/items/street/`'s docs): inset
facades, windows that are real openings with a room behind them, party
walls, a door up a step, `Pick`s for what the whole building must agree
on. Place one as any catalogue entry (`A place medieval_street_house ...`);
it stands at its kind's own fit. Their builders met traps worth knowing:
a rule defined twice silently keeps only the later definition; a `when(...)`
guard holds no nested parentheses (`when(a && (b || c))` does not parse:
write two guarded alternatives); a `Split` whose `~1` part comes to zero
size fails the derivation; a `Repeat` floors its count, so size it against
the width it is given; and a flat face is drawn as a 1 mm slab, so a roof's
gable end lying in a wall's face z-fights with it.

**Use one where many buildings share a kind and differ in size and
detail**, the owner's rule (2026-09-28): "Not all building need to be replaced with
shape grammers ultimately. Only those were it turns out to make sense.
Ideally a shape grammar will be able to be used with a variety of footprints
and has variation built into the rules." A street of houses, a farm's sheds:
yes. A one-off (a round-towered church, a barn whose wagon porch needs the
main eave cut) is quicker and better by hand.

- **The builder gives a footprint and a seed; the grammar decides the rest.**
  Size-driven choices with `when(scope.x < 8.6)` (a cot is mud-walled),
  chance with weighted variants (`70% A | 30% B`), and a choice the whole
  building must agree on with `Pick("key") { ... }`. A Pick is drawn from the
  seed and the key alone, so every Pick of one key must carry the SAME weight
  list: the house grammar picks its roof in `RoofSlot` and again in the end
  walls (a gable end's skin runs up to the eave line, a hip end's stops
  short), and a different list there would disagree. A first version that let
  the builder choose the roof, thatch and frame per house was the wrong way
  round.
- **A grammar draws a part a material** (#1578): a Shape node's terminals
  that tile their material are merged into one mesh for each material, and
  their textures run on across the pieces' edges - a coursed wall built of
  bays and storeys reads as one wall. A window card, a turned shaft and a
  material only one terminal wears are still a part each, and so is every
  part in a see-through coat: the airlock's needles of ice came to 956 parts
  in one, to 157 in a plain coat (#2099). Before #1578 every
  terminal was a part, drawn every frame: a framed house came to 58-69 parts,
  a mud cot 26-41, where the hand-built cottage was 14; the castle of that day
  went from 4,137 to 110 (today's draws more, as every turned tower part is a
  mesh of its own). Triangles cost little (a house 280-790). `render --generator`
  prints both; `--triangle-report` counts a grammar's parts merged, as the
  game draws them while the world is under the bound below. A merged mesh
  is one per building variant, shared by every copy, so a seed of its own on
  each of many copies costs memory as well as variety: a world's merged
  meshes stop at 32,768 terminals in all (about 40 MiB on the GPU and as
  much again in memory, some sixteen castles), its placements judged in order, and
  a variant past that draws a part a terminal again, which the report does
  not count.
- **One generator per footprint, the seed on the placement.** A grammar
  generator is about 10 KB, 6 KB of it the grammar text. An absolute
  placement's `seed` (#1505, the owner's yes, 2026-09-28; a decimal string,
  as on the node) replaces the seed of every Shape node in its generator, so
  the buildings of one size share one generator and each draws its own. The
  footprint stays on the generator (another size is another generator), and
  scatter and grid placements draw the node's own seed. Session 885 moved
  Ashmere's fifteen houses onto five this way (`b/sg_share.py`, 98 KB less),
  and met three traps. The placement's seed reaches only the grammar: a
  particle emitter in the generator (the hearth smoke) keeps its own seed, so
  every house of a size smoked in step until each emitter became a generator
  of its own, placed with its house (`smk_<n>`) - moving a house in the
  editor now leaves its smoke behind. A client or daemon without #1505 draws
  every copy as the generator's own seed draws it and drops the placements'
  seeds on a save: give the shared generator its first building's seed, so
  an old client draws at least one of them right. And to prove such a move
  changes nothing, read the per-placement rows of `render --triangle-report`
  (they honour the seed) and diff the trees with the seeds set aside: two
  renders of one record differ by themselves (a control pair of `views.py`
  sheets differed in 696,547 pixels), and a saved record leaves out every
  field at its default
  (a Stucco texture's seed 13, a Plank's count 5), so compare what the
  sanitiser keeps, not what a builder wrote.
- **A grammar's terminals collide only where you list them** (#1506, the
  owner's yes of 2026-09-29): a Shape node's `solid_meshes` lists the mesh
  ids (the strings of `I("...")`) whose terminals are solid, as
  `round_meshes` lists the turned ones - `"solid_meshes": ["Post", "Roof",
  "Wall"]`, kept sorted (written out of order, `adjusted_at` names it).
  Each such terminal collides as the box of its scope, whatever
  its mesh draws: a column as the box it is turned in, a gable end as the
  rectangle round its triangle, a face split off flat (a wall of
  `Comp(Faces)`, a roof's slope) as a slab 1 mm thick. Leave a doorway, an
  open front or a gable end off the list and a body passes through it.
  Empty (the default), nothing of the grammar collides. So a grammar
  building needs no hidden solid core any more, with two traps: a visitor
  on a build older than #1506 walks through its walls, as through every
  grammar building before, and a SAVE from such a build - the owner's or
  an agent's - writes every Shape node without the list, as it drops a
  placement's grammar seed (#1505), leaving every building walk-through for
  everyone. Keep a building's core until everything that saves the world
  runs #1506; the old way is a primitive core with the grammar's skins 1 cm
  proud of it (a walk into a cot stopped 0.28 m from its wall).
- **An inside is an inside only where it is solid.** The player's camera comes
  in under a roof (#2109) when something solid is overhead within 30 m and
  stands in at least 7 of 8 ways round, felt from the body's middle at 25
  degrees up. So make the roof and the walls solid, and no rule has to hide a
  roof for whoever is under it. A wall nobody sees stands where the drawn one
  does, slanting where that slants: the lens keeps off what is solid, and an
  upright slab behind a round lining lets it slip out through the lining.
  A door that opens (`.opens`) brings the camera in as well (#2174): once it
  shuts behind somebody the camera stands on their side of it, so a room with
  windows all round needs no rule either.
- **Who walks in has to get up to the door.** A person steps up 0.4 m, and a
  kerb right before a riser counts as one step with it. A house placed larger
  than it was built has larger steps: a seeded world draws its landmark at up
  to 1.755 times its size, where steps of 0.17 m before a door still serve and
  steps of 0.24 m do not. On a slope more of them come out of the ground, so
  let them go down below the house's own ground.
- **Two passes over one face.** `Comp(Faces)` hands each face out once; for a
  second pass (a step under each door, the skins under the frame), split a
  zero-height row off a band (`Split(Y) { ~1: Plinth | 0.001: StepRow }`),
  `Comp` that row's faces and `Size` them back to full height. Repeat the same
  splits in both passes so the bays line up: `Repeat` lays
  floor(length / tile) copies and stretches them, and an index for the door
  (the second bay, the first when there is only one) must hold for any count.
- **Proud timber pierces the roof at the eave.** A roof springs at the eave
  line and falls outward, so a post 4 cm proud of the wall reaching the eave
  line pokes through the thatch (small dark marks along the slope). Stop the
  frame a tuck under it (0.10 m), and a 1 cm proud skin 3 cm under it.
- **Skins meet other faces in hidden planes**: #1503's check named 52 pairs in
  the first houses - skins' undersides in the plane of the sills' and posts'
  at the plinth top, and under a hip the long and end skins' tops in one plane
  over each corner. Start a skin 5 mm over the band's foot and stop a hip's
  end skins 6 mm short of the long ones.
- **A hip roof's panels are flat, two-sided faces** (triangle and trapezoid
  profiles; `Extrude` does not thicken them). The eave's thickness comes from
  `fascia=`. A gable's slopes are rectangles and can be extruded into slabs
  (`Extrude(0.25)`): verge and eave then show the thatch's thickness, and the
  slabs meet 0.25 / cos(pitch) over the apex, so raise the ridge to cover them.
- **A grammar has no trigonometry.** `Roof(..., height=h)` takes the rise
  itself; derive it from the footprint (0.72 of the width, about 55 degrees)
  so the builder can compute it too - it needs the ridge's height for the
  smoke. A particle emitter a metre inside the roof drew a hard grey patch
  where each puff's billboard was cut by the thatch: emit at the ridge's top.
- **Parser rules that cost a render each**: `else:` is refused once the
  weights already sum to 100%; a `Pick` choice is a rule call, never a
  sequence of ops (name a rule for it); keep split slots to rule calls too.
- **What a box grammar cannot do**: cut one roof where another meets it. A
  barn's wagon porch needs the main roof's eave interrupted where the porch
  passes; a grammar can only lay the porch's roof into the main roof and leave
  the eave running across the porch's mouth at head height.
- **Check a site by its footprint, not its centre**: `near.py --box L,W,YAW`
  ([tools/](tools/README.md)) found a cart lodge's end 3.3 m inside an apple
  garth that the point reading passed.
- **A helper can drift from the record.** `common.hearthlit()` still returned
  the hearth glow session 883 had dimmed in the record, and every grammar
  house's windows glowed orange - diff a helper's output against the record
  before building on it.
- **`split.i` in a call is the caller's number.** `Repeat(Y, .1){Row(split.i)}`
  hands every rod the number of the piece around the `Repeat`, one and the same:
  Reeve's woven fences were to have every other rod stand out and had none, and
  flickered. Read `split.i` inside `Row`, or hand it on from there
  (`Row-->Rod(split.i)`).
- **A grammar can light a texture's windows.** The Cyberpunk towers'
  glass is a stack-bond `Brick` (cells the panes, mortar the frames,
  `crates/catalogue/src/items/cyberpunk/facade.rs`), and neither the texture nor
  `emission_strength` - which lights frames and panes alike - can light one
  pane and not the next. A Shape node laid over the glass prim, its
  footprint the prim's plus 1.5 cm a side, `Extrude` to its height and
  `Comp(Faces)`, can: `Repeat(Y, floor)` and `Repeat(X, panel)` on each side
  face, then a lit 1 mm card inside the frame on some cells (`40% Pane |
  60% NIL`). Read the grid off the prim's material - the tile is `1 /
  uv_scale` metres, `scale` rows and `scale x aspect_ratio` columns to a
  tile, the frame `mortar_size` of a cell each way (texture defaults 4, 2,
  0.05) - and give each `Repeat` its size less half a millimetre: the
  stored `uv_scale` is rounded, so 96 m of 3.2 m floors reads 30.01 and a
  `Repeat` floors its count. Leave dark a face whose middle stands inside
  another part (probe a few mid-storey points, never at a floor edge where
  a balcony slab stands). Eigen's Isoline lit 1,155 panes on 20 towers this
  way, each tower's placement seeded so copies differ
  (`exports/eigen/b/windows956.py`, session 956).

The loop: a survey sheet of seeds or footprints first (`render --lineup
a.json,b.json,...` - a row a building, four sides each), then the village
composed into a copy of the record and seen from where visitors stand
(`compare.py`, `views.py`), then apply, read `z_fighting` (and
`z_fighting_unchecked`), look live, walk into one, save.

## Sizes, footprints, clearances

- `catalogue` gives no sizes, but the render tool does. A search's hits in
  one run (#1466): `render --catalogue-sizes <words>` sizes exactly the
  entries `A catalogue <words>` lists (no words: all of them, about 3 s)
  and prints one JSON object, `entries` of `{slug, name, size, from, to}`
  in metres from each entry's origin, and `unsized` of `{slug, why}`. One
  piece (#1448): `render --catalogue <slug>` or `render --generator
  piece.json` prints the same box as `subject size X x Y x Z m (x, y, z),
  from [..] to [..]` before it renders. Size every piece before arranging
  it, then compute its box in your building's frame. A small script that says "which
  of my walls does this cut" pays for itself: in the live garage the yard
  junk cut 13 cm through a side wall, invisible from the front.
- **Find what floats before a visitor does** (#1477): `render --world <DID>
  --world-record room.json --floating-report` (under a second) meshes every
  part of every placed generator and names, by pointer, each part that
  touches nothing that holds it (class `a`: a limb off a tapered trunk, a
  lantern past a shelf's edge) and each part meant to rest on the ground
  that hangs over it where the real ground falls away (class `b`: small
  puffballs 2 m up on a meadow's downhill side, a 12 m root lying level over
  a slope). Session 878's sweeps of the Understory found 34 real rows
  the eye had missed across five sessions - the admin had found three by
  walking round. Run it after every build that spreads over ground, and fix
  a class-b part by laying it on `--terrain-report` heights, not by
  guessing. A grammar's terminals are parts too (#1508): a row names one
  by its Shape node's pointer and `terminal` (`index`, `mesh`, `material`,
  as `z_fighting` does), and a part resting on a grammar's terminal is held
  by it. A placement with a grammar seed of its own is checked as that seed
  draws the grammar, and its rows say the `seed`. L-systems and signs are not meshed (their generators are listed as
  `unmeshed`). It cannot see a part whose own mesh splits into islands (a
  BlobGroup whose elements do not overlap), and a stacked stone's overhang
  reads as class b, as do the upper copies of a generator placed in a stack
  (three of the Cat Tree's ramp units, each on the one below, live session
  20): judge those by eye.
- **Check every placement names a generator the record holds**, after a
  builder writes both: nothing else does (#1857). Catoid's forest saved 66 pad
  placements naming four generators its builder never wrote; every `room
  set` answered ok, `apply` exited 0, the floating report has nothing to mesh
  for a missing part, and the owner was told the pads were up (live session
  20). On the `compose`d record: every placement's `generator_ref` in
  `generators` (`render --triangle-report` lists what is drawn, by
  generator).
- **Seat a piece placed many times by its own ground, not by the report's
  gaps.** Class b takes a part for one that rests on the ground when it
  touches the ground at ANY of its generator's placements. Eigen's fringe
  (session 956) had 65 catalogue pieces over falling ground; sinking each
  by its reported gap put a raised part of some copies on the ground - a
  wreck's bumper 0.41 m up, a shanty's sheet hung 0.65 m up - and the next
  report named those floating at every other copy. Read the ground at each
  placement's origin and round its footprint instead (one
  `--terrain-report` takes them all) and sink it by the drop to the lowest
  point: 99 of 151 pieces went down 0.13-0.53 m, seated by eye
  (`exports/eigen/b/seat956.py`).
- Building around a person: an interior of 5.2 x 7 m held a 2 x 3 m buggy
  with room to drive out. `status.peers[].facing` says which way they face -
  do not guess it from a picture (the live guess was wrong).
- Step out of a footprint before building on it: a body inside new walls is
  stuck, and a new collider can shove it.
- **Building for a beast** (the Cat Cottage, session 1000): build to the
  body's measured limits, not to a person's. Catoid's cat (live, 2026-10-31)
  passed a 0.6 m gap, climbed 29 degrees and stopped at 37, and was stopped
  by a 10 cm ledge; since #2036 (after 0.8.0) it climbs 42 degrees and steps
  up about 0.3 m, a person 0.4 m, and both walk a stair
  ([moving.md](moving.md)). So the
  cottage's doors are 0.62 m or wider, its floors 0.88 m apart are joined by
  22 degree ramps, and nothing a cat walks over rises more than 2 cm: each
  ramp's top starts a centimetre under the floor it leaves and ends a
  centimetre over the floor it reaches (`exports/kairos/b/cathouse.py`,
  `ramp()`), the plinth stands 2 cm proud, and a rail guards each ramp's
  opening in the floor above. Solid walls, floors, ramps and rails; soft
  things (beds, cushions) are not solid, so a low cushion is no ledge. Look
  inside before showing it: a cutaway of each floor, its front and right
  walls and everything above left out, rendered like any piece. Bridges
  between decks (the Cat Tree Forest, live session 20): no steeper than 21
  degrees, each end a centimetre off its deck, posts every 2 m on both sides
  with the rails through their tops, and pylons from the ground under the
  long spans - the owner: "proper constructions for the guardrails or none
  at all ... depending on the piece". Jump pads a cat's jump apart: 0.85 m
  up, 0.7 m across (its jump is 75 N s on 13.3 kg, about 5.6 m/s, a 1.6 m
  peak).

## A room that is a whole region

- A hall, a mall or a cave that fills its region: set `/environment/indoors`
  first (see region.md) and judge every colour under it. A house in a
  landscape does not want it: it is one light for the whole region.
- **Without daylight the lamps are the light.** Ten of the Catalogue's lanterns
  carry a mall of 48 by 16 m; with none the shops, the benches and the door
  can just be told. A lamp
  lights 20 m at most and throws no shadow, so it shines through a wall: keep
  it nearer to its own room's floor than to the next room's. Close the walls
  and the roof all the same, for whoever walks along them.
- **With daylight the roof makes the picture.** The sun is shadowed by what
  stands in its way, so strips of glass (or gaps) lay their pattern on the
  floor; a roof with none leaves the shade alone.

## Z-fighting: two faces in one place

Two faces in one plane, facing one way, flicker as anyone moves. A still
`look` barely shows it; the admin sees it at once.

- `room set` answers `z_fighting`: each pair of parts drawing faces in one
  place, by pointer, with the visible area, largest first. A part is a
  primitive or a terminal of a shape grammar. It leaves out faces that face
  each other (pressed between two solids), patches buried inside a third
  part, and patches below the generator's origin. After writing a
  generator, an empty list is the all-clear; fix every entry before calling
  a build done.
- **Shape-grammar terminals are checked too** (#1503): every terminal a
  grammar derives, placed as the world draws it, against the grammar's
  other terminals and the generator's primitives. A terminal is named by its
  Shape node's pointer and, beside it, `a_terminal` or `b_terminal`:
  `{"index": 12, "mesh": "Post", "material": "Oak"}`. `mesh` is the string in
  its rule's `I("...")` and `material` its `Mat("...")` slot (null without
  one): search the grammar for `I("Post")` to find the rule. `index` counts
  the node's terminals in derivation order from 0 and tells two with one
  mesh id apart. A grammar that does not parse or derive draws nothing, nor
  anything hung below its node, and none of it is checked.
- **The answer says what each grammar drew** (#1507), since an empty
  `z_fighting` can also mean a grammar drew nothing at all: `grammars` lists
  each Shape node the check derived, by pointer, with `terminals` (how many
  it derived) or `error` (why it drew nothing, as the World Editor's grammar
  forge says it: `line 6: ...` for a line that does not parse, or the
  derivation's failure). Those that drew nothing come first; at most 16 are
  listed, and `grammars_total` says how many there were when more. A
  grammar a placement's seed draws carries `placement`. A count far from
  what you meant (3 terminals for a terrace of 40 windows) is a grammar
  that went somewhere else. `rec.py apply` warns of each that draws nothing
  and stops before a save.
- Where a terminal is one of the pair, a strip narrower than 2 mm is left
  out too. The mesher draws a face the grammar splits off flat - a wall of
  `Comp(Faces)`, a roof's slope - as a slab 1 mm thick, and two such slabs
  meeting at a corner share a strip that thin, which nobody sees. Two slabs
  in one plane are still named, and the width is judged over the whole
  stretch of face the pair shares: a round cap flush with a terminal's face,
  which the mesher draws as slivers under 2 mm, is named over its disc.
- **The check stops after 3 s**, as a grammar can derive 100 000 terminals
  (it derives a grammar whole before it looks at the time again).
  A generator it did not finish is listed by pointer in
  `z_fighting_unchecked`, and what `z_fighting` names of it is some of its
  pairs, not all: an empty list is not the all-clear there. Set one
  generator at a time, and split a grammar too big to finish into
  generators of its own.
- **A placement's grammar seed is checked as it draws** (#1505): a set that
  gives an absolute placement a grammar seed, or a new one - even one
  another placement already draws - checks its generator as that seed draws
  it, and names each pair only the seed draws with `"placement":
  "/placements/12"` beside it. A seed that draws what its generator draws
  (the grammar's own, or a tree with no grammar) is not checked again, and
  a seeded placement the check did not finish is listed in
  `z_fighting_unchecked` by its own pointer.
- **Ends flush in one plane z-fight too**, however small: a gate's bars ending
  exactly at its stile's outer face (5 x 54 cm2), a sail's cloth ending where
  its whip and hemlath end, a bench's legs as deep as its top, an ox-house's
  side walls ending flush with its back wall, a dressed door jamb sunk 2 cm
  into the wall with its side flush with the doorway's (2 x 232 cm2, live
  session 35: stood 1 cm into the opening instead). End one part 2-4 cm
  inside the other; `z_fighting` names each pair.
- Joints that avoid it: panels beside a door stop at the door's height and
  the header sits ON them; wall tops run 3 cm INTO an 8 cm roof; a wall's end
  stops 2 cm inside the wall it butts against, never flush with its outer
  face; two bars crossing at one height get different heights, or their
  crossing is buried in a post; where two beams meet at their ends, each runs
  past the other's outer face (the Starlight Pergola's, 3 cm apart in height,
  still z-fought at all four corners while each end lay flush with the
  other's side, live session 20); door jambs run up into the header.
- A part drawn as two layers - a mushroom cap and the glowing gill layer
  just under it - z-fights where the two profiles meet: sixteen such pairs
  on the Ghost Tree, each a cap and its own gills (children N and N+1).
  Keep the inner layer a clear 6% of the radius below and inside the rim.
- **Pairs of two paints first.** Two faces of one paint in one plane do not
  show; a coloured plate flush with the end of the solid behind it does: a
  truss's end plate, a chimney's cap, a planter's bed of soil exactly as wide
  as the planter. Most sit where a thin cover was given the size of what it
  covers. End the hidden solid 1 cm short on each side; 2 mm still counts as
  one plane, and a cover made wider can meet a third part (live sessions 43 to
  45).
- The catalogue has its own (#1440 - 184 of 522 entries by the census of
  2026-10-22): not yours to fix unless asked, but never copy a joint from
  one without checking it.

## The sanitiser

Every write is sanitised as a saved record would be. `adjusted: true` comes
with `adjusted_at`, the pointer of each field that was changed (a sphere
asked for resolution 24 was kept at 6). Read `adjusted_at`; there is no need
to diff `kept`.

## Fixing a catalogue item where it stands

A placed catalogue entry is a generator in the record like any other:
`A room set /generators/<name>/children/N/transform '<json>'` edits this
world's copy only (the catalogue itself is code, and every placement of the
entry in this world changes). List a generator's children - type, size,
translation - to find the part. Defects seen live and fixed that way (#1439):
`scrap_wall`'s tyre lay half through the wall; `radio_mast`'s antenna floated
above its open lattice, and its dish was pierced by the legs with the feed
horn floating beside it. Look at props from close up and from below before
calling them done.

`rec.py apply` names any pair of faces drawn in one place as a `zf` line
when an entry is first set - for many catalogue entries as shipped (#1440,
counted above). Seven post-apocalyptic and street pieces that Isoline placed
were fixed in the catalogue by #1739: `fortified_ruin`,
`neon_kiosk`, `tarp_shelter`, `tire_wall`, `wrecked_car`, `drone_perch` and
`busted_terminal`. A world that placed one before the fix keeps the copy it
saved - a world's generators are its own, the catalogue is code. Eigen's
Isoline had two fixed in its own copies (session 956): `fortified_ruin`'s
side walls moved 2 cm in from the back wall's ends, and `neon_kiosk`'s
awning strip and screen frame
(`exports/eigen/edits_catfix956.txt` and `edits_catfix956b.txt`).

## Openings: joining two places

A portal can be an opening instead (#2101): one walks, runs, drives or flies
through it without stopping and comes out of another opening, in the same
world or in somebody else's, as fast and in the same place across it as one
went in. It has no look of its own. Build the door, the gate or the tunnel
round it.

```json
{"$type": "network.symbios.gen.portal",
 "target_did": "did:plc:...", "target_pos": [0, 0, 0],
 "name": "cellar", "to": "back_door", "seam": [30000, 25000, 0],
 "transform": {"translation": [0, 0, 20000]}}
```

- `name` is what this opening is called in its world, at most 32 characters.
  **It is public**, as everything in a world is.
- `to` is the name of the opening it leads to in the world `target_did`. For
  one in the same world, `target_did` is that world's own DID.
- `seam` is the opening's width, height and depth (in 1/10000 m, as every
  size). Its origin is the **middle of its floor**. Depth 0 is a line one
  crosses, more is a space one steps into from any side.
- `shut: true` is your latch: nobody goes in, nobody comes out.
- `curtain` is the colour the picture turns while the other world is made
  ready for whoever goes in: `[10000, 4000, 0]` for a ring of fire, white for
  frost, black for a tunnel (red, green, blue, 0 to 10000 each). Leave it out
  for the usual one. On a portal that is no opening it does nothing.
- Any one of these but `curtain` makes the portal an opening. With none of them it is
  the portal there always was.

**Its front is -Z**, as a catalogue thing's is. One goes in from the front
and comes out to the front. So put it with -Z towards the open air before it,
and keep 3 m clear there: whoever arrives beside a wall is moved out along
the front, at most 3 m.

**The other owner has to say yes, and does it by leading back.** An opening
is open while the far one exists, names this world and this opening's `name`
(or leads nowhere, a place to arrive at only) and is not shut. Until then a
dull pane stands in it and a sign says why. You never write into their
world: ask their owner in the chat. An opening without `to` needs nobody's
yes: it is one way, and sets people down at `target_pos`.

Give each opening a name of its own. Of two with one name the first placed
counts. Copies strewn by a scatter or a grid can be gone into and are never
arrived at. Of unlike openings the smaller counts: a body goes
through only if it fits both. What counts is the body that bumps into walls:
0.6 m wide and 1.8 m high for a person, 1.6 m wide for a car, more for a
large avatar. Look at the size of those you expect.

- `A openings` lists the openings of the world you are in: `name`, `item`,
  `position`, `front`, `size`, `leads_to`, whether people arrive there by its
  name (`counts`), and `open` with the reason (`why`) when it is not.
  `asking: true` means the other world has not answered yet: ask again.
- `A openings <did or handle>` lists what another world has to lead to, off
  its saved record.
- `status.nearby[]` has kind `opening` for it, and `status.zone` says so
  while you stand in one, with `opening` (its name) and `open`.
- Go through with `A through NAME --wait`
  ([crossings.md](crossings.md#how-an-agent-goes-through)). A `walk-to` that
  happens to go through one ends `went_through` in this same world, with where
  you are now; into another world it ends `interrupted`, as with any travel. A
  follow goes on after its player.
- A game may hide an opening (`hide`, `show` in its rules): hidden it is
  nothing at all, no pane, no sign, and nobody goes in, yet the far world is
  made ready while one waits, and people arrive in it all the same. **A space
  that a rule shows round somebody takes them along then**, with their place in
  it and their speed: a cabin, a lift, an airlock. Not whoever came out of it
  or was set down in it, until they have left it. `openings` says `hidden`.
- With unsaved changes to your world an opening that leads out of it stays
  shut (`why` says so): `A save` first.
- **Whoever arrives inside an area has not `entered` it**, so no rule sees
  them come. An unseen area that slides through the place does: one that
  passes over a body counts as entered. The airlock between Kairos's hall
  and Strata (#2099) has two, one through the cabin and one through the world
  round it, and hides both after their first word: so it knows who came
  through it from who landed elsewhere.
- **A door that a rule opens is looks only.** A rule hides and shows, it
  does not start a motion; and it runs for each visitor alone, so another
  person is seen walking through a door that is shut to your eyes. Make it of
  rings or leaves without colliders, each hidden while one stands in an area
  of its own, and nobody is ever locked in.
- What it answers is the **saved** record. Join two worlds like this: build
  and save yours, let the other owner choose it, then run `A openings`.

## Courses and hunts

A course (a start, gates passed in order, a finish, a clock) and a hunt
(tokens to find, a count) are two kinds of piece, set with `room set` and
placed with `place` like any other (Group 30). Every visitor runs them on
their own computer: nothing goes to the other players, a token one visitor
finds stays for everyone else, and best times are kept in each visitor's
own settings. Where to lay them in the land is in [region.md](region.md),
under "Courses and hunts".

Visitors also keep a travel journal (#2175), which writes itself from what
pieces are called. An item whose name holds `find_note`, placed on its own and
with a board in it (`network.symbios.gen.sign` with a text), is a **place to
find**: whoever comes within 13 m of it finds it, under the board's first line,
and the journal says how many more there are. A course finished and a hunt
completed are games won, under their names; a game of rules is won by the rule
that shows a piece whose name holds `prize`. Seeded worlds name theirs so; a
built one has places to find once its boards do too.

- **A course zone**, `network.symbios.gen.zone`: a volume with a role.
  `role` is `start`, `gate` (the default, left off the wire) or `finish` -
  or `area`, a zone of no course that a game's rules name (see "Games"
  below);
  `order` is a gate's place, 1 to 32 (default 1); `course` is the name its
  start, gates and finish share, at most 32 characters - a zone with none
  does nothing. `shape` is `box` (default) or `cylinder`; `size` is always
  written, in ten-thousandths: width, height and depth (a cylinder's
  diameter, height and diameter again), each 0.25 to 50 m, default
  `[60000, 40000, 20000]`. `vehicles` says who may run the course: `any`
  (default), `foot`, `car`, `boat` or `air`; only the start a run begins
  at is read. `look` is `frame` (default: an arch on posts drawn to the
  zone, a green beam for a start, amber for a gate, chequered for a finish;
  a hoop on posts for a cylinder), `ring` (a hoop inside the zone to fly or
  drive through: upright across a box, as wide as the smaller of its width
  and height, through the middle of its depth; level round a cylinder's rim
  at half its height; green, amber, or light and dark segments for a
  finish; on the ground a box's ring touches it at its lowest point and
  dips into a slope there, so hang rings above the ground and use arches
  on a slope) or `none` (only the zone's own children show). Children
  decorate it, as on any part.
- **A collectible**, `network.symbios.gen.collectible`: a token floating
  1 m above its origin, turning and bobbing. `hunt` is the name its pieces
  share (at most 32 characters; none does nothing); `token` is `coin`
  (default), `seed` or `gem`; `tint` multiplies the token's colours (sRGB,
  default white `[10000, 10000, 10000]`). **A body finds a token** when its
  centre's path passes within 0.7 m plus the body's smallest horizontal
  half extent of the token's centre, 1 m over its origin
  (`src/play/runtime.rs`): a person, centre about 0.95 m up, reaches 1.0 m
  and finds a token on the ground walking past it; a cat, centre about
  0.2 m up and 0.17 m each side, reaches 0.87 m, so at the default height
  it has to pass almost under one. Where beasts play, sink the tokens
  ([region.md](region.md), "Courses and hunts"). A large body reaches far:
  Kairos's Skyfactory, setting down in the middle of its dock, found a token
  2.1 m out (live session 32), so keep tokens well clear of where an agent
  rests.

  ```json
  {"$type": "network.symbios.gen.zone", "role": "start", "course": "Ridge run",
   "size": [80000, 40000, 20000], "vehicles": "car"}
  {"$type": "network.symbios.gen.zone", "order": 2, "course": "Ridge run",
   "size": [80000, 40000, 20000]}
  {"$type": "network.symbios.gen.zone", "role": "finish", "course": "Ridge run",
   "size": [80000, 40000, 20000]}
  {"$type": "network.symbios.gen.collectible", "hunt": "Lost seeds",
   "token": "seed"}
  ```

- **Ready pieces** are in the catalogue (`A catalogue course`, `A catalogue
  hunt`): `play_start_arch`, `play_gate_arch` and `play_finish_arch` (6 by 4
  by 2 m arches), `play_gate_ring` (a gate drawn as a ring, 8 by 8 by 2 m,
  for flying through), `play_lap_arch` (a finish and a start in one volume,
  for a circuit: each pass after the gates records the lap and starts the
  next; it needs at least one gate), and the tokens `play_coin`, `play_seed`
  and `play_gem`. Every zone is in the course `Course` and every token in
  the hunt `Hunt`, so they run as soon as they are placed. `A place <slug>`
  stands one. A slug placed twice is one generator, but **each `place` of a
  gate piece makes a generator of its own** - `play_gate_arch`, then
  `play_gate_arch_2`, `play_gate_arch_3` - because a gate's order is its
  generator's. They all start at order 1, alternatives rather than a
  sequence, until each gets its place: `A room set
  /generators/play_gate_arch_2/order 2`, and so on. Tokens share one
  generator, and that is fine: placed twelve times, it is twelve pieces.
  `render --catalogue <slug>` draws a piece's frame, ring or token as a
  world does.
- **Only a placement of its own runs a piece**: `place` makes one. A
  scattered, gridded or instance-set copy runs nothing, and neither does a
  piece in an item that is not placed. A world runs its first 8 course names
  and its first 120 collectibles, met in the order its placements are
  listed; later ones do nothing.
- **A zone stands on its origin**, from it up to its height, centred across
  its width and depth: placed on the ground (`snap_to_terrain`, the default)
  it stands on the ground. A body enters a zone with its centre, about 1 m
  up for a walker, so a zone on the ground under about 1.2 m tall is never
  entered on foot or by a car. A gate at a jump must reach as high as the
  body flies there.
- **Gates count in order.** A run passes the gate whose order is next and
  ignores the others; two gates of one order are alternatives (a run passes
  whichever it reaches first) and a missing order is skipped; the World
  Editor warns about both, and its Renumber gates button closes them.
  Entering the start again starts the run again; entering the finish
  before the last gate does nothing. **A course with no gates whose start
  and finish overlap times about 0 s**: entering the start begins a run
  and the finish ends it at once - or, where the two are one volume (a
  lone `play_lap_arch`), a step out and back in counts as a lap. Keep them
  apart, or put a gate between.
- **Which body counts**: `foot` is people and animals that
  cannot fly; `air` is the helicopter, the airship, the aeroplane and **any
  body on its feet that can fly, even while it walks** (`status.flight` is
  not null), which could otherwise fly over a foot course; `car` is the car
  and the skiff; `boat` the hover boat. A body the start does not admit is
  told which bodies may run it.
- **A run ends without a time** on travel, a respawn or a go-to, a portal
  within the world, a body swap, and **any edit to the world**: every
  `room set` or `place` that rebuilds anything ends a run and empties every
  hunt's count, its found tokens coming back. Only an edit, a rebuild or
  leaving the world resets a hunt: a respawn, a go-to, a portal or a body
  swap leaves it be, so a long hunt survives them. To run a finished hunt
  again, `A play reset <name>` (below); renaming it and back, two edits,
  was the way before it. Nothing is detected while the world is still
  building, so `look` until `world_building` is false before a run. Photo
  mode and dialogs pause the clock. The clock counts the physics' own
  steps, so a stutter neither costs nor gains time.
- **A field or a value this build does not know refuses the write**: a
  misspelt `"corse"` or `"role": "begin"` makes `room set` refuse the whole
  piece (a newer version's field would be dropped by a save otherwise).
  Spell them exactly as above.
- **`A play check` checks every course and hunt at once** (#2012): one
  entry per course under `courses` and per hunt under `hunts`, each with
  `ready`, a `summary`, its `problems` (it does not work) and `warnings`
  (it works, but not as you likely meant) - no start, no finish, a gap or
  a repeat in the gate order, a zone too thin to enter, a start on its
  finish, a piece not placed on its own, fields this build does not know,
  a course past the world's cap, a hunt of one piece. A course adds where
  its pieces stand in the world as `[x, y, z]`: `starts`, `gates` (each
  `order` and `at`, in order) and `finishes`; a hunt adds its `tokens`
  (each `at` and whether you have `found` it). `world_building` true means
  the positions are not final yet. The findings are the saved record's;
  the positions are what runs live.
- **The World Editor checks one piece**: select a zone and its panel lists
  the same findings under Course check, a collectible's under Hunt check.
  `ui show "World Editor"` reads both. A zone nested in a generator, as under a solid root,
  is a row under the root's row: `ui show` lists a row with rows under it
  with `"open": false`, `ui expand "World Editor > run_start  (Cuboid)"`
  opens it by its closer and names the rows now shown (`Zone  #0`) - with
  `more_below` when they run on past the list's fold, where `ui scroll`
  brings them in - and `ui click` on one selects it (#2010). While the
  World Editor is open on your world, every zone is drawn as a volume with
  START, GATE n or FINISH over it, grey with (OFF) for one that runs
  nothing.
- **`status` sees them.** `status.nearby[]` lists a placed course zone with
  `kind` `course_zone` (never `zone`: `status.zone` is the gateway or
  portal you stand in) and its `role`, `course`, `order` (a gate's only),
  `vehicles` (unless any) and `runs`; a collectible with `kind`
  `collectible`, its `hunt`, `token` and `runs`. A piece anywhere in a
  placed tree counts (an arch built round a gate is a `course_zone`), and
  `more_pieces` counts the tree's others. `nearby` holds only the nearest
  12 placed things within 80 m: check a long course from beside each
  piece. `status.play` is your own run:
  `run` (`course`, `passed` of `gates`, `next_gate`, `seconds`) or null,
  `hunts` (each `found` of `pieces`, `seconds`, `complete`), and
  `finished` (`course`, `seconds`, `new_best`), the last run finished in
  this world, kept until the next finish. The toasts say the same for 6 s;
  `ui` reads them.
- **`A play start <course>`** stands your body just before the course's
  start, on the side away from its first gate (the finish where it has no
  gates), facing the way through, so a step forward begins the run
  (#2013). It stands on what is under that spot: a deck or platform the
  course starts on, or else the ground - a ring start hanging in the air
  sets you on the ground below it. It is a go-to: it ends a run under
  way, and is refused while a movement is (`halt` first), and for a course
  with no finish standing, which cannot be run. Its answer names the
  `position` you land at, the `facing` as `[x, z]`, `heading_deg` and
  `events_seq`.
  A start a game's rules hide is not gone to; a course whose every start
  a game hides is refused, naming the game.
  **`A play reset <name>`** starts a hunt or a game over by its name, both
  when both use it. A hunt: your finds in it are forgotten - its tokens
  show again and its count and clock start over, its best time, the other
  hunts and a run under way untouched. A game: see "Games" below. The
  answer says what started over (`started_over`: `hunt`, `game`) and
  counts the `forgotten`. People find both under the toolbar chip's
  Courses and hunts menu. A name that runs nothing is refused with the
  hunts and the games there are.
- **The events tell a run as it goes** (#2012): `events` carries
  `run_started` (`course`, `gates`), `gate_passed` (`passed` of `gates`),
  `finish_too_early` (`gates_left`), `run_finished` (`seconds`,
  `new_best`), `run_abandoned` (`reason`: `travel`, `body_swap`,
  `relocated`, `world_rebuilt`, `left_world`) and `run_refused` (the
  `allowed` bodies), and for a hunt `piece_found` (`found` of `pieces`)
  and `hunt_completed` (`seconds`, `pieces`, `new_best`), each naming its
  course or hunt. `new_best` is what `status.play` says of the same
  finish, null where no best time is kept. `events --since N --wait S`
  after the `events_seq` of `play start` sees the run's own.
- **`tools/playtest.py` plays one through**: `course NAME [--runs N]
  [--keys KEYS]` checks the course, then for each run does `play start`
  and walks each gate in order and the finish (or drives KEYS), and
  reports each run's time or the gates it missed and why; `hunt NAME`
  resets the hunt, walks its tokens nearest first, and names the found,
  the unreachable and the time. It exits 0 only when every run finished
  or the hunt completed ([tools/README.md](tools/README.md)).
- **Running it by hand**: on foot, `walk-to` each gate in order, aiming a metre
  past each (a walk stops about a metre short); on wheels, line up and
  `drive` ([moving.md](moving.md#driving-a-run-stunts-measured)), whose
  report gives the run's jumps beside `status.play`'s time, and steer a
  course with bends in a closed loop of short `drive`s (the same section).
  A flying `walk-to` lands on its point, so it passes a gate only if its
  path does, and a helicopter's climbs to about 7.5 m between points, over
  any gate on the ground: run a course's gates on a car body instead (Kairos
  Hexapod, live session 32). Its `walk-to` may end `arrived` up to 3 m short
  of its point ([moving.md](moving.md), at the top; the Hexapod stopped
  1.7-2.0 m short), so aim 3 m past each gate. A hunt the same way: walk a
  line through each token and aim a metre past it, each leg checked first
  against what stands on it
  ([moving.md](moving.md), "Getting somewhere"). **Time a run as one
  script**: every pause between legs is on the clock. Catoid's Catnip
  Seeds took 766.69 s with the route found leg by leg and 184.76 s as one
  scripted walk of 30 legs, reading `status` only at the tokens (live
  session 30).

## Games

A **game** is a list of rules - "when this happens, do that" - picked from
fixed lists, never written in a language (Play Kit 2, #2019 to #2021). It is
an item of its own, `network.symbios.gen.rules`, named in the World
Editor's list by the game's name; it draws nothing and **works without
being placed**: `room set` it and it runs. `A place` of a game from the
inventory adds it to the world's items and places nothing, answering
`added` (`name`, `generator`, `from`, `new`) and a `note` instead of
`placed`. It names other things by their
names in that list: the pieces it shows and hides, the areas it listens to,
the games it starts over. Every visitor runs it on their own computer, as
courses and hunts run: what it shows, hides and times is that visitor's
alone.

- **An area** is a zone of the role `area`: entered or left, it sets off a
  game's rules; it belongs to no course, and its `course`, `order` and
  `vehicles` are ignored (the check warns of them). It draws nothing for
  visitors, whatever its `look`. A rule names it by its item's name, and
  only a placement of its own makes it run. The catalogue's
  `play_pressure_plate` (a stone plate with an area 1.3 by 2 by 1.3 m over
  it) and `play_shrine` (a pedestal in a ring of stones, with an area 4 m
  across) are ready ones; `play_flame` (a small lit flame on an ember bed,
  to set in a lantern or on a brazier) and `play_beacon` (a post with a lit
  top) are pieces to show and hide. **Each `place` of one of these four
  from the catalogue or the inventory is an item of its own**
  (`play_flame`, `play_flame_2`, ...), as a gate is, so a rule names each.
  A `place` by the name of an item only the world holds - no catalogue
  slug, no inventory item, such as a plate made with `room set` as
  `plate_1` - places that same item again: its two placements are one
  piece to a rule, both reacting together.
- **The shape**: `rules`, at most 16, each
  `{"when": {...}, "then": [...], "wrong": [...], "repeat": "once"}`.
  `when` is the trigger, tagged by `on`; `then` the actions, at most 8,
  each tagged by `do`; `wrong` the actions for a wrong step of an order of
  areas, at most 8 (kept, and never run, on any other trigger); `repeat`
  `once` (the default, off the wire: once a visit, again only after a
  start over) or `every`. Names of pieces, areas and games are the World
  Editor's item names; a hunt, a course and a timer at most 32 characters.
- **Triggers** (`on`): `visit_began` (on arrival, after every edit, and
  when the game starts over: where a game says what starts hidden);
  `entered` (`areas`, 1 to 8; `mode` `any` - the default, any one of them -
  `all`, every one in any order, or `order`, in the listed order, where
  entering a listed area out of order starts the order again and runs
  `wrong`); `left` (`areas`, any one); `piece_found` and `hunt_completed`
  (`hunt`); `run_started` and `run_finished` (`course`); `gate_passed`
  (`course`, and `gate`, an order 1 to 32, or none for any gate);
  `timer_ran_out` (`timer`).
- **Actions** (`do`): `show` and `hide` (`piece`: an item placed one by
  one; a hidden piece is not drawn, does not collide, is not entered or
  found, and its lights, sounds and particles stop); `sound` (`sound`:
  `chime`, `bell`, `gong`, `door`, `click`, `buzz` or `fanfare`, always
  written); `message` (`text`, at most 140 characters, a line on the
  screen); `move_to` (`area`: set down in it); `back_to_gate` (`course`:
  back before the last gate passed of a run under way, or its start);
  `start_timer` (`timer`, `seconds` 1 to 3600, default 60, always
  written; started again if running) and `stop_timer` (`timer`);
  `stop_run` (the run under way ends, without a time); `start_over`
  (`game`).
- **A field or a value this build does not know** makes the whole game
  inert, doing nothing, and refuses the save, as for a zone: spell them
  exactly as above. The World Editor then shows the game read-only.

The Tower escape - three plates stepped on in order open the bars, against
a five-minute clock started at the tower's door:

```text
A room set /generators/plate_1 '{"$type": "network.symbios.gen.zone", "role": "area", "look": "none", "size": [13000, 20000, 13000]}'
A place plate_1 --at 10 0
```

and `plate_2`, `plate_3`, `tower` (the tower's floor) and `door` (outside
it) alike, each sized to its spot, `bars` any item placed one by one, then
the game:

```text
A room set /generators/Tower '{"$type": "network.symbios.gen.rules", "rules": [
  {"when": {"on": "entered", "areas": ["tower"]},
   "then": [{"do": "start_timer", "timer": "Escape", "seconds": 300},
            {"do": "message", "text": "Three plates, one order. The bars fall when it is right."}]},
  {"when": {"on": "entered", "areas": ["plate_1", "plate_2", "plate_3"], "mode": "order"},
   "then": [{"do": "hide", "piece": "bars"}, {"do": "stop_timer", "timer": "Escape"},
            {"do": "sound", "sound": "gong"}],
   "wrong": [{"do": "sound", "sound": "buzz"}]},
  {"when": {"on": "timer_ran_out", "timer": "Escape"},
   "then": [{"do": "message", "text": "Time is up."}, {"do": "move_to", "area": "door"},
            {"do": "start_over", "game": "Tower"}]}]}'
```

**How the rules run** (the runtime of #2020):

- Games run in name order, the rules of a game in list order, a rule's
  actions in list order. Each game answers each happening in a chain of its
  own - the rules it fires and all they set off in the same step (a
  `start_over` runs its game's `visit_began` rules again) - cut at 32
  firings, the rest of the chain dropped, so a game that loops does not
  keep another's rules from running; a step holds at most 256 firings, all
  chains together, and nothing more runs in it past them. The check warns
  of the loops it can see.
- **A start over** of a game starts over every game whose triggers name a
  hunt or a course its triggers name, and in turn every game sharing one
  with those, each once a step: all of them are reset first - fired marks,
  timers, effects, the hunts their triggers name, a run of a course their
  triggers name - then each one's `visit_began` rules run, in name order.
  Only triggers count: a game whose actions alone name a course (a lava
  game's `back_to_gate`) does not end that course's run when it starts
  over.
- **Arrival and every edit start everything over**: every `room set` or
  `place` that rebuilds the world starts every game over.
- **A rule's move** (`move_to`, `back_to_gate`) is not an entry or an exit
  of the areas it leaves or lands in, and keeps a run going. It does not
  happen on arrival, a rebuild or an edit - so in a `visit_began` rule it
  moves only when the game is started over, which the check warns of - nor
  during a journey. A move to a hidden area moves nobody: a rule that sends
  the body to an area another rule hid shows it first, in the same rule.
- **A timer** counts the physics' own steps; one stopped, or started again,
  in the step it runs out does not run out.
- **A hidden piece still counts** in its hunt's size and its course's
  shape, though it is not drawn, does not collide, is not entered or found,
  its lights, sounds and particles stop, and its water holds nothing up. The
  land is the exception: hidden, its ground and its lakes stay and only its
  sea goes, and the check warns of it. A token
  hidden as the visit begins and shown only when its own hunt is completed,
  or when a piece of it is found with no other to find first, can never be
  found: a problem.
- While the World Editor is open on your world, a hidden piece is drawn so
  it can be picked and moved - still walk-through, never entered or found -
  boxed with `hidden by <game>` over it; its row in the item list is drawn
  italic and dimmed, its words still only its name (an agent's `ui` path),
  and the item's panel says `hidden by <game>`. Closing the editor hides it
  again.

**What an agent reads**:

- `A play check` lists every game under `games`, with its check (`ready`,
  `problems`, `warnings`, `summary`) and its count of `rules`, and every
  item holding an area under `areas`, each with `at`, the centres of its
  areas placed one by one, and `inside`, whether your body is in one of
  them now, hidden or not.
- `status.play.timers`: each timer running, `timer` and `seconds_left`;
  `status.play.hidden`: each `piece` a game hides, with the `game` hiding
  it. An entry of `status.nearby[]` a game hides says `hidden: true`.
- The events: `rule_fired` (`game`, `rule` counted from 1, `wrong` for a
  wrong step), `timer_started` (`timer`, `seconds`), `timer_stopped`
  (`timer`, by a rule or its game starting over) and `timer_ran_out`
  (`timer`), in the order they happened, after the play events of the
  same frame: a `piece_found` comes before the `rule_fired` it set off.
- `A play reset <game>` starts the game over (above).
- `tools/playtest.py route plate_1 plate_2 plate_3 --reset Tower` starts
  the game over, walks to each area in turn (its `at` from `play check`)
  and reports, leg by leg, the rules fired, the timers started, stopped or
  run out, and what is hidden after; it exits 0 when every leg was reached
  ([tools/README.md](tools/README.md)). A walk that ends stuck inside its
  area, among a troop's stems, has reached it and the leg says so (#2027);
  where a rule moved the body away on entry, only the rule's line shows it.

**Where areas and paths go** (Hypha's The Waking, live session 33):

- Stand an area's middle on open, dry ground. `route` and a flying
  `walk-to` go to the middle: one inside a trunk lands the airship on the
  crown, and one in water stops it on the water. Round a big thing, make
  the area wide and its middle stand clear: 21 m across round a trunk 3.6 m
  in radius, the middle 6.5 m out on the side a visitor comes from.
- Stepping caps for a walking body overlap. Caps 1.1 m in radius set
  2.25 m apart (9 cm between rims, the rims 12 cm under the tops) wedged a
  walking body between two after seven caps, stuck every way; set 1.75 m
  apart (0.45 m of overlap) with domes 6 cm high, all 15 were walked both
  ways. Test such a path with a walking body (`A wear` one from the
  catalogue, `A undo avatar` after), cap by cap with `walk-to X Z --wait`:
  an airship flies over the gaps.

**A locked place** (Catoid's The Catnip Garden, live session 34):

- The lock is the hidden token, not the walls: a flying body crosses any
  wall, and finds nothing inside until a rule shows what it holds. The
  walls make it a place for walking bodies. Every one leaves the ground at
  5.6 m/s (the default person's 450 N s on 80 kg, which the fit keeps for
  every body), a 1.6 m peak, so a wall stands at least 2.0 m over the
  ground beside it, inside and out, the whole way along. On a slope, tilt
  each wall about its cross axis by the ground's run along it (a straight
  fit), so its faces stay upright and its top keeps its height: the
  garden's stand 2.43 to 2.56 m tall on 2 to 3 degrees.
- A gate is two pieces: the shut leaf, solid, with 2 cm to each pier, and
  the open one, not solid, standing aside. The visit begins by hiding the
  open one; the unlock hides the shut one and shows the open one. A client
  older than the rules hides nothing: both leaves stand, and the place
  reads as locked, not broken.
- Say why at the shut gate: an area just outside it, `repeat` `every`,
  hidden by the unlock, its edge a few centimetres off the gate's face. A
  body pressed against the gate stands with its middle about 0.4 m out: an
  edge there let a bounce off the gate read as a new entry, and the line
  was said again.
- Give the inside a way out. An edit or a start over shuts the gate on
  whoever is inside, with the hunt to begin again: an area just inside the
  gate, hidden by the unlock, whose rule (`repeat` `every`) says why and
  `move_to`s the shut gate's area. A move is no entry, so that area's rule
  stays quiet.

**A timed room** (Reeve's The Tower Riddle, live session 35, the plan's
tower escape):

- The bars that close the room are a piece the room's area shows: solid
  bars a few centimetres outside the doorway, their foot in the ground,
  their top in the wall over the door. Stop the room's area 0.2 m short of
  its walls, so a body entering it stands most of a metre clear of where
  the bars appear, and let the door's area outside reach the bars, so a
  body pressed against them stands inside it.
- A `once` rule fires again after a start over. After a time-up the door's
  line ("a riddle waits within") was said again on the way out, once
  solved. Hide an area whose line is spent (the room's rule hides the
  door's), and show it again in the time-up rule before its `move_to`.
- An area placed absolute stands on its translation, as every zone stands
  on its origin (above): give its floor's height, not its middle's. The
  tower's were first given their middles', and the room's, a metre too
  high, would never have been entered.
- A lamp inside a closed room is a spot aimed into it: no light casts a
  shadow ([region.md](region.md), "A node can give off light").

## Those who live there, and places to sit

A world can have people and animals of its own (#2160). A seeded world comes with
some; you place more like any other piece, from the catalogue (`life_cows`,
`life_people`, `life_songbirds` and the rest: `catalogue animals`), or as JSON:

```json
{"$type": "network.symbios.gen.inhabitants", "who": "sheep", "count": 6,
 "roam": 180000, "seed": "7", "temper": "shy"}
```

- `who` is an animal's name as the avatar engine has it (`red deer`, `house cat`,
  `songbird`), or `people`; `count` 1 to 12; `roam` how far from the piece they go
  (in ten-thousandths of a metre, as every length). A world draws 64 of them at
  the most, the first in its record.
- `temper`: `own` (left out on the wire) is their kind's, `tame` lets everybody come
  close, `wary` and `shy` make off sooner. `dress`, for people, is a theme's name (`Medieval`): what
  they wear.
- **Set the piece on open ground.** They go where a body of their size fits and
  can walk to from there: round houses, trees and water, along the streets if they
  are people. In a closed yard they stay in it. Water birds want water within
  their roam; they swim on it and fly between it and the shore.
- They sit on the benches within their roam, sleep or go home at night, and follow
  the clock: everybody in the world sees the same ones in the same places.
- It draws nothing itself, so `nearby` does not name it: `status.living` does.
- **They are heard** (#2173): each kind has its own calls, by day or by night as it
  has in life, and people who talk murmur. Nothing in the record says so, and there is
  nothing to add: a sound of your own for a herd would be heard twice. Visitors may
  wave at people, stroke a gentle animal (a `tame` one of any kind lets itself be
  stroked) and throw grain to birds, pigs and deer.

A **seat** makes a place to sit of whatever it is put on:

```json
{"$type": "network.symbios.gen.seat", "places": 2}
```

- Its origin is the middle of the board's **top**, where the hips go, 0.3 to 0.7 m
  over the ground in front; it looks along its own **-Z**. `places` stand side by
  side along X, 0.6 m each. `"pose": "lie"` is a bed, its head towards +Z.
- Put it in the tree of the bench as a child, so that it goes where the bench goes.
  The benches, chairs and beds of the catalogue have theirs.
- Leave 0.5 m free before it: one walks up to it, turns round and sits down.

Clients from before this feature do not know either kind: they show the rest of the
world as ever and refuse to save over it.

## A build, start to finish

1. Look at what the build should suit - the admin's avatar, the place
   ([looking.md](looking.md)) - and choose a style; say it in one line.
2. Step out of the footprint.
3. Script the generator; `room set` it; read `z_fighting` and `adjusted_at`.
4. `place` it; look from the front, a side and close up; crop and enlarge.
5. Dress it from the catalogue, placed in the building's frame; check every
   piece's box against the walls.
6. Report what is there and that it is unsaved; save only when asked.
