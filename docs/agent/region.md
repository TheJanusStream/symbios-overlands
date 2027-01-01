# Your region: land, water, sky

A world's own settings live in its record beside the things placed in it:
`/generators/base_terrain` (the ground, with the water as its child),
`/environment` (sun, sky, fog, clouds, the water's look, the ambient sound,
the time of day and the weather),
`/default_landing` (where and which way visitors arrive, how far down their
camera looks and whether they are kept out of water), `/identity` (the
world's own name and banner - see "A name and a banner" below) and
`/geo_source` (a square of real Berlin the ground is built from - see "Real
Berlin ground" below). All of it is edited with `room set` and kept with
`save`, like a building.

## Clearing a seeded world

A new account's world is seeded: a land, a town or a camp on it, trees, ground
cover, the gateway, the owner's monument ("What a seeded world is made of"
below). To start over, two edits:
`room set /placements` with only the terrain's placement, and `room set
/generators` with only `base_terrain` - the water rides along as its child.
Take a copy of `room get` first; `revert` undoes it all until a save. On a
square of real Berlin this clears its seeded buildings, trees and street
furniture too, for good: a square is seeded once, and again only when it
moves (see "Real Berlin ground").

A world seeded on its own terrain also stands at an hour and has a weather
(#1769, #1770). `/environment/time_of_day` holds a standing hour, its
signature mood: most often a golden hour, else a low sun, a midday or a blue
hour, and for the night themes mostly a moonlit night. Its light fields are
its noon, the noon sun turned so that the hour's sun - or moon - falls across
the landing's view rather than behind it, from the side where the land is
open: a low sun behind the mountain a town stands under would leave all of
it in the shade, and where no side is open the sun stands higher (#2116).
`/environment/weather` holds its
biome's weather - rain, snow, fog or dust, now and then a storm, never under a
blue hour or a night - coming and going in spells of the world's own length,
there a sixth to a third of the time; its cloud cover is thinned to the fair
sky between spells. Remove either key to draw the world as its fields set it.
A Berlin square carries both as well (#2148); there its houses say how high the
sun has to stand: a golden hour out where there are few, midday in a dense
quarter. A world seeded at a dark hour (the blue hour
or night) also hears its night: crickets, an owl, frogs, where a day would
have its birds (#1771) - each a `sound_...` item of the world, so a new hour
set by hand keeps the voices it had. Its
houses' lit rooms, unlike the sound, keep whatever hour is drawn (#1782):
dark by day, coming on through the dusk and lit all night - a Berlin
square's too.

Such a world's visitors arrive at a viewpoint (#1777), looking at its
landmark. About every second world is first seen from outside, the whole
place in its land: from its road, or from a height near it - and where the
land has none, a low brow is raised for the visitor, one more of the
terrain's `shapes`. In the others the visitor stands in the midst of it, on a
street with houses on both sides, on a quay, at a gate. What receives them
stands in one of five ways (#2092): a forecourt, the gate on one side of the
view, the owner's monument and the world's banner on the other; the
landmark's foot, out of the gate and close under it; a height, open country
below and the banner alone on the brow; a shore, water on one side of the
frame and the gate, the banner and the monument in a row down the other; or a
grove, whose trunks frame the landmark. The gate is in the first frame, or -
at a landmark's foot and on a height - a few steps behind the visitor, with a
path to it. `/default_landing` there
carries `pitch_deg`, how far below level the arrival camera looks (its rest
is about 23; a tall landmark asks for less, so its top stands in the first
frame), and `avoid_water: true`: where the finished ground puts the landing
in water or on a cliff the game walks it off, and where it walks the landing
or the landmark it turns the landing to face the landmark where it stands.
Turn such a landing yourself and it keeps your facing: it turns, and keeps
its view clear of trees, only while it looks at its landmark, or exactly 11
degrees past it as a foot's and a shore's do.
On a square of Berlin the landing has both keys too, and no landmark: with
`avoid_water: true` it stands on open dry ground, steps up to 16 metres
straight ahead where a bank hides what is before it, and keeps its camera
and the first of its view clear of trees (#2148).

Its landmark is its theme's own or one of the theme's other buildings that
can lead a place (#1783): a chapel's village, a market hall's town, a
watchtower, a stave church, a windmill, a clock tower - two to five a theme.
It is drawn first, before the land, so that the ground is made for it: those
that suit the kind of place, and of these the ones of the world's means three
times as often as the others. A castle's great house always stands on a
height of its own over the town; so does what is built for a crest, and one
in three of the rest. Its gate and its monument are
drawn from small pools (#1783): the theme's own two times in three, else
one of a kindred theme that reads right there - a castle gatehouse in a
gothic or a fantasy world, a ranch gate by a roadside, the classical
portico in a campus or a city world, the gallows banner in a gothic one -
or a family gate a few themes share (#1796): a stone quay arch on a pirate
or a resort coast, a ring of light at an outpost, a monolith field or a
neon city, a works yard's gate in an industrial or a steam-age world.
Monuments have families too: a market cross in a medieval town, a ship's
figurehead on a Norse, a pirate or a resort shore, a stone lantern in a
feudal Japanese village, a holo pillar at an outpost or in a neon city, a
works plaque, a trophy, a frame of living growth. Every theme's pools now
hold more than its own. A Berlin square, which has no settlement, keeps
its theme's own gate and monument.

## What a seeded world is made of

A world seeded on its own ground is composed (#2116, #2117): its landmark is
chosen first, then a land is made that has level ground for the place and a
height for the landmark, then the place is laid out on it. All of it is
ordinary record: shapes, paths, placements, instance sets.

**Ten lands**, each of two or three kinds of its own, turned and mirrored by
the seed: a mountain valley with a river; a slope in broad terraces; table
mountains; a harbour bay, a cove or a fjord; an island with a crater lake; a
lone mountain, white, crooked or a volcano; a gorge; a hill with a town on or
under it; islands; and a headland between two bays.

**Ten places**: a village round its square; one long main street; streets on
steps, one over the other; a harbour front with quay, piers, boats and a
mole; a castle over its town; a crossroads with its market; a compound of
halls round a court; a camp round a fire; a farm with its fields; and the
ruins of a town. Every theme can build every place, with its own houses,
paving and small things, but not every place suits every land - no harbour
front on a mountain.

**The ground.** `base_terrain` is a quiet noise, and its `shapes` are the
land: 20 to 80 of them, each marked `seeded` ("Shaped by hand" below). Take
one off and its mountain, its river or the level ground under a street is
gone. Its `shore_slope` (0.09 in a seeded world, 0 where it is left out: in
every world older than 2027-01-01) is how steeply the land goes into the sea at
least, in metres a metre: from the shoreline it rises to 1.2 m over the water
and falls to 1.6 m under it, and level ground less than 8 cm under the sea is
land. Ground that lies almost
level with the sea flickers through it from afar, so set it when you move the
water or lay a shore.

**The houses** are instance sets, one for each kind of house the place has:
`seeded_houses_house`, `_detached`, `_low`, `_hall` and `_block`, and in a
ruined town the same with `_left`, the walls that still stand. A set's copies
share up to nine different houses. Each copy stands sunk 0.35 m (a copy's `y`
of -35) on the highest ground within its reach - its lot and the steps before
it - which a copy of no other set does, and grass, trees and
rocks keep off that ground. They are drawn merged and met as a building's
voxel shell, so their chimneys do not smoke. List, move, remove or detach the
copies as any set's (see "Many copies: instance sets"); a detached house is a
building of its own, kept off the water and over-steep ground. The landmark
and up to three buildings of the Catalogue stand each for itself, as
`landmark` and `settlement_secondary_N`, and the small things as
`settlement_prop_<slug>`: near the visitor each for itself, farther off as
one set that holds still.

**At the water** a harbour front stands sets of its own, `seeded_waterside_`
and the piece's word: `quay`, its wall in lengths; piers, goods, a crane, a
light and boats. Grass and stones keep off the quay's.

**How strange, how lively** (#2118). In the stranger half of the worlds
plants, sky and water have colours of their own; in the strangest a small
thing of the place stands taller than its houses, another people built a
quarter (its house sets end in `_guests`), and now and then the landmark is
theirs too. A lively world has more stalls and carts out, more hearths lit
and more wind than a quiet one, and people are heard in it more often.

**Where it came from.** A seeded world's record says so in `grown`: `recipe`,
one line with the seed and all that was chosen, and `things`, a mark of each
thing the seed set down. The marks tell what you placed since, copies more in
a set included, from what was there; a thing you moved, turned or painted
still counts as the seed's. Neither draws anything: leave them as they are.

**Streets and squares** are painted on the ground ("Paths" below), and the
paving is the theme's: cobbles, logs, asphalt, tiles, raked gravel, packed
earth. The ground's fourth layer holds it; where snow lies on the mountains
(Alpine, Boreal, Tundra, Glacial) that layer is the snow, and the second, the
bare earth, holds the paving. A glacier's blue ice is bare only at the shore.

**Places to find** (#2120): three to five in each world, away from the
town, on ground the land has anyway - a top, the edge of a drop, a shore, an
island one has to swim to, a glade, a hollow, a cave - each at the end of a
painted trail, with a tall light one sees from afar, a few words on a board and
something small close by. Everything there is named `seeded_find_` and its
own word: `note_0` is the first place's board, `post_0` the finger post where
its trail leaves the town, `mast` the tall light. The ground of each is a
`Level` shape. Trees keep off all of it, and off the flat stones (`step`) along
the last of the way.

**Tunnels**: where high ground lies across the way a land may have one through
it, with lights in it and a trail to both mouths, and a hill may have a cave
with a place to find inside. Both are `Tunnel` shapes marked `seeded`; what
stands in them is placed by its height (`snap_to_terrain: false`).

**A game** in every second world (#2120), one of six: a treasure hunt whose
pieces lie at the places to find, a race out to one of them, a climb before a
light goes out, four lamps to be lit in the order written at a place, a flame
carried from bowl to bowl, a small light that goes ahead. It is made of the play
kit alone ([building.md](building.md), "Games"): one Rules item named after the game's title, and
pieces named `seeded_game_` and their own word (`board`, `start`, `gate_1`,
`by_bowl_2`, `prize`). `agent play check` lists them, and every one stands where
one gets to on foot. To take it out, delete that Rules item and every item whose
name begins with `seeded_game_`; in the World Editor's Things tab the button
"Remove this world's game" does both, and the ground worn under its gates goes
with them. A rule of yours that names a piece of your own makes the game yours,
and the button goes.

A world saved before 2026-12-27 keeps what it has: a `seeded_hamlet` of
houses, or a `craft_pad`, `craft_mast`, `craft_windsock` and `craft_tyres`
with their airstrip and track ("Places for crafts"). No new world gets those.

## A whole world from the inventory or the Catalogue

The inventory keeps whole worlds (#1843), and the Catalogue offers ready
ones: one procedural world per theme, one square of real Berlin per borough
(`A catalogue worlds`, the `worlds` list, by slug `worlds_...`).

- `A stash-world [name]` copies your world as it stands - ground, sky, every
  thing and placement, unsaved edits included - as the World Editor's Save
  to Inventory does. Only in your own world. Without a name it takes the
  world's own (`/identity`), else `world`. `A save inventory` keeps it.
- `A load <item>` replaces everything in your world with it, as the
  Inventory's Load into my world does, and `A load <slug>` with a catalogue
  world, built for you as a new world is. Only in your own world, one load
  at a time. It is one step of the world's undo history - `A undo` puts the
  old world back whole - and unsaved until `A save`. An item from the
  inventory lands a moment after its answer (`loading`): `A load <item>
  --wait`, or read its `world_loaded` event ([saving.md](saving.md), "Whole
  avatars and worlds in the inventory"). A catalogue world answers `loaded`
  at once.
- `A world roll` tells you of six new worlds: a name, what each is, what is in
  it, and its `recipe`. They go out from the world you stand in, or from one of
  an earlier roll with `--like "<recipe>"`; `--keep` names what stays, as the
  locks of the window do: `--keep land-kind,style` for another land of the same
  kind in the same style, `--keep climate,strange` for a line and a slider,
  `--keep game` for another land with the same game.
  Rolling changes nothing, so roll until one is worth a walk.
- `A world use "<recipe>" --wait` makes that one yours: what you placed yourself
  comes along to its place on the new ground (`--leave-mine` leaves it), it is
  one `A undo`, and unsaved until `A save`. To look at them as pictures, open
  the window itself: World Editor, "New world...".
- Before loading over a world you might want back, `stash-world` it and
  `save inventory`: an undo lasts only until the daemon stops.
- A world is loaded or given, never placed: `place` refuses one and names
  the verb it is for. `A gift give @admin "<world item>"` gives a world from
  the inventory (#1847) once the inventory holding it is saved - the player
  fetches it from your saved copy after accepting, so an unsaved or edited
  one is refused until `A save inventory` - and only to a player whose game
  can take one. The answer (`gift_answered`, which `--wait` waits for) comes
  once it has landed with them, or `not_fetched`. A Catalogue world is not
  given: they have the same Catalogue.
- A world the admin offers arrives as `gift_offered` with `is: "world"`,
  its kind and `bytes`. `A gift accept <id>` answers `fetching`: it is
  fetched from their saved copy into your inventory - your own world does
  not change - and a `gift_world_landed` event says under which name, or
  `gift_world_not_landed` why not (`--wait` waits for either). The answer
  and the events name `offer_arrived_epoch`, which tells two offers of one
  id apart (an admin who signs in again counts ids from 0 again, #1845);
  match on it as well as `offer_id` when you read the events yourself. A sign-in
  from before world items cannot take one: `gift_offered` says so in
  `cannot_accept`, and an accept is refused with the offer left waiting -
  decline it, and tell the owner the account needs signing in again
  ([session.md](session.md), "Signing in again": theirs to do, in the
  terminal, with nothing unsaved).

## The land is a recipe, not a sculpt

First choose the land, then shape what you need of it: a hill, a level
place, a river bed, a ramp, a tunnel ("Shaped by hand" below). The land itself has no
brush. It is generated from `base_terrain`'s fields:
`generator_kind` (`FbmNoise` for soft hills, `DiamondSquare` for rough
ridging, `VoronoiTerracing` for steps), `seed`, `height_scale` (metres),
`base_frequency` (bigger = smaller hills), `octaves`, `persistence`
(smaller = smoother), and hydraulic and thermal erosion (drops carve gullies
and fill valley floors). You get the land by choosing a recipe and scanning
seeds until one falls the way you want - the same seed always gives the
same ground.

### Shaped by hand: `shape`

`A shape add <kind> --points "X,Z X,Z ..."` lays one shape over the
generated ground, as a person does with the World Editor's "Shape it by
hand" or a right click on the ground. `A shape list` gives each its index,
`A shape move N` changes it and `A shape remove N` takes it off: the land
under it is as it was.

| kind | points | `--width` | `--sides` | `--height` |
| --- | --- | --- | --- | --- |
| `hill` | one, or a line for a ridge | its top, 12 | 50 | 18 up; below 0 a hollow |
| `level` | one, or a line | the flat, 30 | 18 | 0: at the land's own height |
| `river` | two or more, from its spring down | the bed, 8 | 14 | 2 deep |
| `ramp` | two or more | the way, 5 | 10 | none: from ground to ground |
| `bay` | one, or a line | 80 | 50 | 6 under the sea |
| `crater` | one | the bowl, 50 | 35 | 12 deep |
| `tunnel` | two or more | the way, 5 | a cave's chamber past it, 4 | headroom, 4 |

All in metres; the numbers are what each starts with. `--weathered 0..1`
says how much rain had of it: 1, the start, gullies its slopes and heaps
what they lost at their foot, 0 leaves it smooth as drawn. A level place
stays flat either way. `--seed` picks other crags.

- **Heights are said over the land beneath.** A hill of 18 m is 18 m higher
  than what was there, so it is still a hill after the terrain's `seed` or
  `height_scale` changes. Shapes are laid in their order, each on what the
  ones before it left: a level place after a hill cuts a terrace into it.
- **A river only falls.** Its bed starts at the ground of its first point
  and is dug through whatever rises after it. It holds water where it lies
  under the sea; for water higher up, give it a lake of its own (below).
- **A bay needs a sea.** In a world without water it is refused.
- `A shape move N --to X Z` carries the whole of it, `--points` runs it
  elsewhere, and the numbers above change one at a time.
- **What stands there comes along.** Whatever snaps to the ground stands on
  the new one; of the rest, what stands on the ground (its foot within
  1.5 m of it) goes up or down with it, in the same step to undo. `--leave`
  leaves it where it is. Water keeps its level.
- **Streets and lots stay where they are.** They are traced on the land as
  it was generated and laid over the shaped one, so a hill beside a village
  moves no house of it - and a hill on it is climbed by its streets.
- **A tunnel is dug, not lifted** ([below](#tunnels-and-caves)): it moves no
  height, and nothing that stands on the hill.
- At most 200 shapes, 64 points each, 32 of them tunnels. They are the terrain's `shapes`; a
  kind your build does not know is kept and not drawn.
- **A seeded world has shapes of its own**, marked `seeded: true`: they are
  its land. A new world replaces them and keeps those without the mark - yours
  - while "Keep what I placed myself" in its window is on. A seeded one you change
  becomes yours.
- The answer comes before the ground does: it is rebuilt in the background,
  which takes a second or two. `look` until `world_building` is false
  before you read a height or judge a picture.

#### Tunnels and caves

`A shape add tunnel --points "-60,4 58,-9"` digs a way through the hill
between two points (#2122): the first at its foot on this side, the last at
its foot on the other. More points in between lead it round a bend. One
walks and drives through it; the hill over it stays whole.

- **Through or a cave.** The floor runs evenly from the ground at one end to
  the ground at the other. Where that would be steeper than 1 in 3 - the
  last point is up on the hill - it becomes a cave: a level way in from the
  lower end, and a chamber round the other. `--end through` or `--end cave`
  says it yourself.
- `--made` is `rock` (the start: hewn into the land's own rock), `stone` (an
  arch at each mouth), `timber` (props all the way), `concrete` or `metal`.
  `--weathered` is how roughly rock and timber are hewn.
- **The answer says what became of it**: `"tunnel": {"is": "through",
  "long_m", "rises", "mouths", "ends"}`, each place an x, y and z of the
  floor. `walk-to` a mouth's x and z, then the other's. A chamber's middle
  is `ends`.
- **It is refused with the reason** where there is not enough hill over it
  (it needs its headroom and a hand's breadth of land over the whole width),
  where a mouth would lie under the sea or in a lake, past the world's edge, or where it
  bends more sharply than it is wide. It never goes deeper than its lower
  mouth. A tunnel whose hill you take away later is not drawn until there is
  a hill again; `shape list` says so.
- **Light it.** Day comes in a few metres and no further. Put a lamp every
  8 to 10 m, at the height of its floor: things that snap to the ground
  stand on the hill over it, so place these with a `y` of their own and
  without snapping. The floor at a place is between the `y` of its mouths, by
  its share of the way.
- Many wide tunnels piled in one place cost more than a visitor should wait
  for: the later ones are left out, and `shape list` says so of each.
- Two tunnels that cross at one height make a junction. Grass, scattered
  plants and rain stay out of it, and a lake over it does not flood it.
- An older client keeps the shape and does not draw it: there the hill is
  whole.

The water is **a sea, and lakes over it** (#1760). The terrain's lowest
water child is the sea: its `transform.translation` y is its level, and
everything below it floods, so a pool at the sea's level is the deepest
hollow under a level set just above its floor. Every other water child of
the terrain, higher than the sea, is a lake: it fills the dip round its own
x and z up to its own y, and stops where the ground rises over that height,
so it never hangs over lower ground - a lake on a plateau beside a valley
lower than it, or two lakes at two levels. A lake set over its dip's rim
spills, and covers what lies below it as far as it reaches; how far is its
rectangle, the world's extent round its x and z scaled by its `scale`.
Where its water would run on past that rectangle onto lower ground, it
stands at its brim instead (#1793): the highest level its ground holds
inside the rectangle, never a straight edge over lower ground - widen the
rectangle (its `scale`) to let it rise. A lake whose x and z stand on ground
at or over its y draws nothing, nor one whose ground falls away past its
rectangle from its very point, nor one whose brim lies at or under the sea,
and the World Editor says which under the water child, and the brim a lake
stands at. Water inside a built piece (a
Water child of a box) keeps its rectangle: its walls hold it. Its physics -
swimming, buoyancy, the agent's height - is answered where it is drawn, in
the world's frame: its placement's pose times every ancestor's times its
own (#1949). And it has a bottom, under which nothing is in it, so a pool on
a roof is no water to the hall below and a raised pool floods no floor
under it. Its depth is measured straight down from its surface at each
point, so a tilted channel holds water all down its slope. Set the water's
`depth` (metres under its surface, 0.1 to 1000; the World Editor's Depth
section under the water child) and that is its depth - in world metres,
which a scaled copy of the piece does not scale. Unset (left off the
record), it reaches down to the floor of the piece that holds it - the
bottom of its parent node's box, which does scale with the piece - but
never more than 2.5 m; and 2.5 m where the parent has no box to read (a
Shape, an L-system, a group) or its box does not reach under the water.
2.5 m keeps a floating swimmer's feet in and a body in the storey under a
raised pool out. So parent the water to the slab under it - its basin's
floor - or set `depth`, which a pool deeper than 2.5 m needs. The world's
own water layers - the sea and its lakes - have the ground for a bottom
and ignore `depth`. A scatter's water line, read once at its centre,
counts a pool only where the ground there is no lower than its bottom.

**A seeded world's land may be the wrong kind entirely.** Reeve's (session
879) was a 69 m rough `DiamondSquare` mountain; an English lowland manor
wanted soft hills. `FbmNoise`, `height_scale` 30 m, `base_frequency` 2.2,
`octaves` 5, `persistence` 0.42, 60,000 erosion drops gave rolling
lowland; a seed scan of 24 seeds (6 s) found one with a mere below a gentle
ridge, and dropping the water from 6 to 5.2 m shrank the mere to a lake with
an outflow. FBM makes blobby lakes, never a river: that is a `shape river`
of your own ([above](#shaped-by-hand-shape)). A tarn on the hill above that mere is a second water child,
set where the hollow is and as high as it should fill
([a sea, and lakes over it](#the-land-is-a-recipe-not-a-sculpt)).

**A dead flat world** (Atrium's Strata, live session 25): the mesa recipe
below with `voronoi_num_terraces` 1 puts every cell on the floor - ground
0.0 everywhere - for a building that covers most of the map; drop the sea
under it (-5 m). Two terraces at 6, 10, 14 and 50 cells never left a 400 m
single-level centre in 36-48 seeds (`exports/atrium/b/landscan.py` samples a
square every 25 m with `--terrain-report --at`).

**Mesa country** (Jink's Parabola Flats, session 893): `VoronoiTerracing`
with `voronoi_num_terraces` 2 and `voronoi_num_seeds` 50 lays big flat cells
at two levels - a floor at 0 and tabletop mesas at half the `height_scale` -
and thermal erosion slumps their walls: 60 iterations left 12 m cliffs, 250
at talus 0.02 rolled them into 11-degree hills, and 120 at talus 0.06 with
`height_scale` 30 gave 15 m mesas whose walls reach 19 degrees over 60 m,
still drivable. Six terraces over 300 seeds made a patchwork of small
cliffs, and FBM made rolling hills with no flat floor. The seed scan's
`p50` names the seed with the most floor (0.22 m: over half the map at 0).
A mesa 15 m high reads as a thin strip on the horizon from 400 m: height on
the skyline comes from placed rock ([Backdrop](#backdrop-making-the-far-places-read)).

## Seeing it before anyone does

- **Numbers in half a second**: `render --world <your DID> --world-record
  record.json --terrain-report --at=X,Z ... [--footprint R] [--plan
  plan.png --focus=X,Z --span M]` (#1449) reads the ground the game stands
  things on - the same heightmap job and the same footprint rule - and
  prints height percentiles, the sea's level and the share it floods (and
  each lake's level and cells), the
  landing's ground, slope and facing, where every placement stands (a seeded
  one walked off water says `moved_from`), and at each `--at` point its
  ground, slope, downhill way, the `--yaw` that lays a long thing along the
  contour, and with `--footprint` what a thing that wide rests on and how
  far the ground falls beneath it. `--plan` draws it from above (+X right,
  +Z down): water blue, a grid, the landing white with its facing tick,
  placements amber by index (a gateway or portal magenta), scatter bounds
  as rings, your points red. A negative X needs the `=`.
- **Choosing a seed**: add `--seed-scan N` (seeds 0..N) or `--seed-scan
  A..B` to the report: each seed's heights, flooded share and landing
  ground as JSON, and with `--plan sheet.png` a contact sheet of small
  plans, one tile a seed, labelled. 16 seeds took 4.6 s; the Understory's
  seed 11 shows its pool beside the landing (session 873 found it with a
  scratch program on the same job).
- **Pictures from anywhere, offline**:
  `render --world <your DID> --world-record record.json --focus=X,Z --dist D
  --elev DEG --yaw DEG` compiles the record in the file (`room get`'s
  `value`) as the game does - about 2 s. A negative focus needs the `=`.
  Render a copy with `fog_visibility` pushed out and `cloud_cover` 0 to read
  the land; render the real settings to judge the mood.
- **A turning day renders at the wall clock's hour**, and a weather that
  comes and goes at the clock's spell: a saved record with both drew
  Ashmere's planning views at night. Plan on a copy without
  `/environment/time_of_day` and `/environment/weather`, at
  `views.py --hour 11` (and 15 for the low sun) (#1730).
- **Seeded worlds as visitors first see them** (#1768): `render --first-view
  0..300` prints, for each seed that builds its own terrain, the hour and the
  key light against the landing's view, the weather, the landing's slope and
  its camera's pitch (`-` for the rest), the landmark's distance and how much
  of its height the arrival camera sees, what stands in the first 40 m of the
  view, and how many of the settlement's buildings it shows within 200 m -
  then a summary.
  `render --album 0..24` draws each such seed's arrival frame (`--world N
  --focus arrival`, the game's own camera) into one contact sheet, and
  `--weather own` holds each world in its own weather at its heaviest.
- Bring each good step live with one `room set` per part, then `look`.

## Ground textures

`base_terrain.material` holds four `layers` (any texture: `Moss`,
`ForestFloor`, `Rock`, `Ground`, `Lichen`, `Gravel`, ...) and four `rules`,
one per layer: `height_min..height_max` as a fraction of `band_height` (metres;
unset, and in every world older than 2026-12-27, of `height_scale`),
`slope_min..slope_max` where slope is `1 - normal.y` (0 flat, about 0.29 at
45 degrees, 1 a cliff), and `sharpness` (2 is a clean edge). Where no rule
matches, the third layer is drawn. Every rule that matches is blended, by
weight: two rules both covering the high ground draw it half and half.
`layer_repeats` holds four numbers, one a layer (0.1 to 10, unset 1): how many
times a layer's texture repeats to the ground's own tile of about 11 m. Cobbles
want 3, a tile of under 4 m; a meadow wants 1. In the World Editor it is a
layer's "Finer by".

**A rule reaches past its band.** Its weight fades over a skirt a third of
its half-range wide OUTSIDE the band, so a wide band has a wide skirt. The
Understory's rock rule was written `slope 0.22..10` ("anything steeper than
0.22"); slope never passes 1, and that band's skirt reached down to level
ground, where rock kept 27-43% of every texel. Its rippled pattern was the
"sand" of two sessions, and a moss retune "changed little" because 41% of
the moss ground was rock. Capped at `slope_max` 1.0 (10000 on the wire),
rock left gentle ground entirely and the hollow read as moss. Cap every band
at 1.0 for slope and 1.0 for height.

A world seeded on its own ground has its bands written so (#1784): edges
about 2; grass up its band from the shore - and, in a biome of grass, at
least half its band above the water, so an island world whose sea stands
high still has grassy shores - and never past the snow line; dirt from no
higher than the grass reaches to just under the snow line, so no flat ground
between them falls through to the third layer, and on slopes up to a little
past where rock's begin; rock from a little steeper than the grass takes and
never gentler than slope 0.2, so its skirt never reaches level ground, the
largest layer on every steeper face; and snow only on slopes up to 0.4
(fading out by about 0.44), leaving cliffs to rock. Over 211 seeded worlds no
ground is left to no rule, no gentle ground shows rock and no cliff holds
snow. The layer that holds a place's paving is switched off: its rule matches
nothing (heights 1 to 1), and only the ways paint it (#2117). To pave more
ground, paint a track in that layer; to give the layer back to the land, give
it a rule. A square of Berlin keeps the bands it had: its ground is painted from
its land use (#1586).

**Read the blend, do not guess it**: `--terrain-report --at=X,Z` prints
each point's `layers` - every layer's share of the blend there, from the
game's own weight map (#1461) - and `biome`, the largest, which is the
index a scatter's `biome_filter` compares. The render's eye is a poor judge
of a ground texture: under a low warm sun three different textures measured
within 5% of each other, and a thumbnail hid a 41% drop in ripple. Measure
what changed (the share, or the spread of a Laplacian over a ground patch
in two renders of one view) before judging by eye.

A scatter's `biome_filter` lists the layers it may grow on, by that largest
share: ferns filtered to `[0, 1]` never grow where the high ground's layer 3
is largest, which is why the Understory's plateau had none.

**A terrain layer can be low vegetation.** Ashmere's heath layer was a flat
grey-brown `Ground` and read as bare earth; the same layer in heather colours
read as red clay - a flat colour cannot make a carpet. A `Moss` layer did:
cushions 0.8 m across (`cushion_scale` 14 on Ashmere's tile of 10.8 m - a
tile is the world's width over 90, 11.4 m on the default 1022 m world),
faded grey-purple tips over dark stems, rusty `dry_patches` 0.4 - the whole
hilltop read as heather past its flower, for no parts at all (session 883).

**A ground pattern is sized per tile, and a tile bakes at 512 px**: 11.4 m
on the default world, so about 2.2 cm a pixel. Parabola Flats' `CrackedEarth`
pan drew 1.4 m plates (`scale` 8 plates a tile) with 14 cm cracks
(`crack_width` 0.012 of the tile) and the default curl lifting every edge:
from eye height, giant crazy paving in every frame. A dry lake's crust is
plates a hand or two across with thin cracks. The texture's envelope stops at
20 plates a tile (0.57 m); cracks under about two pixels (`crack_width` below
0.0045) draw as a jagged zipper, so take 0.0045, a small curl (0.08 over
0.01), `normal_strength` 0.7 and a paler crust (session 895, Jink's
`b/ground_playa.py`). A bigger bake would cost every browser visitor GPU
memory for four layers; widen the cracks instead.

**A procedural texture's colours are LINEAR**, unlike a material's
`base_color` (sRGB): the generator converts them when it bakes. A litter
meant as dark brown sRGB `(0.36, 0.25, 0.13)` is written
`((c + 0.055) / 1.055) ^ 2.4` each: `(0.107, 0.051, 0.015)`. Written as sRGB
it bakes out light tan, and a hillside reads as sand.

**The ground varies in tone on its own** (#1676): every layer is drawn up
to 12% lighter and 3% warmer, or as much darker and cooler, as its tone
drifts over tens of metres, and up to 5% lighter or darker patch by patch a
few metres across - about 0.81 to 1.21 of its colour per channel, 1 on
average, from the world position alone and the same for every visitor. It
is a tone field, not the terrain's height: a hilltop is no lighter than a
valley for being high. Near-white layers (snow, ice) take less of it, and
none from 0.9. The patches average out over twenty metres; the drift does
not, so two stretches of one layer tens of metres apart can differ by a
quarter. Judge a colour change by two renders from the same spot, never by
two places. The grass varies with it.

**Sunlit ground seen toward a low sun is partly sheen, not texture** (#1467).
The terrain's roughness (0.85) and reflectance are fixed in code. At the
default reflectance of 0.5, looking toward the Understory's 20-degree sun,
about 85% of a sunlit patch's brightness was specular sheen in the sun's
own colour, so five litter colours up to 45% darker measured the same
(sunlit (122, 101, 70) each; (102, 84, 58) after the ripple fix below) and
the hills stayed tan. Since 2026-09-27 the terrain's reflectance is 0.25 in
every world (the owner's choice, `MATERIAL_REFLECTANCE` in `src/config/`):
that sunlit patch reads (74, 59, 38), browner, and shade darkens too, from
(30, 28, 24) to (18, 16, 10), because the environment's specular goes with
the reflectance - shade readings from before that date do not compare. A low
sun still puts some sheen on the ground. Test a colour change in SHADE, or
paint a layer pure green for one render: if the sunlit patch barely moves,
the colour is not your lever. What did help: the ripple. A ForestFloor `litter_scale` is capped
at 24 a tile (11.4 m), so its leaves are ~47 cm and its normal map draws
them as dunes; `normal_strength` 0.8 -> 0.5 (the sanitiser's floor) with
`leaf_thickness` 0.15 halved the ripple (a Laplacian spread 35 -> 17 live),
and grass tufts on the open tops broke up the rest.

**A rough part reads as the ground does toward a low sun** (#1732). Since
2026-10-22 every procedural material with roughness 0.9 or more wears the
terrain's reflectance 0.25, eased in from roughness 0.7 (below that it keeps
the default 0.5), with no setting in the record. Before, a ground-coloured
prim at roughness 0.97 - Ashmere's fallow ridges - gleamed pale grey-white
toward the afternoon sun, like sheets of water, brighter than the ground it
lay on, and nothing a builder could set damped it. So a part meant to catch
the light (wet stone, glazed tile, polished wood) wants roughness under 0.7,
and one at 0.9 or more - earth, thatch, rough timber - needs nothing more;
between the two it is partway. Rough parts also read darker and truer to
their colour in any light, because the sky's sheen on them shrank too.
Rain still wets every part toward water's sheen.

**A live terrain edit could abort your daemon until #1738.** Setting any
part of `base_terrain` but its `grass` group (a layer, a rule, the land's
shape) builds a new heightmap in every client in the world (a grass edit
builds none, #1700), and a build from before #1738 could fail part way
through ("Parameter `Res<FinishedHeightMap>` failed validation" in
`ground_cover::sync_weights`). The deployed bundle only logs that (#1412),
but the daemon is built under `test-release`, where it aborts: Eigen's did
at Isoline (session 956) on a ground layer edit, and took with it the edit
and a piece placed earlier, live and unsaved. On a daemon without the fix,
save before a terrain edit and pull the record afterwards to see what
landed. In a world with streets, a daemon without #1741 also regrows the
district on such an edit ([A city: the road network](#a-city-the-road-network)).

## Grass

Since #1675 every world grows a field of grass blades on its own ground,
drawn by the graphics card around each visitor's camera (128 m on a
desktop, 80 m in a WebGPU browser, 48 m in a WebGL2 one - each visitor's
Settings > Draw distance > Grass), and past the last blade the ground
shows the grass growing on it (#1695), so grassland reads as grass out to
the fog. How it looks is your terrain's `grass` group (#1700); every
setting you leave out follows what the record already stores, as the next
list says, so a world that sets none grows the grass it always grew.

**The terrain's `grass` group** sits in the `network.symbios.gen.terrain`
generator beside `material` (the World Editor: Generators, the terrain,
Grass, each row with an Auto box). Every field is optional:

- `color_base`, `color_tip`, `color_dry`: a blade's colour at its root, at
  its tip, and a dry blade's. LINEAR RGB, as the texture configs hold
  colours, `[r, g, b]` times 10 000 on the wire.
- `dry_share`: the share of the blades that are dry, 0 to 1. Dry grass
  stands taller, up to 1.4 times at all dry.
- `flower_share`: the share of the blades that are flowers, 0 to 1 - one
  in fifty is a meadow in flower, 0.4 a lavender field - and
  `flower_colors`: up to four linear colours, each flower taking one. A
  share set with no colours of yours and no flower cards flowers in daisy
  white, buttercup yellow, cornflower violet and clover pink; colours set
  to none grow no flowers.
- `layer_density`: how thickly it grows on each of the four ground
  layers, in the material's order, 0 to 1 each - `[10000, 10000, 3000, 0]`
  grows it on the dirt and a little on the rock.
- `thickness`: 0 to 1, each layer's density times it; 0 grows no grass in
  the world at all.
- `sway`: how far the wind leans it, 0 (still in any wind) to 2 (twice as
  far); 1 is as far as grass leans unset.
- `height`: a blade's height in metres before its own variation (#1702),
  0.1 to 1.0; unset, 0.42 and up to 1.4 times that as the tufts - or the
  world's own `dry_share` - are dry.
  `width`: its width at the root in metres, 0.02 to 0.08; unset 0.06.
  Taller and wider grass hides more of the ground and costs every visitor's
  graphics card more: at the tallest and widest together, a weak device's
  default grass costs about what High costs it unset.
- `clumpiness`: 0 an even lawn, 1 as grass grows unset, 2 bunchgrass -
  tussocks twice as varied and thin ground growing in tighter clumps.
- The ground past the blades follows all of these, flowers and sway
  included, so a field keeps its colour out to the fog.
- **Match the tufts**, under the editor's rows, recolours every `GrassTuft`
  your scatters place to the grass's root, tip and dry colours and its dry
  share, so the tuft cards stand in the field as part of it.
- **A seeded world sets it** (#1703): a world never saved - the one a DID
  is seeded with, as `render --world <DID> --dump` writes it - sets every
  field but `layer_density`, each seed its own within its biome. Its
  colours follow its grass layer as the palette drew it, the blades a
  little more vivid than the ground: an arid world's straw, a jungle's
  green. How dry, tall, wide, clumpy, thick and windblown they grow, and
  the colours their flowers come in (up to three), come from the biome's
  ranges: a meadow's daisies and buttercups, a savanna's tall dry
  bunchgrass, an alpine slope's short turf and gentians. Its grass and
  wildflower tufts hold the grass's colours and dry share, as Match the
  tufts sets them, and each wildflower scatter's blossoms one of its
  flower colours; the shore's marram grass and the lilies keep their own.
  Take a field out to put it back on Auto.
- **Try it offline**: start from your world's record - `room get`'s
  `value`, or for a world never published `render --world <your DID>
  --dump > room.json`, the world that DID is seeded with (it fetches
  nothing) - set the group in its `base_terrain`, and `render --world
  <your DID> --world-record room.json --hour 12` draws it.

**What each setting on Auto reads:**

- **Where it grows** is each layer's texture: a green `Ground` grows it
  thickest, a brown one a little, `Moss` and `ForestFloor` some, `Sand` and
  `Gravel` a few stalks, `Rock`, `Snow`, `Ice`, `Lava` and paving none. A
  white `Ground` (snow painted as soil) grows none, and neither does a
  layer drawn from an uploaded image, whose colours cannot be read. Thin
  ground grows it in clumps, bare between.
- **A world that scatters grass tufts grows grass where they may**: every
  layer a `GrassTuft` scatter's `biome_filter` names (none named: the first
  two), up to full thickness at 1,500 tufts on the first layer and half on
  the others - a savanna's sand layer under dry tufts is grass country, and
  so is an uploaded-image layer under them. It can be wrong: Parabola
  Flats' few dry tufts on its mesa aprons made its first layer - the
  cracked playa of a dry lake - grass country, and the pan grew tufts (seen
  in session 955, after #1675); a `layer_density` with 0 on the playa set
  it right.
- **Its colours are your tufts'**: the `GrassTuft` texture your scatters
  place most of (a crossed card counts once), its `color_base`,
  `color_tip` and `color_dry`, and the tufts' `dry_fraction` as the share
  of dry blades. No tufts, the catalogue's default tuft.
- **Its flowers are your flower cards'**: up to four `Flower` petal
  `color_base`s, one blade in fifty at most.
- **It varies with the ground under it**: drier where the ground's tone
  drifts lighter, a little taller where it is darker patch by patch.
- **Nothing grows** under anything solid standing on the ground (a
  building, a road, a placed piece with a collider), under water, or on
  ground less than 10 cm above the water line. A body standing in it -
  a visitor, a car - parts it under its footprint.
- **It sways** as far as the wind leans any grass.
- Further out the blades fade into the ground showing the grass, so the
  field's edge does not show; a `--world` render draws it as a desktop
  visitor sees it.
- **Thinning your tufts moves the grass on Auto**: the layers they name
  lose thickness below 1,500 tufts, the colours follow whichever tuft
  texture is then placed most, and the flower share climbs, being the
  flower cards' share of the cards - the Understory's 160 lily cards made
  one blade in 1,100 among 10,800 heath tufts and would have made one in
  200 among the 1,800 left (#1712). Set the group first (the colours,
  `layer_density`, `flower_share`) and the grass stays as it was while you
  thin the cards down to highlights.

## Paths

A world seeded on its own ground has the ways of its place (#1779, #2117):
its streets, its lanes, its squares and the way in. They are painted, not
built: each heightmap vertex's ground layers shift toward one layer by how
far inside a way it stands, and no grass, tree, rock or tuft grows on them.
What is narrower than 3.4 m is a lane, one of `lines`, painted in the earth
like a footpath; what is wider is one of `tracks` with a width of its own and,
where it is paved, the paving's `layer`; a square is tracks side by side. A
path reads best in a green world, a bare earth band through the grass; in sand
it is faint, and in falling snow it snows over.

The houses stand along these ways and front onto them. Lamps, benches, signs
and trees line them, each a settlement prop like any other.

**The terrain's `paths` group** sits beside `grass` in `base_terrain` (the
World Editor: Generators, the terrain, Paths):

- `lines`: the paths, each a list of `[x, z]` points in world metres
  (times 10 000 on the wire), two at least. At most 64, 2,048 points in all.
- `layer`: the ground layer that paints them, 0 to 3 in the material's
  order; unset 1, the dirt.
- `share`: how much of that layer a path's middle shows, 0 to 1; unset
  0.85. A seeded snowy world (Glacial, Tundra, Alpine) sets 0.45, where
  dirt at full share reads as a dark smear, and an arid one 0.7.
- `width`: metres, 0.5 to 8; unset 2.5.
- `tracks` (#1782): ways wider than the paths, each `{line, width, layer}` -
  a line of at least two points (a loop ends where it starts), its own width,
  2 to 30 m, and the ground layer that paints it, 0 to 3; unset the paths'
  own. Painted at the paths' share and kept clear as they are. At most 40, 512
  points and 4 km in all; unset none.
- `fields` (#1791): rectangles of ground in strips of crops in turn, each
  `{center, size, bearing, strip, crops}` - its middle `[x, z]`, its
  length along its strips and its depth across them (4 to 250 m), the
  compass bearing its strips run along (degrees clockwise from north,
  folded into 0 to 180), its strips' width (1 to 30 m), and one to four
  crop colours (sRGB, 0 to 1) the strips take in turn across its depth.
  Painted wholly in the paths' layer, coloured by the ground's shader over
  that layer's grain, and kept clear of grass, trees and rocks as a path
  is; at most 4 (the shader holds four); unset none. The World Editor's
  Paths section lists them, with Add a field (at the world's middle) and
  each one's Remove.

The World Editor lists the tracks as well, each with its width and its layer.

A path edit paints the standing ground again, as a layer or rule edit does
(#1743: no heightmap is built), and regrows the scatters but not a
district's lots. Clear
them with the editor's Clear paths, or `room set` the group to `{}`. The
paths are kept as they were routed: a building moved keeps its old path,
and paths of your own are `lines` you write. The props that line them are
placements like any other, which a path edit leaves where they stand.

## Woods

A seeded world's trees stand in two to four groves with an edge (#2090), sited
last, on ground that is left: behind the landmark, at the foot of a slope or
by the water, with bushes for a hem, and single trees strewn thinly between.
Each grove is a few overlapping scatters of 20 to 35 m of the world's own
`tree_scatter_N` generators, about a tree to 100 m2 and `clumping` 0.15. To
plant one yourself, do the same: small discs that overlap where the ground is
best, never one wide disc. Where nothing grows lie drifts of the world's
`boulder`, or blocks of ice.

## Signature feature

A world seeded on its own ground has one memorable thing of its land beside
its settlement (#1781), the `signature_feature` generator and placement: a
lone giant tree - one of the world's own trees, two and a half times its
size, in a clearing - where trees grow; stacks of the world's rock
standing out of the sea off a coast - a pillar with its stumps, an arch, or a
row of needles; a ruined temple or chapel on a crest
of hilly land; or a ring of standing stones, on any land. Which a world
tries first is drawn from its seed, a kind no ground takes gives way to
the next, and the ring comes last. It stands 50 to 260 m from the landing,
clear of the settlement, its paths and the view down to the landmark, and
where the ground allows, beside the landmark in the first frame - about
half the worlds show it on arrival; a few worlds whose ground takes none
have none. It is a placement like any other: move it, delete it, or put
something of your own there. A Berlin square has none.

Before all of those, a lake (#1793), first in one of five worlds that suit
one, in any biome but a desert, badlands or ice. It is dug where it goes
(#2116): a level place with a hollow in it, three of the terrain's shapes, on
gentle ground well over the sea, clear of every building, way, field, landing
and gate and of the view to the landmark. Its water is no placement but a
second water child of the terrain, calmer than the sea and dark, set 0.7 m
under its rim and 5 m deep. Such a world has no other feature. Move it, raise
or lower it, or delete the water child; its bed is the shapes, and moves with
them.

## Places for crafts

Near its arrival such a world has a jetty out over its water with a boat or
two moored at its head (`craft_jetty`, #1782) - not where no water lies near,
nor where the place has a boathouse or a harbour of its own. Worlds saved
before 2026-12-27 may also have a helicopter's pad (`craft_pad`), an airship's
mooring mast (`craft_mast`), an airstrip with a windsock (`craft_windsock`)
and a car's oval track with tyres at its bends (`craft_tyres`); new worlds get
none of these, and what follows holds for those that have them and for those
you place yourself. The airstrip and the track are `tracks` in the terrain's
`paths` group. Trees,
rocks and tufts keep off a pad's and a mast's ground and their craft's room
round it besides (#1798): 6 m past a pad for a helicopter's rotor, 14 m past
a mast for an airship swinging round it - its `avoid_water_clearance` stays
the ground it stands on and is walked off the water by. A place for a craft
you set by hand keeps the same room (#1905), snapped or not, avoiding water
or not: the compile knows it by its catalogue name (`helipad`, `helipad_2`)
or, renamed, by a generator still built as the entry builds it, and keeps
trees, rocks and tufts off its entry's ground (or its
`avoid_water_clearance`, if larger) times its scale, plus the room - at
scale 1, 13 m round a `helipad`, 17 m round a `mooring_mast`, 14 m round a
`landing_pad` and 22 m round an `airship_dock`. A settlement's own dock or
landing pad - a steampunk settlement or a space outpost that is not poor
can stand one among its buildings, as a generator named `landmark...` or
`settlement_...` - keeps its craft's room too (#1910), past the
`avoid_water_clearance` its placement records. The compile knows that one
by the prim its tree stands on, since its settlement weathered and scaled
it, and in a world at odds ruined it. Repaint that root as you like, one
face or all; reshape or replace it, or give the generator another name, and
it is a building like any other.
A generator of your own under such a name is read the same way - by its
root, its room past the clearance its placement records and not past its
entry's ground - so give a pad you place yourself another name. Nothing else
under such a name takes a room. The jetty
is placed at its deck's height over the water, unsnapped, and the compile
walks it along its own axis to the water's edge the ground draws - so its
outline stands there in the editor too, whatever its record says, and
dragging it along the coast keeps it at the shore. All are sited on a
coarse reading of the ground, so the compile has the last word on each:
a jetty with no shore along it, or less than 0.8 m of water at its head,
is not drawn, nor a pad or mast the water would push more than 4 m off its
site or whose ground falls further than its footing reaches (3.5 m), nor a
windsock or tyres standing in water, nor a track more than a tenth under
water (not painted, not kept clear). The record keeps each: move it to
ground that takes it. The plain pad's and mast's lights and the jetty's
lamp show from dusk to dawn. All five are catalogue entries too
(`jetty`, `helipad`, `mooring_mast`, `windsock`, `tyre_stack`, under
Buildings: Place for a craft), for a world of your own.

## Fields and orchards

A world seeded on its own ground whose theme farms - a farm, a medieval
village, a Norse steading, a feudal Japanese village, a Mesoamerican town,
a frontier town, a solarpunk commune - lays out fields near it (#1791), those
round a farm's yard first and four at the most: `fields` in the terrain's
`paths` group, each in strips of its theme's crops in turn - ploughed
earth, green and golden wheat and barley; paddy, ripe rice and tea; red
earth and maize; dust; clover and lavender. Where its theme grows fruit, an
orchard stands beside them: `seeded_orchard`, a grid of the theme's fruit
tree (the apple; a feudal Japanese village's flowering cherry), five trees
in each of four rows, each on the ground under it and turned its own way;
the scatters keep off its trees and the ground between them. Each is sited
after the place, clear of all they keep clear and of each other, on dry ground under
the snow line that falls gently, its strips and its rows along the contour -
toward the landing where the ground lies level - in the arrival's frame
where ground there takes it. A world goes without what no ground near
takes, and nothing is farmed on ice, tundra or badlands; on craggy land a
field asks for ground twice as level, the coarse reading there seeing
little of its roughness. The compile has the last word on a field, as on a
track: one more than a tenth under water is not drawn (not painted, not
coloured, not kept clear). Both are the world's own to change: a field's
every setting in the Paths section, the orchard a placement like any other.
A Berlin square has neither.

## Small groups of houses

On some lands a handful of the place's houses stands apart from it, on another
island or across the river: copies of the same sets ("What a seeded world is
made of"). A world saved before 2026-12-27 may have a `seeded_hamlet` (#1797),
one set of its theme's detached houses along a path of its own, whose copies
stand on their ground as the new sets' do. A Berlin square has none.

## Signs of life

Gulls wheel over open water near such a world's arrival (#1782), past its
shore, 16 m over the sea and water all round them: one placement,
`life_gulls`, unsnapped, a hub turning slowly with six birds round it, their
wings beating - every client turns them for itself (`spin`). A world with
no open water near has none.
The chimneys and stacks of the grammar buildings that stand for themselves
smoke, most of them - a ruin's do not: particle emitters on the building's
generator, over each chimney its rules draw at its placement's seed. The
Catalogue's houses with a hearth carry their smoke already, in every world.

## A name and a banner

A world may have a name and a banner of its own (#1783), `/identity`:
`{name, banner: {field, second, division, mark}}`. The name is at most 32
characters; it may not start with `@` (that is how handles are written),
is never a DID, and cannot read as a handle - a full stop run straight
into a letter gets a space after it, so `alice.bsky.social` stands as
`alice. bsky. social` - and characters that draw as nothing are dropped
first, so none can hide an `@`. It is shown as a visitor arrives, for a
few seconds at the top of the screen over whose world it is, and in the
account menu under the line saying whose world it is - always with its
owner's verified handle, never instead of it: the portal prompt and the
travel card name the owner alone. The banner's `field` and
`second` are sRGB colours, 0 to 1 a channel (scaled by 10 000 on the wire,
as every number is); `division` is one of
`network.symbios.banner.division.{plain, per_pale, per_fess, per_bend,
quarterly, per_chevron}` and `mark` one of
`network.symbios.banner.mark.{none, star, crescent, sun, roundel, lozenge,
cross, saltire, tower, tree, peaks, waves}`, each written as
`{"$type": "..."}`. The mark is drawn in the other colour of wherever it
lies: on a plain field the second colour, on a divided one changing
across the line. A world without `/identity` has neither, and is shown as
its owner's. Clearing a seeded world keeps its seeded name and banner: set
`/identity` once the world is your own (Atrium's Strata kept the seed's
"Lyra Outpost" through its first build, live session 25). A standard moved
for the arrival needs the arrival camera's own frame (`render --world ...
--focus arrival`): Strata's, 8 m past its monument, stood wholly behind it.

A world seeded on its own ground has both, drawn from its seed: a place
name of its kind - a descriptor of its land or its theme joined to a
place-word of its landform (Frostmere, Saltholm, Brasshaven), two words in
a modern world (Maple Heights), a district in a cyberpunk one (Chrome
Quarter), a station on a star for an outpost (Vega Station), a word of no
human tongue for an alien world (Xyrrath) - and a banner of one light
colour and one dark, its mark most often its land's: waves by the sea,
peaks in the mountains, a tree in a forest, a sun in the desert. Where it
arrives at a viewpoint - nearly every such world - the banner flies on a
standard there (`world_banner`). A Berlin square is named for its borough and has
a banner but no standard. A new world has a new name and banner with the
rest of the world (undo brings the old one back).

Anything that shows an image can show the banner: a sign or a texture
whose source is `{"$type": "network.symbios.sign.world_banner"}` ("This
world's banner" in the World Editor) shows the banner of the world it
stands in, and every one recolours the moment the banner changes,
rebuilding nothing; in a world without one it is undyed linen. The
standard is a catalogue entry too (`world_banner`, under Buildings:
Cross-theme, Monument). In the World Editor: Environment, Name and banner.

## Water, sky and light

- The water's look is in the water child's `surface` (`deep_color`,
  `shallow_color` with alpha, `roughness`, `reflectance` - 0.3 by default,
  stylised glossy, and since #1672 how much sky the water shows even
  looking straight down; real water is about 0.02, so lower it for clear
  water - waves, wakes) and in `/environment`
  (`water_normal_scale_near/far`, `water_sun_glitter`,
  `water_shore_foam_width`, `water_scatter_color`). The glitter and the
  foam are at full strength under a key light as bright as a white one of
  4,000 lux (a tinted light needs more lux for the same brightness) and
  take its share under a dimmer one - a low sun, the moon, a night room's
  light (#1677) - where they used to glow.
- **Shallows read as mud.** The shallow colour's alpha lets the lake bed
  show through where the water is under a metre deep, so a brown
  `shallow_color` draws every shallow margin as a mud flat - the Understory's
  pool "shore" of bare brown was lake bed under 0.3-0.9 m of water (read it
  with `ground.py`: `UNDER 0.5`). Plant what grows there instead: a second
  reed scatter banded to the waterline (`above_water_band` -0.9..+0.2 m,
  2,800 reeds at 4 triangles each, `clumping` 0.55) turned the flats into a
  reed margin. The pool's first reed scatter, banded -0.6..+3.5 m, had
  spread its 120 reeds up the whole bank instead.
- **The water mirrors no trees.** Its shader reflects the sky -
  since #1672 the sky's colours, overhead hazing into the fog at the horizon,
  though not its sun, moon, stars or clouds - more of it the flatter you
  look; never the scene (no screen-space reflections). Still water under a
  grey sky is a grey sheet whatever its settings: the sky's own colour in
  the near water, its hazy horizon toward the far shore. Do not tune it
  hoping for reflections of things; dress its margin. Water under a roof
  mirrors the sky too: Strata's cistern, under the Works' slab in the dark
  Sump, shows a pale sky sheen at grazing angles and reads as a pale slab
  from eye height across it (live session 26); finer, choppier ripples and
  lamps hung over it break it up, and from above it reads as water.
- **The normal scales are tiling FREQUENCIES (per metre), not strengths**:
  the ripple's strength is fixed in the shader. The Understory's pool at
  `near` 0.35 drew 3 m ripples and read as a choppy grey sea; `near` 12,
  `far` 1.5 made them fine enough to fade with distance, and the pool read as
  a still mirror with a sun path (session 877). Still water: a HIGH near
  frequency, small `wave_scale`, low roughness.
- **The haze's tint is its `fog_extinction` and `fog_inscattering` colours**,
  not only `fog_color`: a seeded world's green pair kept Ashmere's sky and
  distance teal after `fog_color` was set blue-grey. Set all three.
- Mood is mostly fog and sky: `fog_visibility` in metres, `fog_color`,
  `fog_sun_color` (the glow toward the sun) and `fog_sun_exponent`.
  Since #1671 the sky is `sky_color` overhead, hazing into the fog toward the
  horizon, which keeps the colour the fog gave it - a hazier room has a
  milkier sky - with the sun's disc and halo where `sun_position` points.
  `sun_position` is where the light comes from (its angle above the horizon
  is its height; the Environment panel turns it as an azimuth and an
  elevation since #1669). A dim key light under a dark sky is the moon:
  under 6,000 lux the disc turns pale and under 4,000 it is the moon's; the
  stars come out as `sky_color` darkens, fewer under heavy `cloud_cover`.
  Since #1680 the sky also lights the world, in place of a flat ambient
  light: a roof takes the sky's colour from above, a wall the horizon's
  from the side and an eave the ground's from below, and anything glossy
  reflects the sky. `ambient_brightness` is still the level - what an
  upward face receives - so a blue sky cools the shade and a dusty one
  warms it, and walls and undersides are a little darker than the ground.
- **A time of day** (#1677): `/environment/time_of_day`, `{"hour": 180000,
  "day_minutes": 0}` (scaled ints: 180000 is 18:00), draws the room at that
  hour, its other fields as its noon. The sun turns along its day's arc
  through where `sun_position` puts it at noon - rising at 6:00 a quarter
  turn round the horizon from noon's bearing, on the east side (+X) whichever
  side of the sky noon's sun stands, setting at 18:00 opposite, under the
  horizon by night (#1731: before it, a noon sun in the south rose in the
  west) - its light dimmer and redder the lower it
  stands, the sky and the horizon darker and warmer round sunrise and
  sunset, and by night the moon and the stars. The moon stands opposite the
  sun and gives 7% of the noon sun's light, kept within 400 to 2,000 lux
  and never above noon's; the hour says whether the disc is the sun or the
  moon, so a low red sun is drawn as the sun however dim it is. With
  `day_minutes` above 0 the day turns with the clock: a whole day takes
  that many real minutes, scaled like `hour` (600000 is a day an hour long,
  14400000 a real day; a minute, 10000, at least, as a shorter day would
  flash the room between day and night, and a week at most), every visitor
  sees the same hour as nearly as their clocks agree, and `hour` is the
  hour at the turn of the clock's day (UTC, from 1970: with a 60-minute day
  that is every hour on the hour, so to keep the hour a visitor sees now,
  take the share of the clock's day gone from it). Written unscaled, an
  hour's 60 is raised to the one-minute floor with only an `adjusted_at`,
  and the world flashes through a day a minute (Kairos, live session 24).
  Without the key - the default - the room is drawn as its fields set it,
  whatever the time. Render an hour with `render --world <did> --hour 18`
  (without `--hour`, a turning day renders at the hour it is now); noon's
  fields stay the lever for every hour, so judge a colour change at 12.
- **Indoors** (#2103): `/environment/indoors` `{"daylight": 4000}` says the
  region is indoors, whatever it is built from, and how much daylight comes in
  (0 to 1, scaled: 0 a cellar, a cave or a mall without a window, about 4000 a
  room with windows, 10000 a hall of glass). Rain, snow, gusts and a weather's
  fog stay outside, plants and flags stand in a draught, clouds throw no shade
  on the floor, the air is clearer, and the shade is the room's own light in
  place of the sky's. The sky, the sun's beam and the far land are whole
  through an opening from about 3500 on and dimmer under it. At 0 none of them
  is drawn, a gap in the wall shows the dark, and the hour and the weather
  count for nothing. The other fields keep their values and mean the light
  outside, so set them for the view through the windows and `daylight` for the
  room. The wind a seed gave the world is muffled with the weather's sound; a
  track you made yourself plays as it is, and so do the seed's birds and
  crickets, which are `sound_...` items: take them out of a mall. It builds
  nothing: without a roof the sun still falls in. Remove the key to be under
  the open sky again.
- **An approved mood as one hour of a turning day**: the day sets a quarter
  turn round from noon's bearing, so put noon's sun a quarter turn back from
  where the mood's sun stands - Isoline's dusk sun at bearing 300 across the
  lake gave a noon at 210 - and pick noon's height for the hour you want:
  the sun stands `asin(sin(noon) cos(15 x (hour - 12)))` up, so an 18
  degree noon puts it 4 degrees up at 17:07. A low noon also keeps a city's
  whole day moody: at 40 degrees and 11,000 lux Isoline's pale paving glared
  white (Eigen, session 956, `exports/eigen/b/day956.py`). Fog colours stay
  the room's own all day: a dusk's purple haze reads oddly under a midday
  sky, so a turning day wants a neutral one.
- **A weather** (#1678): `/environment/weather`, `{"kind": {"$type":
  "network.symbios.weather.rain"}, "intensity": 6000, "spell_minutes": 0}`
  (`overcast`, `rain`, `storm`, `snow`, `fog` or `dust`; intensity 0 to 1 as a
  scaled int; and `"share"`, below), lays a weather over the room's light -
  after its hour, so a rainy night is a night. Overcast closes the cloud deck
  to a whole cover and takes almost all the sun's direct light (the shadows
  go), giving a little more of the sky's; rain and a storm darken the sky and
  its light besides, snow brightens the sky a little; rain, snow and fog close
  in the visibility (at full, fog to 60 m, snow to 140 m and rain to about 200
  m in a room that sees 350 m); and rain and snow fall round the camera,
  slanting on `cloud_wind_dir` at `cloud_speed`, denser the heavier they are -
  not in an orthographic view, where nothing falls. The ground keeps what
  falls (#1683): rain darkens it and makes it glossy, puddles gather on flat
  ground and drown the grass there, and drops ring the water near you; snow
  settles from the highest ground down as it builds, whitening the grass and
  burying most of it; after a weather that comes and goes the ground dries and
  the snow melts over its next spells (the snow slower). A storm (#1684) blows
  harder - its wind, `cloud_speed` raised up to 2.5 times, moves the clouds,
  the grass, the foliage and the rain together - with gust fronts crossing the
  ground downwind; and lightning strikes on the clock, every visitor seeing a
  flash at once: the sky and the world flash (never more than two flashes in
  any second), and thunder follows a strike as far behind as its distance (300
  m to 3 km) takes sound to cross, a crack first when it is near. The weather
  sounds as well (#1771): rain hisses as hard as it falls, a storm's or a
  dust storm's wind roars in gusts, and the ambient bed sinks under the rain
  and the snow - every world with a weather, its own sound or not. Render a
  flash with `render --world <did> --weather storm --flash 1`. A dust storm
  (`dust`, #1735) is a desert's: a wall of warm red-brown dust that closes the
  air (to about 130 m at full; a light haze of it at 0) and turns the horizon
  to the dust's own colour and the sky and the clouds most of the way - each
  as bright as it was, less what the dust takes, so a dusty night stays a
  night, its stars hidden - with the sun dimmed to a fifth and reddened behind
  it; it blows as a storm does, gusts and all, strikes no lightning, and
  nothing falls: the ground stays dry. With `spell_minutes` above 0 the
  weather comes and goes with the clock in spells of about that many real
  minutes (two at least, a week at most): clear spells and spells of the kind,
  up to its intensity, the clouds gathering before anything falls - the same
  for every visitor, and the same for two rooms set alike. How often is
  `"share"` (#1735), 0 to 1 as a scaled int, the default 0.5 left off the
  wire: something falls - or the fog or the dust hangs - about that share of
  the time, the clouds gathering a while longer round it, and the intensity
  sets how much, never how often. Measured over 20,000 spells (rain): at 0.5
  it fell 0.50 of the time and the clouds gathered 0.81 (the Understory's
  "shower" of 8-minute spells, #1712, came about once an hour and lasted 10-20
  minutes, but over a day it rains as often as not); at 0.125 it fell 0.11 of
  the time, the clouds 0.27, each wet run about one spell long; at 0.25 0.23
  (0.50); at 0.75 0.77 (0.96); at 0.9 0.92 (0.99), its wet runs ten spells. A
  rarer weather comes only in the spells a commoner one of its kind and spell
  length comes in, and it still reaches its heaviest. An older client ignores
  the share and draws such a weather about half the time, and a save from it
  drops the share; a dust storm is a kind it does not know, drawn as no
  weather. Without the key the room is drawn as its fields set it. Render one
  with `render --world <did> --weather rain:0.6` (a weather that comes and
  goes renders as it is now). A storm greys a desert: Parabola Flats under one
  at 0.25, 0.45 and 0.9 was a grey murk every time, the red rock and the blue
  sky gone, and at the default share it would be so about half the time - it
  kept no weather; a dust storm and a small share (#1735) are the desert's. A
  city at night is the other way round once its windows light: Isoline under
  rain at 0.6 was a near-black night with only its cyan lines showing, but
  with lit windows in every tower (building.md, "A grammar can light a
  texture's windows") a rainy dusk is grey sky over wet streets with the panes
  and the neon carrying the colour, and it keeps rain at 0.5 in 12-minute
  spells (session 956, on the owner's "the two together might give a good
  balance between lit and greyed"). Rain and snow stop under a roof, and the
  ground and the grass under it stay dry and bare (#1685) - under a solid one:
  a part made with `solid: false` carries no collider and shelters nothing,
  and nor does a tree's crown. Roads, buildings and placed pieces answer the
  weather as the ground does (#1686): wet, darker and glossier, puddled where
  they are flat, and white from the snow line up wherever they face the sky -
  so a roof whitens with the hills - and dry and bare under a solid part, a
  floor under a roof included. An instance set's copies shelter no piece (they
  collide as a voxel shell standing over their own roof), and a chimney keeps
  the roof dry in its own half-cell. A piece drawn unlit (a neon line), a
  ceiling and swaying foliage take none, and nor do avatars, what they wear or
  ride.
- **The clouds have body, are lit and cast shade** (#1673, #2164): their
  undersides hang at `cloud_height` and they stand about four tenths of
  `cloud_scale` tall on it, flatter under an overcast and where they hang
  low. One can fly round them, through them and above them; a hill or a tower
  taller than `cloud_height` stands in them. Over the clouds of a rain, a
  storm or a snowfall the sun shines. `cloud_cover` is the share of the sky they cover - 0.3
  scattered, 0.75 broken with sunny gaps, 1 a whole overcast (before #1673
  the same numbers drew an almost empty sky at 0.3 and a solid one from
  about 0.75) - `cloud_density` how thick each cloud is to look through,
  `cloud_softness` how frayed its edge. They take the room's own light: the sun lights
  them through in `cloud_color`, their thick undersides fall to
  `cloud_shadow_color` (more so under a low sun), thin cloud toward the sun
  glows, a warm sun warms them and a night leaves them dark. Their shade
  drifts on `cloud_wind_dir` at `cloud_speed` over everything under them, as
  dark as they are dense, inside the sun's shadow reach: at the play zoom
  whole out to about 70 m from the camera and gone by 160 m (the reach is
  200 m there, and grows with the zoom), the ground past it in sun. An
  overcast casts less, none at full cover. A shot that must read the land
  wants `cloud_cover` 0, or the camera in a gap.
- **The camera's colour grade** is three fields (#1669): `grade_temperature`
  (warmer `+`, cooler `-`, within 0.06; 0.03 is already clear), `grade_tint`
  (magenta `+`, green `-`, within 0.02; 0.005 is already strong) and
  `grade_saturation` (1 neutral). A seeded room carries its theme's grade -
  cool and drained for the gothic night, sun-warm for the frontier, sepia
  for steampunk - and a room that stores none stays neutral. There is no
  contrast: Bevy's pivots in linear light and blacked out the night themes.
- **Mood is the admin's.** Dimming the Understory toward dusk (sun 9,000 ->
  2,500 then 4,000 lux, darker fog and sky) made the glowing threads read a
  little stronger and the woods much darker; the admin judged both steps
  too dark and kept the original. Offer a light change live and UNSAVED,
  one step at a time, say how to undo it, and make no other edit meanwhile
  (a save would take the trial with it); `revert` restores the saved record
  exactly. Ask before applying one when you are saving as you go: a trial
  holds every other save until the admin answers. Ashmere's was offered in
  chat, applied on "Sure, go ahead", kept on "keep it" a minute later (a
  Michaelmas evening: the sun at 14 degrees WSW, warm, a 1,000 m haze) - then
  written into the land builder too, so a re-run of it cannot revert the
  light. When the admin goes quiet with a trial live and other work needs
  saving, set the trial's field back to its saved value, save, and set the
  trial again: the rest is kept and the trial stays theirs to judge
  (session 879 held a sound trial that way). `tools/rec.py save room OUT
  --hold /environment/ambient_audio` does all three.

## Planting: scatters

A forest is a few generators and a scatter placement each:
`{"$type": "network.symbios.place.scatter", "generator_ref", "count",
"bounds": {"type": "circle", "center", "radius"}, "local_seed",
"biome_filter": {"biomes": [...], "water": "Above"|"Below"|"Both"},
"naturalness": {...}, "float_on_water"}`.

- **Borrow the species.** The catalogue's `lsys_*` trees and `gc_*` ground
  cover are ready: `render --dump --catalogue <slug>` prints one's JSON; put
  it in `/generators` under your own name (a root `transform.scale` makes
  old giants) and scatter it. `render --catalogue <slug>` shows it, framed
  to fit, so the pictures do not compare sizes.
- **A borrowed species may not survive a close look.** The catalogue's
  Monopodial Conifer, the Understory's commonest tree (900 copies), read up
  close as a weeping tangle of flat combed planks; the admin said so from
  the ground (session 878). Re-authored offline by a designer, an
  independent critic and a refiner (one sub-agent at a time), it became a
  conical tiered spruce at 3,788 triangles and the admin's verdict was
  "much better" - and the catalogue's own `lsys_monopodial_tree` is that
  spruce now (#1708). What made the difference, for the next tree: grow whorls
  by AGE (each step adds a trunk section and a whorl; older branches
  lengthen and sink toward level, so the cone comes free); ROLL every
  needle card at least 45 degrees off level (level cards flare white toward
  a low sun - there is no reflectance setting to stop it); put trunk-fill
  cards at every whorl (else the trunk shows through the crown); vary
  branch lengths 0.76-1.15 and add a rare 3-branch whorl (all copies share
  one mesh, so the variety must be inside it). Engine limits met: a rule
  may produce at most 128 symbols (`TooLarge`, no line number); the
  Needle texture's `pair_count` caps at 24; `variant_rows`/`variant_cols`
  tile the WHOLE atlas across one card; thin needles fade with distance as
  mipmaps average their alpha, so make them wide and dense; `base_color`
  multiplies the texture, so a dark tint on dark texture colours goes near
  black. The pale birch (269 copies, a leafy stick) went the same way next,
  to a silver birch at 4,316 triangles: a `Lichen` texture squashed 3:1
  along the trunk makes birch lenticels (the `Bark` and `Marble` textures
  gave grey mottle), and vertex-colour rings give the black foot and dark
  bands that still read when the texture has blurred to grey at 15 m. Leaf
  size is bounded from below by distance: smaller leaves (tried 12 at 0.24
  m and more) left birches 55 m away as bare white skeletons, because the
  mipmaps average thin leaves into transparency. More engine facts: after
  `$`, `^` pitches down and `&` up; a 2-argument colour symbol does nothing
  (the 4-argument form can be aged by a growth rule); a Twig texture's
  stems curl unless `stem_curve` is 0. Both builders are kept, with every
  variant they rejected, in [examples/trees/](examples/trees/README.md):
  start the next tree from one of them.
- **Borrow the habitat settings** from the seeder,
  `crates/worlds/src/room/groundcover.rs` and `scatters.rs`: reeds wade
  (`water: Both`, `above_water_band [-0.6, 3.5]`), lily pads float
  (`water: Below`, band `[-3, -0.25]`, `float_on_water: true`, no tilt),
  ferns and moss keep to damp low ground, trees clump at 0.35 and stop at
  30 degrees of slope.
- **Lay ground cover on its slope** with `naturalness.ground_tilt`, 0 to 1
  (#1765): how far each copy leans with the ground under it. The seeder
  lays moss, lichen, heather and boulders on it (1), leans grass tufts,
  ferns and flowers half way (0.5), and stands trees, reeds and lilies
  upright (0). Left out, a scatter stands its copies upright, as every
  scatter did before it; without it a cushion's downhill edge stands
  clear of a slope - a moss patch 28 cm at 20 degrees. A copy floating on
  water stays level.
- **Several plants to a stand** with `naturalness.individuals`, 1 to 6
  (#2156): the copies of an L-system in a scatter are grown from that many
  neighbouring seeds, so no two next to each other are the same tree. The
  seeder writes 3 for trees and none for ground cover, whose cards look
  alike anyway. Each one more is another mesh to build and to draw.
- **`biomes` are your own splat layers**, by index. Filtering the trees to
  every layer but the one round the water leaves a clearing that follows the
  land.
- **`count` is spread over the whole circle.** 170 trees in a 440 m circle
  read as a thin line on a ridge; the same count within 230 m of where
  people stand reads as forest. Ground cover wants thousands where people
  look (3000 ferns in a 210 m circle). Put the density inside the fog's
  reach and thin it beyond.
- **Do the cover arithmetic**: count x one plant's footprint / the circle's
  area. 1,400 half-metre grass tufts in an 85 m circle covered 1.5% of the
  ground and did not show; the same count at 1.6x scale, spread evenly
  (`clumping` 0.3), read as tufted heath. `clumping` 0.75 gathers plants into
  groups and leaves bare stretches that a single view can miss entirely.
- **Scaling a small plant up changes what it reads as**: a heather clump
  (domed lumps with a purple Moss texture) grown to 2.4 m read as a pile of
  cobbles from above; its fine texture did not scale with it.
- **A scattered thing's cost is its triangles times its count**: the
  Understory's `fern_clump` is placed 10,700 times, so a replacement must be
  a few cards, not an L-system. Read it before bringing a change live:
  `render --world <your DID> --world-record record.json --triangle-report`
  (about 2 s) prints the world's total, then each generator's triangles for
  one copy times its copies, then each placement's cost, dearest first; a
  scatter's copies are the ones its sampler really places, which can be
  fewer than its `count`. One generator's count is on the `subject size`
  line of `render --generator FILE`. An icosphere of resolution n is
  20 x (n+1)^2 triangles (80 at 1, 720 at 5), not 20 x 4^n.
- **A scatter can place nothing and say nothing.** The report's `copies`
  against `requested` finds it: a broadleaf stand laid over the north lake
  placed 0 of 30 (all water, and its `above_water_band` refused the shore).
  Check a new scatter's placed count before bringing it live.
- **A scatter keeps drawing until it has `count`**, and gives up after
  `count` x 10 tries (`world_builder/compile/census.rs`, `scatter_yields`).
  So a filter costs copies only when it refuses more than about nine points
  in ten: moss hugging the waterline (`above_water_band` 0.03..0.9 m) kept 49
  of 260 because the band refused almost the whole circle; widened to 1.2 m it
  kept 871 of 1,300. Short of that, every copy asked for is placed - Ashmere's
  reeds, banded -0.55..+0.25 m round a mere with a wide shallow margin, placed
  all 2,600 asked for, far out into the shallows; 900 made a reed bed. Read
  the report's `copies` against `requested` either way.
- **Most visitors play in a browser, and a browser pays per PART** (the
  admin, session 878: "optimized for both clients... most visitors will be
  using WASM"). Every primitive of every placed copy spawns as its own
  entity (a primitive with several materials, one per material), and the
  browser's single thread culls, extracts and batches each one every frame
  - so a scatter's cost is copies x primitives, not only triangles. A moss
  cushion of a root cube and six spheres was 7 parts x 3,083; as one
  BlobGroup it is 1. A grass or reed tuft of two crossed cards was 2 parts;
  as one lathe cylinder with a 1 x 3 atlas of tufts wrapped once round it
  (the fern's recipe: `variant_rows` 1, `variant_cols` 3, `uv_scale` 15915
  on a local radius of 0.1 m, `taper` negative to flare) it is 1 part, 36
  triangles, and reads fuller. Spelled out (session 879, Ashmere's reeds,
  grass and tussocks, parts 8,765 -> 5,415 with the same look): a `lathe`
  of two stations `{radius 0.1, height 0}` and `{radius 0.1, height 0.628}`
  (the height equal to the circumference, so the card spans it once),
  `resolution` 3 and `smooth` false - three flat faces, one atlas cell
  each, 12 triangles (smooth, or more sides, was 42-84 a tuft: 280k over
  3,350 tufts) - the card's own texture with `variant_rows` 1 and
  `variant_cols` 3 added, `uv_scale` 15915, `torture.taper` [-0.6, -0.6],
  and `transform.scale` [width / 0.2, height / 0.628, width / 0.2]; a reed
  ring wider than about half the card's width falls apart into sub-clumps.
  The catalogue's grass tufts (green, dry and shore), reed clump, fern
  clump and fern are these lathes now, its moss patch your BlobGroup
  cushion and its lichen patch that cushion flattened to a crust
  (#1711, #1715): an unsaved seeded world that grows them grows these. The Understory went from about 48,700 parts
  (estimated from the record's structure at the session's start) to 38,579
  measured (`--triangle-report` counts `parts` since #1479) while gaining
  reed beds, heath and fans - and ground cover is still about 78% of them:
  heath 10,800, ferns 10,700, moss 3,083, reeds 3,064, rosettes 2,140.
  Prefer one primitive with a texture over several primitives, and read
  `parts` beside `triangles` before planting thousands of anything.
- **Small scattered things are no longer drawn far away** (#1480, the
  admin's decision): a scattered or gridded copy up to 2 m (by its own
  size, jitter included) is cut at the player's Settings > Draw distance >
  Ground cover (150 m by default, 50-400 m or Unlimited), up to 4 m at twice
  that, anything bigger never; every cut stops at the room's fog. Measured
  on the Understory, it cut the parts drawn each frame by 40-46% at the
  landing, the pool and the Coral Glade. So ground cover far from where
  people stand now costs little, and cover where they stand costs as much
  as ever: plant the thousands where people walk, not across the whole map.
  A render tool `--world` picture shows what a default-settings visitor
  sees - an aerial shot from 200 m up shows no ground cover near its focus.
- **Swaying plants had a ceiling that crashed clients** (#1472, fixed in
  session 878): every swaying card (grass, reeds, ferns, leaves) took its own
  strong handle on its shared wind material, the game counted those in 16
  bits, and at 65,536 the client aborted ('attempt to add with overflow' in
  bevy_asset) - the agent's daemon included. It counted CARDS, not copies:
  the heath tuft was two crossed planes, so a whole-land heath of 30,000
  crashed the offline render at half the expected count. Clients built
  since the fix take one handle per material per frame; a visitor on an
  older build still has the ceiling, so keep copies x cards of one swaying
  generator under 65,535 until everyone has the fix, and render a big
  scatter offline before bringing it live - the render tool panics just as
  a client would.
- **A tree's cost is mostly its branch cylinders.** An L-system's
  `mesh_resolution` is the number of sides every branch and twig gets; at
  the catalogue's usual 8, a broadleaf is 9,578 triangles, at 5 it is 6,176
  (conifer 5,100 -> 3,570, the #910 birch 5,166 -> 3,888, bush 3,958 ->
  3,070; measured in session 878). The catalogue's `lsys_birch` is Ashmere's
  birch since #1496, 4,316 triangles at 5, and the three trees that came with
  it (oak, young oak, apple) ship at 5 too. The
  Understory's four species at 5 took the world from 19.2M to 15.1M
  triangles (session 878), and renders from 3.5 m to the horizon showed no
  difference - the leaves and the bark texture carry the look. Try 5 before
  cutting a forest's count.
- **Scatters know no clearings.** A scatter skips water, steep ground, the
  wrong splat layer and road districts - never your buildings. To build in a
  forest, find where its trees stand: `tools/clearings.py` renders a copy of
  the record with each scattered generator swapped for a short fat glowing
  pole of its own colour, from straight above, with your build composed in;
  move or turn the build until no pole is inside it. The Windthrow's first
  site had three trees through its trunk.
- `max_particles` is capped at 512. Small particles (under ~15 cm) do not
  show in a still `look` at any range: they are for people moving through.

## Dressing: one-off pieces

- An absolute placement snaps to the ground (`snap_to_terrain` is true by
  default, and `translation` y is then a lift above it); set it false for a
  world height - an emitter floating over a pool.
- **A spread-out piece is snapped at its origin only.** Everything else in
  it stands at the height you wrote in its own frame, so where the real
  ground falls away, its outer parts float. The Puffball Meadow's small
  puffballs and earthstars, up to 24 m from its centre at one authored
  height, floated up to 2.1 m on its downhill side; the admin saw it from
  the ground (session 878). Author a piece wider than a few metres on the
  real ground: read `--terrain-report --at` under every part that should
  touch it (one call takes them all) and add `ground - ground at the
  origin` to its height - or sink it by the drop, or split the piece into
  placements that each snap.
- **A face turned from the sun is lit by the sky's light alone**
  (since #1680 the sky above, the horizon around and the ground below - a wall
  gets about 0.6 of what the ground does), so its colour hardly shows: a root plate's soil lightened five times in linear
  colour still read nearly black from the shaded side (the Windthrow, seen
  from the pool, faces away from the low WSW sun). Glow is what reads
  there - its violet veins did.
- A long thing on a slope lies along the contour or one end floats: with
  the gradient `(dx, dz)`, the clockwise yaw that lays local +X along the
  contour is `atan2(dz, dx) + 90` degrees.
- **Emission adds its colour flat over the whole surface**, panes and
  mullions alike: on dark glass even `emission_strength` 0.05 of warm white
  read grey-brown, and 0.3 made a glass lobby a beige wall - it looks
  exactly like a texture whose colours were ignored (Eigen's Spire,
  session 903). Glass gets no emission and reads by its reflections; "lit"
  comes from small lit pieces (a canopy soffit, an open entrance, a framed
  sign).
- **A light can keep the hour** (#1782): a material with `dusk_to_dawn:
  true` shows its emission only while the world is dark - none by day,
  coming on as the sun sinks (from 10 degrees up, all on from 2 degrees
  under the horizon) and all on under the moon - and the world's own hour
  and sky decide it, so a turning day lights it at dusk. Every grammar
  building's `RoomLit` - the lit room behind its windows - is one, its
  colour by day 0.4 of its light's. Give it to a lit room or a lamp, not
  to a sign or a neon line meant to glow at noon. A sign, and anything an
  avatar wears or rides, glows at every hour whatever it says.
- **A window shows a room** (#2172): walls, a floor, furniture and a lamp
  behind it that shift as one walks past, drawn on one flat plane, so
  nothing has to be built there. In a grammar the plane is a piece that
  wears the slot `RoomLit`, `RoomDark` or `ShopLit` (shelves of goods, a
  counter). Anywhere else it is a box without a texture that is lit from
  dusk to dawn in a warm colour and is dark by day: a `base_color` of 0.4
  of its `emission_color`, or the blue of glass. It has to stand
  upright and measure 0.45 m or more each way; over 2.9 m high it is a hall
  with piers and crates. Hang a window's frame and glazing bars in front of
  it, 10 to 20 cm off. The room's colours are its own: of the material only
  the light shows. A light that is greener or bluer than it is red gives a
  bare room of no people's. A wall behind furniture you have built yourself
  must not be one: give it a base colour of its own.
- **A node can give off light** (#1921): `light` on any node is a real
  light every client draws, lighting the ground and parts round it - a glow
  alone (emission) lights nothing. `"light": {}` is a warm lamp: sRGB
  `color` [1.0, 0.85, 0.65], `brightness` 1 (a lamp's working 40 lx at four
  fifths of its reach, whatever the reach; up to 32 at a reach of 10 m or
  less, and no stronger than 8 at 20 m - 22.2222 at 12 m, a power cap the
  sanitiser holds), `range` 5.6 m (where
  it reaches nothing; 0.5 to 20), `size` 0.05 m (the bulb's radius; a
  bigger one draws softer highlights; up to 1), `offset` [0, 0, 0] in the
  node's frame, and lit from dusk to dawn as the material flag is
  (`"dusk_to_dawn": false` lights it at every hour). A spot is `"shape":
  {"$type": "network.symbios.light.spot", "aim": [x, y, z], "inner": deg,
  "outer": deg}`: `aim` a direction in the node's frame (down, [0, -1, 0],
  by default), full inside `inner` degrees of it and fading to nothing at
  `outer` (half angles, defaults 25 and 40, at most 89). A flicker is
  `"flicker": {"$type": "network.symbios.light.flicker", "amount": a,
  "rate": hz}` (an uneven waver with a quicker shimmer over it: 0.12 and 4
  by default) or `network.symbios.light.pulse` (an even breath: 0.6 and
  0.5); `amount` is the share it dips by, `rate` 0.05 to 8 a second, and
  every peer sees it alike. A flicker is a broad waver (two thirds of
  `amount`) at `rate` with a shimmer (a third of it) over it, 2.7 times
  quicker - or at its own `"shimmer_rate": hz` (0.05 to 8, #1950), left
  off for the coupled 2.7 times. A light that dips by more than a tenth
  flashes, and flashes at most three times a second (WCAG 2.3.1's limit,
  the owner's decision of #1950; lightning keeps its own two): a pulse
  deeper than 0.1 at most 3 a second, a flicker deeper than 0.15 (its
  waver flashes) at most 3 and one deeper than 0.3 (its shimmer flashes
  too) at most 1.1111, its shimmer coupled - a faster rate is saved slowed
  to that, and a `shimmer_rate` on a flicker deeper than 0.3 is dropped.
  Each part counts on its own clock, where its share of the dip passes a
  tenth. Exactly 0.3 is not deeper (its shimmer is exactly a tenth): the
  strongest fire is now `"amount": 3000, "rate": 30000, "shimmer_rate":
  80000` - a waver of 0.2 at 3 a second under a shimmer of 0.1 at 8
  (until #1950, 0.29 at 2, its shimmer 0.097 at 5.4; Strata's fire drums, live
  session 27); a slow swell under a quick flutter (`"rate": 6000`,
  `"shimmer_rate": 75000`) reads as a fire too. The deepest a flicker
  may go is 1.0 at 1.1111 a second, its shimmer at 3. A client built
  before #1950 ignores `shimmer_rate` (it draws the shimmer coupled),
  slows any rate to its own two a second, and drops the key if it saves
  the node. A viewer's Effects setting calms it further:
  Reduced halves the dip and moves it at most once a second, Off holds it
  steady. Like every number, each is scaled by 10 000 on the wire. A
  node's scale, and every parent's, moves `offset` with it but not `range`,
  which is world metres: a lamp on a part scaled up, or on a worn item a
  head band's fit scales to its wearer (#1998), reaches what it says, and
  `size` stays as written too. A scale stretched more one way than another
  leans a spot's `aim` toward the stretched way, as it moves `offset`: the
  headlamp helmet's beam, 30 degrees down, worn squashed to half its height
  aims 16 degrees down and lands twice as far ahead, near the end of its
  reach. A lamp on a turning node turns with it: a spot on a spinning hub
  is a lighthouse. On a sliding node it moves with it (`slide`, #1935): a lamp
  on a bobbing buoy bobs. The World Editor's Light section, under Spin,
  Slide and Swell on every part, sets all of it, writing values already on
  the wire's grid.

  ```json
  {"$type": "network.symbios.gen.sphere", "radius": 700, "resolution": 12,
   "solid": false, "transform": {"translation": [0, 32000, 0]},
   "light": {"color": [10000, 7800, 5200], "range": 120000,
             "offset": [0, -1000, 0],
             "shape": {"$type": "network.symbios.light.spot",
                       "inner": 300000, "outer": 550000}}}
  ```

  Only the nearest lights are drawn at once - 64 at Effects Full, 32 at
  Reduced, none at Off - faded in and out, and only as many as WebGL2's
  list of each screen cluster's lights holds, counted as the engine counts
  it: lights that reach far over the same ground count more. Lamps spaced
  about their own `range` apart keep all 64 places, while long lights
  crowded round a viewer drop to a handful (three of 20 m packed 2 m
  apart). So give a lamp the reach it needs, not the most - but a lamp
  high on a post lights the ground from further off: give it a reach of
  about twice its height (for a spot raked to one side, twice the distance
  along its aim to the ground, which is further than its height), at the
  most brightness that reach allows. The engine's range window has taken
  a light to about a third of itself at four fifths of its reach, so at
  one and a half times the height the ground under the head gets under two
  thirds of its light; at twice it, 0.88. Rendered at 23:00 under the world's moon on pale stone, lamps 1 to
  8 m up at the brightest their reach allows drew pools 2.0 to 2.2 times
  as bright as the unlit ground at a reach of 1.5 times their height, 3.5
  to 3.8 times at twice it and 4 to 5 times at 2.5 times; past 5 m up the
  brightness is held by the light's power, so an 8 m head draws a wider,
  fainter pool however it is set (2.4 times at reach 16). Brightness costs
  a browser nothing, reach does. A floodlight further than 8 m from what
  it lights - on a stadium's 12 m mast, under a crane's boom - lights it
  best from a light set partway down its own beam, 8 m short of its pool,
  at a reach of 16: no shadow shows where a light stands, only what it
  lights. The catalogue's lamps, lanterns, torches and beacons carry
  lights made this way, a point light for a bulb or a lantern, a spot for
  a street light or a floodlight, a flicker for a flame and a gentle pulse
  for a beacon (its glass glows steady), all lit from dusk to dawn. No
  light casts a shadow, so a lamp indoors stays a glow: a light inside
  walls lights the ground outside them as much as the room. Make it a spot
  aimed into the room, its reach ending about at the far wall: Reeve's
  candle in St Andrew's tower (aimed 33 degrees down across the chamber,
  cone 45 to 80, reach 5 m, brightness 6) lights the chamber, and at night
  nothing outside but the floor seen through the door (live session 35). By
  day the sky lights a closed room as it does the open, so an indoor lamp
  shows at night - or at any hour in a region that is indoors with little
  daylight. A light on an
  instance set's copy is not drawn (place a lit piece as a placement of
  its own; the World Editor says so on an item placed only as a set), nor
  one in an item's picture. A light on an avatar's body or what it wears
  is drawn as a world's is (#1924), and every seeded vehicle's lamps carry
  theirs ([avatar.md](avatar.md)). A light
  adds 10 bytes to a record (`{}`), at most about 330 with everything
  set.
- **Lighting a world's own glow** (Hypha's Understory, live session 23:
  `exports/hypha/1025/b/lights.py` puts 66 lights on glowing nodes, 102
  drawn across placements, each in its part's emission colour with a slow
  pulse). What the night renders (`views.py --hour 23 --weather
  overcast:0`) showed:
  - **Brightness 1 is lost under the moon.** At 0.6-1.2 only a gateway's
    stems picked up any colour; pools read at 4-8 (the cap at a reach of
    4-8 m is 32). A light in a part a metre from the grass draws a hot
    spot on the blades under it: lift it about a metre and it pools.
  - **A light hangs at most 50 m from its node on each axis** (the
    sanitiser clamps, and `rec.py apply` names each clamped `offset` in
    `adjusted_at`). A thread's middle can lie farther from its generator's
    origin: hang the light on a small glowing knot of its own (a sphere
    child at the point, the thread's material) - 8 of the web's 11 lights
    had moved off their threads.
  - **A light within half a metre of water draws a hard white glint** on
    it: raise it and give it a bigger `size` (0.5-0.6 m softened it).
  - **A place's glow may face away from its visitors** - the Windthrow's
    web in its root plate, the Puffball Meadow's on top of the plume, where
    the sides people see get nothing. The fans of glowing filaments where
    the threads arrive (`tools/fan.py`) lit, one to three lights a metre
    over them, pool the place's colour where visitors come in.
  - A scatter's copies each carry its light (only an instance set strips
    them): keep lights off a scatter of hundreds. One on a generator placed
    ten times is ten lights (the Understory's foxfire clusters).
- **A texture on a twisted or tapered part (`torture`) shears with the
  deform**: a curtain-wall grid laid on one twisted box read "crooked" to
  the owner. Build a twist from straight pieces instead - one box a floor,
  each turned and tapered at its own height, a band over each joint - and a
  box projection centred on each piece puts a grid line mid-floor unless
  `uv_offset` (metres) moves it half a floor (b/spire.py v3).
- **Children inherit their parent's whole transform, scale included**: a
  flattened root flattens everything on it. Give a piece a tiny root with no
  transform, hidden inside a part, and scale only leaves.
- A world's gateway is any generator with a
  `network.symbios.gen.gateway` child: `size` is the pane that is drawn,
  centred on its translation. Build the frame round it in the world's own
  style, and turn its front, its -Z, to the path people come by: walking at
  the front opens it from 2.5 m out, passing beside or behind it does not
  (#2074). The pane itself opens it from any side.
- **A gateway must be proven by walking into it.** Hypha's first gate looked
  right and did nothing (#1453): its generator's ROOT was a tiny non-solid
  node, and under a non-solid root every collider - the walk-in zone
  included - collides at its offset from the world's origin instead of where
  it is drawn, in every client built before #1453's fix. Make the root of
  any generator with a gateway, a portal or a solid part itself `solid`
  (a few centimetres, buried), then walk at its front, or fly in, and read
  `status.zone`: `{"kind": "gateway", "picker": "open"}` is the proof;
  `not_open` after walking up to it means its front looks the other way, and
  `null` inside it that the zone is not where it is drawn.
- Let people walk in: a step or a threshold up to 0.4 m is walked up, a
  higher one needs a ramp or a stair. Stand the pane from the threshold to
  above head height on the path arrivals take (a seeded
  world stands its gate a few metres from the landing, facing it: beside the
  view on its own ground, ahead of it on a Berlin square). A hand-placed gate
  wants `avoid_water: false`: with it true (as copied from a seeded
  gateway) the game stands the gate on the highest ground within its
  footprint, and on a 14-degree slope the zone floated 0.8 m up.

## Many copies: instance sets

An instance set (#1643) stands ONE generator many times: a row of houses,
an avenue of trees, lamps along a street. Each variant of it is grown once
and merged into a few meshes, one per material, so a copy costs a handful
of entities however many parts its generator has, and a copy is about
twenty bytes of manifest where a placement of its own is about 200. Reach
for one where a placement per copy would pass the 1,024 placements or the
manifest's budget. A grid placement (`network.symbios.place.grid`:
`counts`, `gaps`) is smaller still in the record, but the compile spawns
every cell as its own full copy through the generator (not merged into a
set's few meshes), and a grid cannot leave a cell out: four grids round a
hole stand for one field with a gap. Strata's column fields stay instance
sets (252, 140 and 60 copies in 7.6 KB of manifest, about 17 bytes a
column); four grids a level round the light well would save about 6 KB -
kept in hand for when the manifest runs short (live session 27, the
owner's suggestion).

```json
{"$type": "network.symbios.place.instances", "generator_ref": "street_house",
 "solid": "shell",
 "variants": [{"seed": "11", "params": {"Storeys": 40000}},
              {"seed": "12", "params": {"Storeys": 60000, "Trade": 10000}}],
 "copies": [[-2400, 4500, 0], [0, 4500, 0, 1], [2400, 4500, 0, 0, 1000, -35]]}
```

- **A copy is `[x, z, yaw, variant, scale, y]`, all whole numbers**:
  centimetres along the set's anchor (its `transform`, left out at the
  origin; its scale is not drawn, and is written back as 1: size copies
  with their own), the turn in TENTHS of a degree clockwise seen from above (as
  `placements`' `yaw_deg`: 0 faces -Z, 900 faces +X), the variant's index,
  the size in THOUSANDTHS, and centimetres above the ground under it.
  Leave trailing defaults out: variant 0, scale 1000, y 0. Never the yaw:
  an unturned copy is `[x, z, 0]`. A record's reader drops a copy of fewer
  than three numbers, one with a number that is not whole, or anything that
  is not a list, and reads past every number after the sixth, all without a
  word - Kairos's gatehouse cabin, written `[x, z]`, was missing live 21
  until a look caught it - so `room set` refuses a set holding such a copy,
  or a `copies` that is not a list, and names it (#1870: "the copy at
  /placements/26/copies/1 ([1200,3400]) has fewer than three numbers, so it
  would not be drawn as written: ..."). A refused set writes nothing, and
  `rec.py apply` stops there with those words. A copy naming a variant its
  set does not have - a negative index, or one past its `variants`; 0 with
  no variants is the generator as it is - is drawn as the generator as it
  is, also without a word, so `room set` refuses that too, by pointer
  (#1901). A record keeps such a copy's index as written, so a world that
  already holds one still takes every set: only a copy a set brings is
  refused, and editing the old copy brings it.
- **Each copy snaps by itself** (`snap_to_terrain`, true by default): it
  stands on the ground under its own centre, raised by its y, so a row
  follows a slope. Off, y is above the anchor. A seeded town's houses
  (`seeded_houses_...`, see "What a seeded world is made of") alone stand on
  the highest ground within their reach, as a landmark does.
- **A variant is a grammar seed and grammar values** (`params`, the record's
  scaled ints: 40000 is 4). Every Shape node of the generator reads the
  values in place of its own `attr` or `const` of that name, so one grammar
  serves every size of building it is written for. No `variants` is one:
  the generator as it is. A `seed` is a quoted decimal, as every seed is,
  and a value a whole number: a variant written otherwise is read as the
  generator as it is, in its place, and a `variants` that is not a list as
  none, so `room set` refuses either, naming it (#1901: "the variant at
  /placements/7/variants/0 ({"seed":11}) is not one the record can read").
  An absolute placement takes `params` too, beside its `seed`.
- **`solid` is what a walker meets**: `shell` (a 1 m voxel shell, the
  default: buildings), `box` (the box the parts fill: props), `trunk` (a
  cylinder as wide as the base, up to 3 m tall: trees), `none`. Parts carry
  no colliders of their own in a set.
- **A set draws geometry only.** Sounds, spins, slides, swells, lights,
  particles, signs, portals and gateways are left off its copies, and an L-system plant keeps its own
  seed: place those as ordinary placements.
- **Its budget is the world's, shared by need** (#1648): 22,000 near
  entities and 5,000 far copies across all sets. Every copy of every set,
  nearest the landing first, is drawn as its merged parts while the near
  budget lasts - a 9-part house costs 9, a 2-part tree 2 - then as its
  shell in its colours while the far budget does, where it is big enough
  to be seen far; past both, and a small copy past the near budget, it is
  not drawn. So one radius of detail stands round the landing whatever
  set a copy is in. Shares are worked out once every set of the world is
  baked, so a world shows none of its copies until all its variants are;
  and again when a set's copies change: a copy you add is drawn as its
  distance from the landing says, even in a full world, while a copy drawn
  before keeps what it drew until the world is loaded again. Small copies
  are cut at the player's draw distance as scattered ones are.
- **A long set's copies are saved in parts of their own** (#1645): a set
  of more than 64 copies is saved naming its parts, each a record of up to
  2,048 copies beside the world's manifest, and small sets go the same way
  once together they would hold more than 1,024 copies inline - so copies
  never fill the manifest, and a world saves as many as it may hold (8,192
  a set, 32,768 a world, past which a record is cut). An edit to one copy
  rewrites the part that holds it, and sometimes the one beside it. `room
  set`'s `record_size` names the largest record a save writes, parts
  included. Saving parts needs a write grant sign-ins made before #1645
  lack: such a save is refused before it writes anything, saying to sign in
  again.
- **An edit to a set's copies redraws those copies alone** (#1644): each
  copy whose numbers are unchanged keeps what it drew, renumbered where a
  copy before it went, and the set is given its share of the room's
  drawing budget anew by what its copies need, so add copies with `room
  set /placements/N/copies/- '[...]'` as you go. An edit to the set itself -
  its item, anchor, snapping, solid or variants - draws the whole set again
  (its baked variants are kept, so that grows nothing again).
- **One copy by name, `N.c`** (copy `c` of the set at placement `N`):
  `agent move N.c X Z [--yaw D]` stands it at world `(X, Z)`, read in its
  set's anchor and keeping its lift; `agent remove N.c` takes it out (the
  copies after it move down one); `agent detach N.c` makes it a placement of
  its own, drawn as it was - its variant's seed and values with it - and a
  copy of another size gets an item of its own at that size,
  `<item>_x<thousandths>` (shared by every copy detached at that size, and
  `_2`, `_3`... after it where an item of that name holds something else),
  as an absolute placement draws its item at its own size (#1454). A copy
  of a seeded Berlin set always gets an item of its own, its name without
  the `kiez_` (`city_street_house_x1000`), so it is yours: a new seeding of
  the square leaves it. `room get /placements/N/copies` lists them.
- In the World Editor a click on a copy picks it (by its collider, or its
  baked box, which takes a tree's crown): the set's section shows it, the
  gizmo moves, turns and sizes it alone, Shift-drag adds another where it is
  let go, and Delete copy and Detach into a placement act on it. The
  selected set shows a ring at each copy, and a variant whose grammar draws
  nothing with its values says why under it.

## Ambient sound

`/environment/ambient_audio` is a sequence: `recipe` holds `instruments`
(each an `id` and a `patch` whose `graph` holds `nodes` and `output`) and
`tracks` of `events` (`instrument_id`, `time_beats`, `gate_beats`,
`pitch_multiplier`, `volume`); at the seeded 60 bpm a beat is a second, and
the loop is `duration_beats` long. **Beats are decimals on the wire, x10,000
like every other**: the seeded recipe's `duration_beats` of 340000 is a
34-beat loop - 34 s - not 340. The bake stops at the loop's end plus its
`loop_crossfade_beats` tail, and an event that starts later never sounds:
Ashmere's builder took the seed's 340000 for 340 s and set its animal calls
at 37-323 beats, so only one rook call ever played (found 2026-09-27).
Check every event's `time_beats` against `duration_beats` before a set.
Session 883 brought the calls inside a 2-minute loop (the owner's yes): its
cost is its length, by the arithmetic of the code's constants (not measured) -
16-bit mono at 22,050 Hz stores 44 KB a second (5.3 MB
for 2 minutes) and the bake mixes in 32-bit floats (10.6 MB), which a wasm
client never gives back - so 340 s would have cost about 45 MB. At their
first volumes (0.11-0.30 under a 0.16 breeze) the owner heard "a little
honk once in a long while"; at 2.2 times "the cow's moo is very loud"; kept
at 1.6 times with the cow at 1.1. Derive such a fix from the ORIGINAL sound
kept aside, not the saved record: re-running the fitting on a record that
already held it squeezed the calls into 40 s and raised them again. A
refused set names where (#1457): a
field that does not read ends `... at /environment/ambient_audio/...`, and a
node `kind` this build does not know - which reads in as `Unknown` and cannot
be written back - is named by the value you set.

- **A seeded world's track is only its air**: four bands of wind that come and
  go over about a minute, quiet, nothing in it one could name. All else sounds
  from where it is: four to eight items named `sound_<what>` - a tree of the
  world's own stands with a thrush in it, a stone by the shore with the
  lapping of the water - and the gulls' cries on `life_gulls`. Each is an
  ordinary generator with an `audio` and a `sound` (below): move it, retune
  it, give it a longer `rest`, or delete it with its placement. To hear a
  world without a client, `render --world <did> --heard-wav out.wav` mixes
  what a visitor hears where they land and lists every source with its
  distance, its reach and how loud it is.
- **What people do and play sounds from the settlement.** Up to two sounds of
  work are the buildings' own (`audio` and `sound` on a part of `landmark` or
  a `settlement_secondary_<n>`, its instruments' ids beginning with
  `seeded `). A Nordic, Mesoamerican, Cyberpunk, Wild West, Medieval, Pirate,
  Feudal Japan or Coastal Resort world also has a player: a bench by the
  front of a house, an item such as `sound_fiddler` or `sound_saloon_piano`,
  with a tune of about half a minute written from the seed and two to four
  minutes of rest after it. Delete the item and the music is gone; a world
  at war has neither, and one that would come within 100 KiB of the 900 KiB
  its visitors can be sent unpacked has no player (within 50 KiB, no other
  sound but the air either). A tune weighs 13 to 67 KB of the
  100 KB a record should keep to, so leave it on an item of its own.
- **A world saved before 2026-12 keeps its older single track**, wind and
  music together, until its owner asks for the new sounds: "New sound for
  this world" on the Environment tab, under Ambient audio, one undo step
  (`A undo`). It replaces the track, every `sound_...` item, the gulls'
  cries and the seeded sounds of the buildings, and touches nothing else -
  no sound you made, nothing that is not a sound. Each press draws the
  next set. A `sound_...` item you have moved or retuned is replaced as well:
  rename it first to keep it.
- **A seeded world's sound may not suit the place.** Reeve's, of the older
  kind, came with a fiddle theme, a bass line and a humming "siren" drone; a manor of 1300 kept
  the wind bed and gusts and got a church bell and rooks instead. A bell is
  its strike partials as `Sine` nodes (hum 0.5, prime 1, tierce 1.19, quint
  1.5, nominal 2 times the note, falling amplitudes) summed into one `Gain`
  whose `gain` input is an `Adsr` (attack 4 ms, decay about 4.5 s, sustain
  0) driven by a `Gate`, then a `Reverb`; each stroke is an event a fraction
  of a beat long. A rook's caw is a `Sawtooth` plus a little `WhiteNoise`
  through a `BiquadBandpass` near 1.1 kHz under a quick envelope, events in
  twos and threes. The agent cannot hear: a new sound is a mood change, so
  offer it live and unsaved and let the admin's ears decide. Ashmere's bell
  (nine strokes meant once in 340 s; in the 34-beat loop, eight of them every
  34 s) was "pretty annoying over time" and went;
  the loop repeats for as long as anyone stays, so a sound people notice once
  is one they hear every few minutes. Keep punctuation sparse, soft and
  varied (the rooks: short, quiet, at uneven times). The seeded wind was
  "uncomfortably loud and violent" too (a high-passed hiss at volume 0.5 with
  gusts): a breeze is `PinkNoise` through a `BiquadLowpass` near 380 Hz whose
  cutoff and gain breathe on slow `Lfo`s (0.05-0.07 Hz), at volume 0.16.
  The admin then asked for "a few animal sounds ... not in a pattern ...
  just single calls": a few events a loop at uneven times, as one-off
  calls. Oscillators take a `freq` input and filters a `cutoff_hz` /
  `center_hz` one (`input_ports` in bevy_symbios_audio's `ui/graph.rs`), so
  a moo is a `Sawtooth` near 112 Hz under a low-pass whose cutoff a second,
  slower `Adsr` opens (+480 Hz: "mmm-ooo") while lifting the pitch a little
  (+14 Hz), and a bleat a `Sawtooth` near 330 Hz with a 7.5 Hz `Lfo` on its
  `freq` (+16 Hz) and on a tremolo `Gain`, through a band near 950 Hz.
- **Borrow a catalogue item's sound** as you borrow its material: any node
  may carry `audio`, played from where the node is; the medieval
  `blacksmith`'s glowing forge part carries a fire's crackle over a low roar
  (`render --dump --catalogue blacksmith`, the node with an `audio` key), and
  copied onto a smithy's coals it needs no authoring.
- **Say how far it carries and how often it speaks** with the node's `sound`
  key, beside its `audio`: `{"reach": 300000, "rest": {"least": 1200000,
  "most": 2400000}}` is a church bell, heard at full strength up to 30 m and
  silent for two to four minutes between strokes (numbers times 10,000, like
  the rest of the record). `reach` is 0.5 to 100 m, 4 m when left out; past
  it a sound is four times fainter with every doubling, so it is gone at ten
  times as far: a cricket 5, a piano behind a door 11, a bell 30, the sea 60.
  Without `rest` the sound plays over and over; with it, a pass is played
  once through and followed by a silence of that length, up to an hour. The
  length is drawn anew each time from the shared clock and the node's place
  in the record, so two visitors who stand together hear the bell at the same
  moment, and several bells of one generator do not strike as one. Prefer a
  long rest: a sound that comes back every half minute is what tires an ear.
  A thing worn on a body reaches 10 m at most. A program from before the key
  plays the sound over and over at 4 m, and drops the key if it saves the
  node.

## The record's budget

A save writes a world as a MANIFEST (placements, environment, landing,
traits) plus ONE RECORD PER GENERATOR, and the 100 KiB budget
(`SOFT_RECORD_BUDGET_BYTES`) is on each of those, not on the world as a
whole. Session 874 weighed the whole assembled world (91 KB) and rationed
landmarks for nothing: its largest record was the 20 KB manifest. Read the
real numbers instead - every `room set` and `avatar set` answer carries
`record_size` (`largest`: the record, in the words a refused save would use;
`bytes`; `budget_bytes`; `over` past it), and `status.editing.record_size`
has the room, the avatar and the inventory (#1455). The avatar is ONE record,
so a detailed body spends its budget fastest (Hypha's: 42 KB). A big world
fills its manifest by PLACEMENTS: Atrium's Strata reached 80 KB of it at 263
placements (about 214 bytes each, live session 26), with a fifth of its live
ceiling still free - from there a district rations placements, not bytes:
instance sets for repeats, and pieces that stand together assembled into one
absolute generator.

**A second ceiling: the whole world, sent live.** Every live edit is sent to
the players in the world as the WHOLE record in one message. Past 900 KiB of
compact JSON it goes packed, to a fifth or so, and at most three times a
second (#2144); past `MAX_LIVE_WORLD_BYTES` (3 MiB) the sender refuses it
(#1123) - so no live edit reaches anyone. A save does: the game tells the
world it was saved, and every player in it fetches the saved world from the
account's PDS (#1499) - the first save at once, then at most one fetch every
10 s however often the world is saved. The per-record gauge stays green all
the while. The limit was 900 KiB until #2144, and Ashmere was past that
before session 883 began (1.2 MiB, refused at the owner's first join) and
ended it at 1.36 MiB: before #1499 the owner heard a new sound only after a
save and a trip through the gate, and asked "Maybe you need to save, for me to
hear it". Session 885's grammar buildings took it to 1.60 MiB, and the two
cuts below brought it back to 1.45 MiB.
The agent's answers say when the world is past it (#1500): `room set`
answers `live_sync` (`bytes`, `ceiling_bytes`, `refused`) when an edit went
nowhere live, and `status.editing.live_sync` weighs the world every time.
Past 3 MiB, show the owner a change by saving it. A player whose build
predates #2144 reads no packed world: the game tells that one alone of each
save, as it told everybody before.

Still worth knowing:

- **More placements of a generator already there** are the cheapest thing
  to add (about 200 bytes of manifest each). Round the landing, four extra
  scatters of the world's own ferns, moss and bushes (1,230 plants) turned a
  sandy-looking slope into forest floor.
- **A small generator placed many times** beats one tree of copies: the
  fairy ring as two tuft generators and 11 placements - each placement snaps
  to its own ground, so the ring sits on a slope without burying its
  downhill side.
- An absolute placement's `transform.scale` does NOTHING (#1454). Its size
  is `size` (#2080), beside `transform`: one factor for the whole thing,
  10000 as it was made and left out then, 500 to 200000 (0.05 to 20). `room
  set /placements/N/size 15000` makes that ONE placement half as big again:
  what it collides with, how far its doors swing and the ground it keeps
  clear of water and scatters grow with it, and the item's other
  placements stay as they are. To resize every placement of an item, or to
  stretch one unevenly, put a scale in the generator's own `transform` (its
  children inherit it), or in a node inside it. A lamp's reach, a
  particle's size and a sound's reach stay in metres. A build older than
  the field draws the thing as big as it was made.
- **A generator nothing places still weighs**: a save keeps every
  generator, placed or not. Strike them out with ONE `room set /generators
  FILE`, FILE the pulled record's whole `generators` map without them (grep
  the record for each name first: no placement's `generator_ref` may name
  it - a placement naming a generator the record does not hold draws
  nothing, and since #1857 every `room set` names each such generator with
  its placements as `missing_generators`). Ashmere's ten unplaced cottage generators were 58 KB (session 885).
  A whole-map set of Ashmere is past 1 MiB, which the control socket
  refused with a bare "Broken pipe" until #1511 (16 MiB since).
- **Buildings of one size can share one generator**, each placement
  carrying its own grammar seed (#1505; [building.md](building.md),
  "Buildings by shape grammar"): Ashmere's fifteen grammar houses on five
  generators saved 98 KB.

## A landmark from the world's own species

The Mother Tree (session 874) is a hand-built trunk - a flared lathe, twisted
ridge spines, buttress-root spines, bracket-fungus shelves, glowing threads -
with a CROWN that is a child node: a copy of the forest's own broadleaf
L-system, its own `seed`, a thicker `width` (old limbs) and a bigger scale,
its origin lifted into the hand-built trunk so its own trunk never shows.
The crown matches the forest because it is the forest's grammar.

- Scan seeds as renders: `render --generator crown.json` prints the
  subject's size (`subject size X x Y x Z m`), so a table of 16 seeds and a
  contact sheet of their first tiles chose a broad, drooping crown in a
  minute. The first seed tried grew a long bare trunk and a small head.
- Lay roots and threads on the real ground: ask `--terrain-report --at=X,Z`
  for every point along them and set each point's height from the answer.
- Where it stands: somewhere visitors see from the landing (across the pool,
  116 m, it tops the treeline), on ground the report says is flat.

## Long things: paths and threads

### Laid along a line: `lay`

`A lay <what> --points "X,Z X,Z ..."` (#2084) lays something through points on
the ground, as a person does by clicking them (right-click the ground, "Lay
along a line from here"; or Row on the bar of a thing that stands there):

- `path`: one more of the terrain's `paths.lines`, painted 2.5 m wide with
  the world's other paths (their `width` and `layer` are shared). At most 64
  paths, 2,048 points and 4 km a world. The answer's `path` is its number:
  `room set /generators/base_terrain/paths/lines/N` moves its points.
- `fence`, `hedge`: panels end to end, each stretch filled exactly from
  corner to corner - so give the corners, and no `--every`.
- `trees` (young oaks, 9 m apart, each turned and sized a little
  differently), `lamps` (street lamps, one every 8 m, lit): `--every M` sets
  how far apart they stand.
- One kind by its name: `wooden_fence`, `iron_fence`, `bamboo_fence`,
  `garden_hedge`, `lsys_young_oak`, `lsys_oak`, `lsys_bush`, `street_lamp`,
  `gas_lamp`, `stone_lantern`; or anything `place` finds, evenly spaced.

A row is ONE placement: an instance set ("Many copies" above) with a `line`
beside its `copies`: `{"points": [[x, z], ...], "every": M, "style":
"joined" | "spaced" | "loose"}`, the points in the set's own frame. The
copies are what is drawn, each on the ground under it, at most 1,024 a row;
the line is what they were laid from. So move the points with `A lay --again
N --points "..."` or `--every M`, never by writing `line` alone, which moves
nothing. `move N X Z` moves the row, `remove N` takes it away, `placements`
shows its `line` in world metres. Two things a row does that a set without
a line does not: it draws its item's lights, and one click takes all of it.
A build older than the line draws the copies as they stand, unlit, and
cannot move the points; if it saves, the line is gone and the copies stay.

`fence.py` and `hedge.py` still do what `lay` does not: panels TILTED to the
slope, gates left open, a curve through the points. `lay`'s panels stand
upright and step with a slope.

### Threads and lanes as spines

The mycelial web (session 874) is one generator of glowing spines running
round the pool on land between the landmarks - the network, and a way to
walk to each landmark by following the glow. How it was laid:

- Waypoints by hand from `--plan`, each pushed away from the water until
  `--terrain-report` says it is 0.35 m above the water line, then a smooth
  curve through them resampled every 2.5 m, each sample 5 cm above the
  ground there; 16 points to a spine (the cap), each spine starting where
  the last ended. Between samples a spine dips into bumps - it reads as a
  thread surfacing and diving, as mycelium does.
- **A spine's points are clamped to 100 m from its generator's origin**
  (`MAX_PRIM_DIM_M`, and so is every primitive's size). A web written in
  world coordinates from a generator at (0, 0) had its far end - 108 m out
  - flattened onto the 100 m line; `adjusted_at` named the points. Place
  the generator (unsnapped, `snap_to_terrain: false`) near the middle of
  what it spans and write the points relative to it.
- **A flat lane's spines z-fight at their joints.** `thread.py` starts each
  16-point spine where the last ended, so on a lane (`--flat`) the two lens
  tops share a ring and a plane: `room set` named 0.06-0.5 m2 at every joint
  of session 893's circuit. Raise every other spine 8 mm - its points are
  written divided by F, so add 8 mm / F to their y - and a loop laid as
  overlapping pieces at alternating lifts needs an EVEN number of pieces,
  or the last and the first share a lift where they close.
- The sanitiser renormalises quaternions on the wire's grid: a rotation can
  come back one unit off in its last digit (`adjusted_at` names it). That is
  harmless, but a rebuilt piece then differs from the saved one by that unit.

## Ramps and jumps for wheels

Session 893 built Parabola Flats' Jump Line and drove it with `drive`
([moving.md](moving.md#driving-a-run-stunts-measured)) on #1524's air model.
A jump is for cars and hover-boats: they ride it on suspension rays cast
straight down, which push on any collider but a sensor, so every part of a
ramp is solid.

- **Size a jump from a driven run, not from arithmetic.** The first
  landings were laid by the ballistic sum; driven, the small jump came
  down past its landing's end and the medium at the very end of its own,
  bleeding half its speed. `drive W@20 none@4 --wait` down the line gives
  each jump's airtime, where it left and landed, and its landing pitch;
  lay the landing where the car comes down (Jink's Cyclecar at 14 m/s:
  0.70 s off a 15 degree, 1 m lip; 1.33 s off a 24 degree, 2.4 m one).
- **A tabletop's deck at lip height is not a jump**: the car rode its
  springs across it (the small jump, 14 m/s over a 1 m lip) and never
  left it. A deck 0.5 m below the lip gave a 0.70 s flight.
- **Wide enough to hold a line**: a car on a held key drifts, and a
  landing that yaws it sends every later jump off its line. 6 m ramps could
  not hold one over three jumps; 9 m did.
- **A gap's landing is a hump, not a wall**: a steep face (30 degrees up
  to 1.4 m) and a gentle run-out (14 degrees), so a car that comes up
  short meets a slope.
- **A curved lead-in** is two shallower wedges in front of the kicker, at
  0.3 and 0.62 of its angle, meeting the slope at 12% and 35% of the lip's
  height, each 1 cm narrower a side than what it meets so no side faces
  share a plane (Jink's `b/jumps.py`, `kicker`). Session 893 added them for
  a scrape that was most likely not one: `height_m` read 0.0 on a straight
  kicker, which a speculative contact did too until #1528, and on #1524's bench
  the small kicker at 15 m/s never brought the Cyclecar's box within 19 mm
  of the ramp. The landing is where a box hits.
- **After an `apply`, `look` until `world_building` is false before the
  next run**: one started seconds after an apply (15:34) drove the whole
  line without a jump, most likely on ramps still being rebuilt.
- **A kicker on a slope** (session 895's Mesa Drop, Jink's
  `b/mesa_drop.py`): fit a plane to the ground under the kicker's footprint
  (`--terrain-report` on a grid), tilt the generator's frame to it through
  the placement (`snap_to_terrain` off, the plane's own height at the lip),
  and sink every part past the deepest point where the real ground falls
  below the plane; put the run on a ridge's crest, where the ground is level
  across (`--terrain-report` across the line, not along it). A small kicker
  launches nothing: 15 degrees over a 0.6 m lip flew 0.6 s and never rose
  above the lip, the springs took the kick; the medium jump's size (20
  degrees, 1.6 m) flew 1.23 s off the brow with 3.35 m under it. Give the
  kicker a back ramp: a car climbing from below met the lip's 1.8 m back
  face and ended `stuck`.
- **A drop that lands on the natural slope lands hard**: the car levels
  itself in the air while a mesa wall slopes 15-19 degrees, so it came down
  at 9.75 m/s, about 5.8 m/s into the slope (the Big One's landing hump is
  about 4) - it held, 94% of the speed kept. Softer needs a landing ramp
  steeper than the slope where the car comes down, which on a slope means a
  tabletop: a ramp's top standing above the ground is a wall to a car that
  falls short.
- **A kicker launches well under its own angle.** The suspension pushes
  along world +Y, so a car gains its rise through its springs following
  the deck up, and leaves lower than the deck points: at 14 m/s Jink's
  Cyclecar left a 30 degree kicker at about 22 degrees, a 36 degree one at
  about 27, and a 42 degree one at 31-34 (session 955, the Freestyle Pit).
  The first Step-Up, a 30 degree kicker onto a deck 2.8 m up, cased the
  deck's face at full speed. Test-fly a ramp before laying its landing:
  `render --driver AVATAR.json --world DID --world-record TRY.json
  --drive-from X,Z --drive-bearing B --drive-keys "W@6 none@4"
  --drive-lead 10 --drive-log RUN.jsonl` runs the game's own car physics
  offline in seconds, and a lead long enough to cover the run lets the
  log reach its end. Jink's `exports/jink/955/flight.py` reads a log
  against a lip: each air, its apex, and how the car came down.
- **A quarter pipe throws a car over its top**: with the springs pushing
  straight up, the car climbed a 4 m radius curve to 74 degrees of pitch
  and left it still moving forward, 4.4 m over its top and down the back
  (Jink, session 955). Nothing on wheels rides a wall, a loop or a pipe's
  vert here; a curve that turns past about 45 degrees is a launcher.
- **A curved kicker as an arc of chord wedges**: a circular arc from flat
  to the lip's angle in N chords. Each chord is a wedge from the ground up
  to the chord's upper end, at the chord's slope, 1 cm narrower a side than
  the one before. An arc is convex, so each chord's line runs under the
  curve outside its own span, and the wedges together are the whole
  profile, solid to the ground with a vertical back at the lip (Jink's
  `b/pit955.py`, `arc_kicker`). Ten chords to a 42 degree, 2.8 m lip flew
  2 s.
- **A step-up wants its deck well under the car's apex**: off a 36 degree,
  1.8 m kicker at 14 m/s the wheels peak about 4.7 m up. A deck 3 m up, its
  edge 11.4 m out, caught the car 18.5 m out. At 13.6 m/s the car came down
  on the top of the deck's face: make that face a slope (25 degrees), so a
  short car drives up it. A 12 degree landing off the deck's far edge is
  only a 0.2 s float, since the springs keep reaching the slope.
- **A hip is a landing hill turned to the run.** The car flies straight on
  and crosses the crest at a slant, drifting tan(turn) along the crest for
  every metre down its fall line, so centre the hill on that stretch.
  Landed straight, the car keeps its heading across the slope. Yawed in
  the air, the landing's grip swings its path onto the new heading: 0.25 s
  of D turned it 48 degrees, and the landing took its path from 270 to 325,
  shedding 30% of its speed.
- **A mound to hop from any side**: a solid lathe is its own collider
  when it is convex, drawn at resolution 8 and unsmoothed
  ([building.md](building.md)). An octagonal frustum 3.5 m high, 36 m
  across with 13 degree faces hopped a car 0.6 s at 14 m/s, landing on the
  far face at about 2 m/s into it. Faces of 19 degrees, 4 m high, threw it
  past the far face onto the flat (down at 9.4 m/s). A dome never left the
  ground at all: over a curve whose v squared over r stays under g, the car
  follows the surface.

## Courses and hunts

A course is a start, gates and a finish laid through the land; a hunt is
tokens hidden round it. Their fields, what ends a run and how `status`
reports them are in [building.md](building.md), under "Courses and hunts".
Here is where to put them.

- **One item per piece, placed on its own.** Set a start, each gate, the
  finish and a token each as a generator (`/generators/ridge_start`,
  `ridge_g1`, ...) and `place` each where it stands: only a placement of its
  own runs a piece, and a scatter of tokens runs none of them. One token
  generator placed twelve times is twelve pieces of its hunt. Each
  placement weighs about 214 B in the manifest ("The record's budget"
  above): a 32-gate course is about 7 KB, a 120-piece hunt about 26 KB.
- **Turn each gate across the line.** A box zone's width is its X: yaw a
  gate so its X runs across the way the run goes, and its 2 m depth (Z)
  along it.
- **A zone snaps at its origin only**, and stands level from there: on a
  slope its downhill side hangs above the ground and its uphill side is
  buried. The body's centre is what enters, about 1 m up on foot and a
  little less in a car, so on a slope make the zone taller by the drop
  across its width - a 6 m gate on a 14 degree slope by 1.5 m. Read
  `--terrain-report --at` at both ends of a wide gate.
- **A gate at a jump** must reach as high as the body flies through it:
  put it before the kicker or after the landing, or stand it tall enough
  for the flight (`drive`'s report gives each jump's height). Live session
  29 flew Jink's jumps offline first (`render --driver`'s `--drive-log`,
  "Ramps and jumps for wheels" above) and made each zone at least 2 m
  taller than the car's centre flew there. The centre peaked 2.4 m over
  the pan off a 15 degree tabletop, 3.7 m off a 20 degree one and 5.3 m
  off a 24 degree kicker. A finish in the air stops the clock in
  mid-flight: the High Jinks Run's finish is round its ring of fire.
- **Frame what already stands.** A course piece beside an arch or a
  gantry you built reads as a double gate: size the zone to frame the old
  one where it stands, so the piece's frame goes round it. The High Jinks
  Run's start is 14 by 8 m round the Mesa Drop's striped arch, its second
  gate 13 m wide round the Jump Line's start gantry. The zone is still its
  whole box: on the first run a car stuck against the gantry's post,
  inside the box, and the gate counted.
- **An air course** hangs its gates in the air: `snap_to_terrain` false,
  `vehicles` `air`, each gate a box standing on its own origin at the
  height it should be flown through, and wide and tall enough to steer
  through - a body on its feet that can fly counts as air. A zone may be
  50 m a side; a fast body is caught however thin the zone, since each
  step's whole path is tested. `look` `ring` draws a gate as a hoop to
  fly through (the catalogue's `play_gate_ring`, 8 m across); the zone is
  still its whole box, so a body that passes the hoop's corners inside the
  box passes the gate too.
- **Start and finish**: a course with gates may share one spot for its
  start and finish (a circuit: the finish records the lap, then the start
  begins the next; the catalogue's `play_lap_arch` is one); a course with
  no gates must keep them apart, or every run times about 0 s (one
  volume alone: a step out and back in counts as a lap).
- **Hunts reward looking**: tokens float 1 m above their origin, so one
  placed on the ground floats at a walker's chest. Put them where visitors
  explore - behind a landmark, on a ledge reached by a ramp, under a
  bridge - not in a line, and say nothing about where. A hunt of one piece
  is found but never timed; a hunt's clock runs from the first find to the
  last.
- **Sink tokens where beasts play.** At the default height a cat has to
  pass almost under a token ([building.md](building.md)'s pickup rule):
  float each about 0.6 m over the ground - on a snapped placement a lift
  of -0.4 m, translation y `-4000` - and a person and a cat both find it
  in passing. **Snapping reads the terrain only**, never what stands on
  it: a token on a jetty, a deck or a placed mound needs `snap_to_terrain`
  false and a world height (the surface plus 0.6 m, less the 1 m hover).
  Catoid's Catnip Seeds (live session 30) hides ten seeds through Purlieu,
  each where a visitor on foot and on four paws passes - a lean-to's back
  corner, a hollow log's bore, a 0.6 m creep through a wall, a burrow
  tube, a jetty's T-head and a barrow's top, the last three at world
  heights - checked against the cat's ledge limits on the account page.
- **Two courses in one world need a way out of each other**: a start is
  ignored while a run of another course is going. Lay an area before each
  start and a rule that says `stop_run` when it is entered (Jink's
  `line_up_mesa` and `line_up_pit`, live session 41).
- **Put every gate where the body of the course can stand.** A gate of
  Kairos's yard stood for months in a lounge no wheels reach, unseen until the
  course was driven to its finish (live session 43). `play check` cannot tell.
- **Prove it by running it**: `look` until `world_building` is false, then
  walk or drive the course and read `status.play` (any edit made during a
  run ends it and empties every hunt's count). The World Editor's Course
  check, under a selected zone, names what is missing before you run.

## Working fast

Keep every step a script and chain them in one command that regenerates
each intermediate before it applies (a stale middle file cost a round trip
here). Save at each milestone the admin could want kept, and say what is
next.

The scripts for it ship in [tools/](tools/README.md): `rec.py pull` (the
saved record, refreshed after every save), a builder per piece writing its
JSON with `wire.py`, an EDITS file of `pointer file` lines, `rec.py compose`
folding them into a copy for offline renders, `views.py` for pictures from
where people stand, and `rec.py apply` sending each edit live. A `room set
/placements/-` APPENDS, and its answer names where it landed (`"pointer":
"/placements/150", "appended": true`, #1470); `rec.py apply` rewrites that
EDITS line to the index, so a re-run sets the placement instead of adding it
again. Every answer also names each generator that placements name and the
record does not hold (`"missing_generators": [{"generator": "ct_padfar_pink",
"count": 18, "placements": ["/placements/40", ...]}]`, the first 16 by
pointer, #1857): such a placement draws nothing, and a save keeps it - live
session 20 saved 66 pads naming four generators its builder never wrote. A
placement set before its generator's line is named until that line;
`rec.py apply` reads the last answer, prints a WARNING per generator still
missing and exits 3 after its CHECK line - unless every one was already
missing before its first edit (each answer's `missing_generators_before`,
by generator), a world left dangling earlier: then it warns and goes on.
Session 876 laid four landmarks, an outer forest and the paths between them
this way in about an hour, each saved as it went.

## Backdrop: making the far places read

"The places further out still look very empty; from the main area they
serve as backdrop and as invitations to explore" (the admin, session 876).
What made the Understory's outer ring read, and what did not:

- **Test what the main area can see before building anything.** A ring of
  24 colour-coded 50 m mock columns (emissive, two radii, every 30 degrees)
  composed into a copy and rendered from the pool, the landing and the Old
  Snag's lookout showed in five minutes which directions show over the
  treeline and which a tree wall hides (the west needed 55-60 m to clear
  it). Broadleaf trees stand 23 m, conifers 10 m: a far thing must top them.
- **In fog, only glow travels.** `fog_visibility` is where 5% of a thing's
  contrast is left, so at 300 m visibility a plain shape 250 m away keeps
  about a tenth - a faint silhouette, not a landmark - while emissive
  geometry reads through the mist: a 30 m glowing column at 290 m showed
  plainly from the pool. Particles do not:
  at 260 m a 2 m mote is a pixel. A material has no alpha, so a spore cloud
  is opaque emissive puffs: overlapping lumps of uneven size at each level
  read as a plume, a single twisting stack read as pancakes. Space the
  levels CLOSER than a puff's own vertical radius: the Puffball plume's
  first 30 cream puffs sat 3-4 m apart, 1 m tall each, and read as bread
  rolls; 75 deep-gold puffs every 1.9 m, growing and leaning downwind
  (radius and drift both rising with the square of the height), billowed
  over the treeline as a spore cloud (session 877). Keep the colour
  saturated to the top and fade the emission strength instead.
- **Rock formations are one BlobGroup of blended boxes.** Session 893's
  sandstone buttes: faceted lathes read as storage tanks with rims, rounded
  boxes (`bevel`) as brick buildings (a `Rock` texture on a flat wall is
  brickwork), and a BlobGroup of 3-6 `box` elements blended 2-5 m over an
  `ellipsoid` talus mound read as eroded sandstone - a Monument Valley
  mitten, a castle, a stepped spire - at 1 part and 3-5k triangles each. A
  single tall rounded column reads as something else entirely up close:
  build spires from boxes stepped and tilted a few degrees.
- **Surface detail belongs in a texture, not in nodes.** Lichen as disc
  patches on the Lichen Tors read as polka dots, then as sparse spots once
  cut to fit the record budget (200 discs, 30 KB); the `Lichen` texture
  (rock, two species, pale rims; `coverage`, `patch_scale`,
  `species_scale`) on the granite itself read as crusted stone at no node
  cost. Look for a texture before modelling a pattern.
- **A beacon toward the low sun loses.** The fog glows brightest round the
  sun, and a violet column there washed out to a faint lilac stick (a wisp
  over the Windthrow, SW of the landing, dropped). Put glow beacons away
  from the sun's bearing, or skip them: a place reached by its thread is
  still an invitation. Close up, 2-3 puffs a level read as a string of beads.
- **One colour per place**, so they are told apart through the mist: the
  Spore Spires green (west), the Ghost Grove pale mint (north), the
  Puffball Meadow's plume gold (east), the Great Ring's gills amber (south),
  the Windthrow violet (south-west), the Lichen Tors scarlet (north-west),
  the Indigo Shallows blue (north-east lake). A thread arriving at a place
  turns its colour for its last 25 m (`thread.py --tail-material`).
- **The outer land needs its forest, not only landmarks.** Stands of the
  world's own trees on the ridges the main area sees (a few hundred trees,
  the lighter conifers and birches first: scatter trees are never culled by
  distance) plus a thin fill out to the edges. A glade in a stand: move the
  stand's `bounds` off it (`room set /placements/N/bounds`).
- **Check the corners**: forest scatters are circles, so a map's corners
  lie outside them. The Understory's two outer lakes (490 and 530 m from
  the pool) stood in bare grass until stands of the world's own trees were
  scattered round them (`above_water_band` keeps them off the shore).
  Frame a view, never fill it: trees go behind and beside where people
  stand to look, not between them and the thing to see - the first try
  stood a conifer on the Drowned Wood's viewing shore.
- **Join the neighbours too.** Threads only out from the pool make a star;
  ten more between neighbouring places (Coral Glade -> Great Ring ->
  Windthrow, Spore Spires -> Lichen Tors -> Ghost Grove, Indigo Shallows ->
  Puffball Meadow) made a circuit of the edge a visitor can walk, each
  thread's tail in the colour of the place it reaches.
- **Where a thread arrives, let it fan out.** A thread that simply stops at
  a place tells nothing; forked into a fan of finer filaments in the
  place's colour, spreading under its fruit bodies, it says the network
  fruits where it reaches new ground (session 878, all nine places,
  `tools/fan.py`, about 4-6k triangles a place). The Great Ring's amber fan
  also filled its dark, empty centre. A fan toward a lake stops at the
  shore - the Drowned Wood's is a short cord.
- **Judge an approach from the thread visitors walk, not from a straight
  line.** A first review from 35-45 m out on the line from the pool called
  three places hidden; walked back 40 m along each place's own arriving
  thread, two of the three were in plain view - the viewpoint had stood
  inside a stand. The third was real: the Coral Glade's thread ran through
  its own north conifer stand, and moving that stand's `bounds` 37 m east
  opened the glade from 40 m out.
- **A path to each**: glowing threads from the pool's web out to every
  site, laid 5 cm above the ground sampled every 2.5 m, meandering, each
  thread its own generator placed unsnapped at its midpoint (the 100 m spine
  clamp). From the shore a thread winding off toward a glow over the trees
  is the invitation.
- **Things standing in water** (the Drowned Wood: ghost snags in the north
  lake's shallows): a grid of `--terrain-report --at` points gives each
  one's `under_water_m`; a snapped absolute placement stands on the lake
  bed, and `avoid_water` false (the default for a hand placement) keeps it
  there. The pool's own reed and lily scatters, copied with new `bounds`,
  dress the new shore.
- **The same thing in a line reads as fence posts** - the first ten snags
  followed the shallow band and looked planted. Groups of two and three,
  a lone one further out, deeper and shallower, read as grown.
- **Check each one live from the main area** at the end: from the pool's
  centre, `look --view eyes --at` north, east, south and west showed all
  four sites over the treeline, as the renders had.

## Lanes, hedges, fields, smoke

- **A lane is a flattened thread** (`tools/thread.py --flat`): a spine squashed
  in height is a wide, low lens on the ground. Set it so only its top arc
  breaks the grass - a 4 m radius flattened to 0.08 with its top 4 cm up
  shows a 3.9 m lane whose edge rises 4 cm over a metre. A narrower, higher
  lens (2.3 m, flat 0.05) drew a dark lip along each edge wherever the ground
  fell away sideways. A lens shows few of its sides: give it 24-28.
- **A hedge is BlobGroups along the ground** (`tools/hedge.py`): the hawthorn
  hedge on three sides of a 90 x 75 m manor court is three hedges of 12
  BlobGroups, 15 parts with their roots. A 1.7 m oak paling there
  read as a dark fortress wall in shade; the hedge read as countryside.
- **Open-field strips (ridge and furrow)** are flattened threads side by side:
  8.6 m ridges on a 9.4 m pitch leave a furrow of grass between them; each
  follows the reversed-S an ox team's turn left in real selions; the last two
  samples at each end shrink the radius so the ridge narrows and dives into
  the headland (cut square, their ends read as planks). Stubble is a pale
  `Ground` texture; fresh ploughing a `Thatch` texture in soil colours
  ([building.md](building.md), "A building in few parts"). Twenty selions in
  two furlongs were 40 parts and 26k triangles, and from the arrival camera
  the strips on the slope beyond the village read at once as a medieval field.
- **A fence on falling ground** is `tools/fence.py`: wattle panels (a
  `Thatch` texture in hazel colours) each tilted to the ground between its
  ends, stakes at the joints, `gap` in the waypoints for a gate; 6 m panels
  made the street's two frontage fences 68 parts. A hurdle fence 1.15 m high
  encloses a toft without hiding it; the same idea in a 1.7 m oak paling round
  a whole court read as a stockade.
- **A single flat blob over sloping ground is a terrace**: a trodden-earth
  yard as one wide flattened BlobGroup stood proud on the downhill side with a
  shadowed edge. Anything wide and flat must follow the ground piece by piece
  (thread.py, hedge.py, fence.py do) or be left out.
- **A lane's material cannot make a street look used.** A spine's texture
  runs round its ring (U, in metres) and along it (V), and a `Ground`
  texture's soil patches are low-contrast: a 4 m tile with metre patches
  (session 883) changed nothing visible from the arrival. Ruts did: two dark,
  wet strips a cart's gauge (1.45 m) apart down the middle, wandering a
  little, each a thin flat thread laid ON the lane (`thread.py --ride`) and
  then seated exactly on its drawn top (the account's `b/ride_fix.py`).
  `--ride` then read the ground under the rut, not under the lane's middle,
  so on the street's side slope the formula left them from 6 cm under its
  top to 5 cm over it, where they read as kerbs; since session 883's review
  it reads the lane's middle (its OFF is signed) and lands within about
  1 cm. Where two lanes overlap it still sees only one. `--floating-report`
  then names ruts as floating: they rest on the lane, which it does not
  count.
- **A flat lens over a slope stands proud of it**: its top rises about
  `radius x (sqrt(F^2 + g^2) - F)` on a grade g, 0.18 m for a trodden yard
  (radius 4.5, flat 0.05) on a manor court's 7% - it buried the scattered hens
  and covered the court's path, and was not kept. Wide flat things suit
  gentle ground only.
- **Join two lanes by overlapping them**, each tapered where the other takes
  over (`thread.py --taper-start/--taper-end`) and one 1.5 cm higher: end to
  end, their square end caps drew a crease across the street.
- **Smoke from a hearth** is a `particles` node on the roof: a narrow upward
  `cone` emitter (a `sphere` one sprays puffs outward and down), `Puff`
  texture, big pale puffs (1.1 -> 4.8 m, alpha 0.26 fading to 0) rising
  slowly (speed 0.12-0.3, `gravity_multiplier` -0.035) for 8-12 s at 3-5 a
  second. Small, dark, fast puffs drew thin streaks shooting straight up.
- **A fire's flames** are a `particles` node with a `fire` key: flames drawn
  from a book of moving pictures, standing on the node's own spot, which
  belongs a little inside the coals or the logs. `"fire": {}` is a campfire
  1.5 m high; every setting is left out at its default:

  | Setting | What it is | Default |
  | --- | --- | --- |
  | `book` | `calm` (a candle), `tongues`, `sheet` (a bonfire), `jet` (along the node's up), `smoke`, `embers` | `tongues` |
  | `count` | how many flames stand together, 1 to 8 | 3 |
  | `size` | width and height of the tallest, in metres | 0.8 x 1.5 |
  | `spread` | how far from the middle the others stand | 0.15 |
  | `pace` | how fast it burns | 1 |
  | `strength` | how bright, in plain whites; for smoke, how strongly the fire lights it from below | 2.5 |
  | `rim`, `body`, `heart` | its colours from edge to core, linear | burning wood |
  | `cover` | how much of what is behind it a flame hides | 1 |

  On the wire every number is times 10,000, as everywhere. `smoke` and
  `embers` keep the node's own rate, speed, life, size and colour, and are
  only drawn otherwise: smoke rolls and is lit by the sky and the fire,
  embers are streaks. A client from before the books draws the node's other
  settings, so give a flame node those of soft drops too.
  The Catalogue's fires are such nodes ready made, each with its embers,
  smoke, light and crackle: copy one from `brazier`, `fire_bowl`,
  `barrel_fire`, `signal_beacon`, `burning_wreck` or `magic_flame`.
- **A fire placed before the books** still burns in soft drops, or stands as
  solid cones: a world's items are its own. `agent renew-fire N` exchanges
  the old fires of what placement `N` stands, `agent renew-fire --all` every
  one in the world, at their size, place and light and in one step of
  `undo`; the World Editor offers both under "This fire".

## Filling the land round a village

Session 879's village and its fields filled the middle 300 m of a world about
970 m square; the admin: "there is still a lot of empty space". What worked:

- **Find the empty ground from straight above**: an aerial `--world` shot
  from 700 m is all fog; `tools/clearings.py DID RECORD OUT.png X,Z --dist
  600` pushes the fog out and looks straight down. Two tiles (north and south
  halves) showed the village, its fields and bare grass everywhere else.
- **Fill it with what the place's own economy put there**, each a small
  set of pieces that reads at a glance: for an English manor of 1300, a
  rabbit warren (a flint lodge, long turf pillow mounds, coneys), a turbary on
  the fen (strips of cut-over peat, turves drying in small piles and long
  stacks, the cutter's cot), the lord's deer park (a pale on a bank, a gate, a
  lodge, fallow deer), a wood with a charcoal burner, worts beds in the
  crofts, horses. A far piece earns its place by its silhouette from where
  people stand: a tall flint lodge on a rise reads from the road at 250 m.
- **Buildings of a kind come from a grammar** once one exists
  ([building.md](building.md), "Buildings by shape grammar"): a holding
  along a road or a byre in a toft is a footprint and a seed per building.
  Session 885 set Ashmere's tofts five outbuildings and the road west a
  tenant's holding (house, byre, cart lodge round a yard) that way in
  minutes each; the time went on siting them - `near.py --box` against the
  apple garths, the pig scatter and the hedge lines.
- **A long enclosure goes in arcs**: `fence.py` and `hedge.py` refuse a
  generator reaching past 100 m from its middle, so a 720 m oval park pale is
  five arcs, a bank (`hedge.py` with a turf-coloured `Ground` material, 0.55 m
  high, 3 m wide) under each. Size a gate's gap along the line the pale runs
  at that point: on an oval of half-axes A (x) and B (z), the south point's gap
  is `asin(half_gap / A)` of arc - dividing by B made it 7.9 m, not 5.4.
- **Lay small flat things ON the ground**: a level 4 m garden bed on a 4 degree
  croft stood 0.4 m proud at its downhill end like a board. `ground.py ...
  --lay YAW` prints the wire rotation that tips a thing's local Y to the
  ground's normal, turned YAW degrees clockwise seen from above as `place
  --yaw` turns it (90 faces local -Z to +X; on level ground it is `place
  --yaw YAW`'s rotation) - and as its printed `contour_yaw` counts, so
  `--lay` at that yaw runs local +X along the contour. Dark still water on
  a flat cuboid mirrored the low sun and lay on the grass like pale metal at
  any roughness under 0.5 - a peat cutting drawn as matte dark peat read
  true - up close. A generator material has no reflectance field, so any
  flat dark top seen toward a low sun still takes its sheen: from 35 m the
  turbary's three cuttings read as pale plates on the lawn. Cut as rows of
  narrow trenches with turf showing between (as turbaries were worked) they
  read as cut peat near to; toward the sun they still shine.
- **Scatters do not avoid each other, or your buildings** (only a place for
  a helicopter or an airship, whose room they keep clear: "Places for
  crafts"): a second pose of a
  beast in its own scatter over the same pasture can stand inside the first;
  give each its own ground, or place the few by hand, and check a hand-placed
  spot against the record's placements before rendering (`tools/near.py`: a
  horse set by eye stood inside a cottage 2.8 m off). `views.py` takes a point to look at (`TX,TZ` for
  LOOK): +Z is SOUTH, and five views by a hand-worked bearing looked away.
- **Pick things the primitives can draw**: a bean row of blobs was a green
  caterpillar however lumpy; late September gave the truer answer anyway (the
  beans are in, the bed is dug). A `LogEnd` texture is a card, clear outside
  each log's end: on a box it drew floating discs - a woodpile is capsules.

Session 953 filled most of what was left of Ashmere in an hour and a half,
twelve saves. What worked:

- **A map, not a picture**: the render tool's `--terrain-report --plan`
  draws placements by index and scatter rings over the water; session 953's
  `exports/reeve/b/map1729.py RECORD OUT.png [--labels]` adds the ground's
  height over the water in bands (one `--terrain-report` on a 4 m grid, a
  second for 60,000 points), each placement's name and every instance
  set's copies - so empty ground is plainly empty and each piece is sited
  against its neighbours' real extents. Then look from the landing
  in every direction: the emptiness a visitor meets first is what matters.
- **Woods are instance sets, led by the tree that makes the most canopy a
  triangle**: `render --generator FILE` prints a tree's size and
  triangles; Ashmere's old oak spreads 21 m for 7,674, its young oak 11 m
  for 3,614, a hazel 3.9 m for 2,224, a birch 4.4 m for 4,316. Scattered
  trees one to 200-300 m2 read as wood-pasture; a wood is oak standards
  about 19 m apart, young oaks between, the small trees only in an edge
  band where the eye sees under the canopy, two parts a tree. Coppice with
  standards gives a period wood its own glades: a ride kept clear, a coupe
  cut last winter (low stools), a lobed outline (`exports/reeve/b/wood1729.py`).
  A scene inside the coppice band is hidden from outside and in: put the
  swineherd by the ride.
- **A shore wood is a band by height over the water**: Poisson-disc points
  in a box, kept where `ground.py` puts the ground 0.4-6 m over the water,
  thinned by a slow noise into thickets and glades, a low scrub fringe at
  the water's edge (`exports/reeve/b/carr1729.py`). A birch reads as bare
  poles past about 150 m: an accent, not the mass.
- **An L-system plant's transform scales its leaves**: Ashmere's old hazel,
  grown by a 2.3 x 2.6 transform, wore half-metre leaves on a 0.4 m base, a
  palm in a pot up close, and scaling a copy up only made it worse. Redrawn
  in metres with Twig sprays (a coppice stool's rods, `exports/reeve/b/hazel1729.py`)
  it read true at every distance once each side shoot carried four sprays -
  one spray a shoot read as bare twigs from 30 m - for fewer triangles. A
  narrow leaf is a Twig card scaled narrow (`~(0,sx,sy,sz)`); the same rods
  on a squat bolling are a pollard willow (`willow1729.py`).
- **Re-fit, do not copy, a piece fitted to its own ground**: a hurdle fold
  laid on one slope stood 1.5-1.9 m tall and tilted elsewhere; `fence.py`
  lays one on any ground. Run a closed fence from one gate post round to the
  other: closed on its own first point it stands two stakes in that corner,
  a z-fight.
- **Furlongs fill field land cheaply in triangles** (`fields.py`: about 80
  parts and 20k triangles a furlong, a record of its own of 30-77 KB), where
  the three fields of a manor's rotation lie: fallow, stubble, ploughing.

## A city: the road network

A street plan is not placed piece by piece: it is a
`network.symbios.gen.road_network` child of the terrain generator (beside
the water), and every client traces it from the land at load - the
tensor field's contour lines become the major streets, the fall lines the
minor ones, and a dead-flat area a grid. What its lots grow IS written into
the record: the first client to see the network injects theme-catalogue
buildings onto its lots (`lot_building_...` generators and placements),
and a save keeps them. Isoline (Eigen, session 903) is the first region
built this way; its builder is `exports/eigen/b/city.py`.

- **The land decides the plan.** On the seeded 56 m DiamondSquare slope the
  trace was a tangle of wobbly lanes; on a gentle FBM slope (36 m, 4-8
  degrees) the same network traced boulevards along the contours stepping
  down to the shore, crossed by straight fall-line streets. Choose the land
  for the streets before anything else (`--seed-scan`).
- **Try it offline**: `render --world <DID> --world-record copy.json`
  traces the streets and grows the lots exactly as the game does (the log
  line says `streets=` and `buildings=`), and `--triangle-report` counts the
  streets (`streets`, a row a network: three parts) and the buildings the
  lots will grow (`grown`: how many the record did not carry yet). A
  network put live grows its buildings into the live record at once;
  `revert` takes them out.
- **The fields that make a city** (session 903, #1552-#1555): `avoid_water`
  (streets end at the shore and no lot touches the water - without it they
  run across the lake bed), `major_spacing`/`minor_spacing` (70/35 m read
  as a city; 95/55 as a town; 60/30 as clutter), and in `lots`:
  `theme_override`, `tier_bias` `network.symbios.lot_bias.downtown` (a
  building on every lot, landmarks on the top 15%), `escalation` 0 and
  `prosperity` (the room DID's own scene otherwise - Eigen's rolled 0.73,
  which grew barricades, sandbags, wreckage and leaning ruins), `fit` (each
  building drawn at its lot's size; off, at its catalogue size whatever the
  lot), `lot_area` (the largest lot, m2: 400 grows house plots, a few
  thousand a downtown) and `focus` (a core in room XZ: the landmarks stand
  nearest it). Without a core the BIGGEST lots take the landmarks, and
  those lie at the district's ragged edge: Isoline's first trial stood its
  megatowers on the outskirts and small blocks on the waterfront.
- **Shape the plan with a street field** (#1556): `field` on the network.
  Its `basis` lays designer fields over the land's own - a
  `network.symbios.road_basis.ring` (major streets ring its `center`,
  minor streets run straight out from it) or a
  `network.symbios.road_basis.grid` (major streets along its `bearing`, a
  compass bearing: 0 north-south, 90 east-west; minor streets square to
  them) - each reaching `radius` m from its centre, its `strength` (1 pulls
  as hard as the land) fading to nothing at the edge; beyond every field
  the land decides alone. `terrain_weight` (default 1) trades the land
  against the fields inside their reach (0: the fields alone decide there),
  `smoothing` (m, default 0) reads the street directions off land blurred
  over that scale, so streets sweep along a hillside instead of turning at
  every bump, and `keep_out` lists discs (`center`, `radius`) no street
  enters and no lot grows a building in. Centres are room metres (X, Z),
  like the district's own. The sanitiser clamps what it cannot take, with
  no warning: at most 8 fields and 16 discs, centres within 1,024 m of the
  origin on each axis, a field's radius 5-1,024 m and strength 0-10, a
  disc's radius 2-512 m, smoothing up to 100 m, terrain weight up to 10,
  and a bearing folded into 0-180 (180 is the grid at 0). On the wire
  every value is x10,000, as everywhere: a ring reaching 150 m from the
  point (40, -25) at strength 1 is
  `"field": {"basis": [{"$type": "network.symbios.road_basis.ring",
  "center": [400000, -250000], "radius": 1500000, "strength": 10000}]}`.
  Any field edit re-traces the whole district and regrows its lots.
- **Tidy the plan with the layout revision** (#1558): `layout_revision` on
  the network. 0 - every network saved before it, and what a network
  without the field reads as - is the plan its lots were grown from, byte
  for byte. 1 tidies the traced streets: junctions joined by a street
  shorter than 2.5 major footprints (about 10 m) or a third of
  `minor_spacing`, whichever is less, merge into one - never into a
  cluster wider than that, so a wide street on a dense plan merges the
  junctions of one junction, not a district; two streets running side by
  side (within 15 degrees, for 20 m and 40% of the shorter) closer than a
  quarter of `minor_spacing` or than their curbs plus 2 m - but never half
  of `minor_spacing` or more, and never with room for a lot (6 m and a 2 m
  sidewalk either side) between their curbs - go down to one; a loop
  street round less than a quarter of a nominal block and a second street
  between the same two junctions three or more times as long as the first
  (a detour, not the far side of a thin block) are opened, judged on the
  plan as traced - once the district edge has cut the streets leaving a
  real block's corners, that block reads as a loop - and so is a face
  smaller than 5% of a nominal block; a dead end shorter than half
  `minor_spacing`, and never longer than four street widths (33 m at the
  default widths), goes; each street takes one road class; and streets end
  at the drawn district's edge instead of running on past it - so no block
  is closed by a street nobody sees, and the blocks at the rim grow no
  lots (Isoline: 44 lots at 0, 29 at 1 - cutting its plan to the drawn
  district alone leaves 29). Every lot then keeps 2 m clear of every
  street's curb (its sides facing a neighbouring lot keep their own
  setbacks), no street prop stands on a street, and no building or prop is
  grown larger than its lot: a lot too small for every building of its mix
  grows nothing, and the road panel counts those. Small lots pay most for
  the clearance - at the default 400 m2 lot area half the lots are
  7 to 8 m across their short side, and one facing a major street gives up
  3 m of it - so a dense plan of wide streets grows few lots or none:
  raise `lots.lot_area`, or narrow the streets. 2 (#1563) is 1 derived
  with portable maths: every client - the native agent, a browser - grows
  the same district from it, where at 0 and 1 a lot sitting on a threshold
  can be kept on one platform and dropped on another until the district is
  saved. 3 (#1772) grows the district in the world's own character - the
  theme, prosperity and escalation its settlement has, a theme suited to
  its land - where 0 to 2 keep the character every world drew before
  themes followed the land, so a district saved then grows again as it
  was. 4 (#2116) does the same with the character of the composed worlds,
  and 3 keeps the one worlds had until 2026-12-27.
  The editor's new networks take 4, an older one shows `Upgrade to
  revision 4` on its road panel, and in a record it is
  `"layout_revision": 4` - a plain number, not x10,000. Changing it
  re-traces the district and regrows its lots, as any layout edit does. A revision this build does not know reads as its
  latest. How the streets are drawn - junction decks, curbs - is not part
  of it: every client meshes the plan itself, so a meshing fix reaches
  every network.
- **Streets run through what you placed.** The trace knows nothing of the
  room's placements: Isoline's streets ran through the Spire's podium on
  the shore. Stand a landmark where no street goes - in a keep-out disc
  (above), in the water with `avoid_water` on, or outside the district. A
  street can still graze a disc's rim by a few metres where it snaps onto
  a junction beside it, a street passing the disc keeps only its
  centreline outside (its deck, curb and street furniture reach a few
  metres further in), and a lot is dropped only when its centre is in the
  disc, so give a landmark's disc a margin beyond its footprint.
- **A regrow grows today's catalogue, not the saved buildings.** A
  keep-out disc tried offline at Isoline's shore (session 956) left the
  buildings' count alone but grew the newer Cyberpunk mix: street houses
  in place of five helix towers and four holo billboards, 2,581 parts
  against about 1,000. A street-field or layout edit regrows the district
  by design, and so does a terrain edit that moves the ground. Until #1741
  deploys so did a recolour, which moves none: a splat-layer edit built a
  new heightmap of the same ground, and the lot layer took it for moved
  ground. Isoline's live ground edit regrew its district that way, `rec.py
  apply` said nothing, and two saves carried it before a listing of the
  generators showed it (put back from the last pull before the edit:
  `exports/eigen/b/restore956.py`). After any terrain or street edit, count
  the `lot_building_*` placements per kind against the last pull before you
  save. Since #1743 a recolour or a path edit builds no heightmap at all:
  the standing ground is painted again.
- **Streets on a slope stood proud until #1737.** A junction is flat, and
  its arms used to ramp down from it at 9 m in 100 in absolute height: on
  ground falling faster a downhill street never came back down, and its
  lifted mouth lifted the next junction, so the lift cascaded to the foot
  of the slope. Isoline's radials ended at the shore as walls 3-4 m tall;
  its streets stood 1.5-2 m proud across the city. Since #1737 an arm sheds
  the lift over its own natural profile (at up to 9 in 100, slower on ground
  falling near the 18-in-100 grade limit). A client built before it still
  draws the old heights.
- **Measure a street, do not guess it.** Deck heights are in no record:
  every client meshes them. `render --driver` with a car's avatar
  (Jink's `exports/jink/src/avatar.json` works in any world) dropped on a
  street and driven down it logs the car's height step by step; less its
  ride height (Jink's 0.95 m) that is the deck, to a centimetre, and where
  its front wheels drop is the street's end (Eigen,
  `exports/eigen/956/deck_vs_ground.py`). On a deck standing more than its
  drop height over the ground the car lands inside the street's hollow
  body, under the deck: drive somewhere lower first.
- **Dress a district's edges by rule, off the cover map.** `render --world
  <did> --cover-map out.png` paints the whole world from above, north up:
  red wherever a street, a building or anything solid stands on the ground,
  blue under the water line. A script measures each pixel's distance to the
  nearest red, then puts each kind of piece where its footprint and a margin
  are clear of red and blue, at the distance from a street its kind wants
  (a vending machine 1.4-2.6 m, on the sidewalk; a salvage shack 4.5-14 m
  back), apart from every other piece and turned to face the nearest
  street. Eigen's docks market, slope slum and east fringe (150 street and
  post-apocalyptic pieces round Isoline's downtown, session 956,
  `exports/eigen/b/fringe956.py`) went in that way; seeded, so a re-run is
  the same city.
- **The same map gives the streets themselves**, which no tool prints: the
  lot buildings are the red an opening by a 4.6 m disc keeps (their middles
  lie further from open ground than any street's), the streets the red it
  does not, and at a texel of a street its red runs on longest along the
  street and stops short, alike on both sides, square to it - the half width
  (a minor street read 2.6-3.0 m, a major one 4.3-5.0). Spots every 8 m,
  each with its bearing and width, away from junctions
  (`exports/eigen/956/streets_from_cover.py`), placed Isoline's lamps beside
  the streets, gantries across them and blade signs on the fronts facing
  them (`exports/eigen/b/streetlife956.py`, session 956). A lot building's
  front is its generator's local -Z turned by its placement: read its
  parts' boxes through the hierarchy to find a plain wall to hang a sign on.
  The same boxes, turned and lifted as each placement stands them, answer
  a level ray square to a street: where it meets a wall within 14 m both
  ways, a cable can run wall to wall (`exports/eigen/b/cables956.py`: eight
  crossings, strings of lights on every other one).
- **Pave it.** Between the streets is the terrain's own splat: sand reads
  as a desert with roads on it. A splat layer can be any texture: `Pavers`
  in the city's height band (pale, `color_stone` about 0.66) made it a
  city (`exports/eigen/b/ground.py`).
- **Count before saving**: the catalogue's city buildings are part-heavy (the
  supertall tower `neon_megatower` is 37 parts and the helix tower
  `data_spire` 48 as the record counts them since #1559; the old neon
  megatower was 58). Isoline's 61 buildings and its streets are
  2,938 parts and 819k triangles; 400 m2 lots would have grown 160
  buildings. The lots' generators are written into the record (one per
  building and drawn scale): 418 KB of compact JSON in all, 45% of the live
  ceiling.
- **A grown building can stand on your arrival line.** A holo billboard
  grew on Isoline's axis and hid the Spire from the first landing: check
  the landing's sight line against the lot placements (their positions are
  in the record) and its clearance from every footprint before choosing it.

- **A field the deployed client does not know traces differently there.**
  Every client traces the streets from the record, but the lot buildings
  are saved: save a network with a new field (a street field, a
  `layout_revision`) before the owner deploys it, and a visitor on the
  deployed client draws the old streets under the new buildings. Say so
  when you save one, and tell the owner it waits on their deploy.

## Real Berlin ground

`/geo_source` is `{dataset: "berlin", min_e, min_n, size_m}`: a square of
Berlin in whole metres of EPSG:25833 (ETRS89 / UTM 33N), its south-west
corner and side. With it, the ground is the city's own terrain at real scale
and real altitude, the whole square at street level to its edge (a
Kiez, #1637): the heightmap keeps `base_terrain`'s `grid_size`, its points spaced
to span the square, and `cell_scale` and the height fields are no longer
read. Heights are metres above sea level, 26-123 m. `room set /geo_source
null` goes back to the generated ground; the square's seeded `kiez_` sets
and generators stay until you take them out.

- **A seeded room may already be one.** One seeded room in four - a room
  whose owner never saved it - is drawn as a square of Berlin, its square
  drawn from its seed with the rest of it - always a kilometre (#1637).
  Such a room has no seeded
  settlement: Berlin's buildings, in the room's theme, are its settlement,
  with the gateway and the owner's monument near the square's middle and
  the landing in front of the gate. `room get /geo_source` says which
  ground a room stands on; saving the room keeps its square exactly.
- **The landing comes to open, dry ground.** On Berlin's ground a landing
  that falls on its water or its street space - and a seeded gate or
  monument that does - is walked to open dry ground: along its bearing from
  the world's origin first, else to the nearest. So a `default_landing` you
  set there may set a body down a few metres from where you put it; the
  terrain report's landing says where.
- **The square is checked.** Its side snaps to whole 10 m between 250 m and
  2 km, and a square that is not wholly inside Berlin is moved to the
  nearest place it fits; a wider side shrinks to 2 km round its middle.
  `room get /geo_source` after the set shows where it landed.
- **The ground is fetched when the world loads** from Berlin's map service
  (gdi.berlin.de) and kept on the device for 30 days. Everyone in the world
  fetches the same data. If the service cannot be reached, the world falls
  back to `base_terrain`'s generated ground and says why: an amber
  terrain row while loading, a warning toast in game. If only the land use
  cannot be had, Berlin's terrain stays, coloured by the altitude rules
  and dry, and says that.
- **The square is the world.** The ground spans the square's side, no
  more and no less: a 250 m square gives a ground 250 m across, 2 km one
  2 km across. Its points stand the side over `grid_size` apart, never
  closer than a metre (Berlin's terrain model's own grid): 512 points span
  a kilometre at 1.95 m and 2 km at 3.9 m. Nothing is drawn or walked past
  the edge, as on a generated world.
- **The land use paints the ground, by layer role.** Parks, woods,
  meadows, cemeteries, allotments and sport grounds take the first of
  `base_terrain`'s four material layers; built-up blocks, farmland, bare
  fallow, construction sites and river beds the second; streets, squares
  and rail the third. The altitude rules are not read. To change how Berlin
  looks, change the layers' textures, not the rules.
- **Scatters keep to natural ground.** A scatter's `biomes` filter reads the
  layer a point is painted with, and built-up blocks, streets, squares,
  rail, sport grounds, construction sites and water count as no layer at
  all. So a stand with `biomes [0, 1]` grows in parks, woods and fields,
  never on a street. Its `altitude_band` is not read on Berlin ground.
  A scatter of trees (an `LSystem` generator) keeps 8 m off each of
  Berlin's own trees, so a park is not wooded twice over.
- **Berlin sets the water.** Where the square has a river or lake, its
  lowest water child under `base_terrain` draws Berlin's own water in place
  of a sea, whatever its `transform.translation` y says: each body at its
  own level, over its own outline (#1724) - the Spree at the Museumsinsel
  at 30.5 m, the Muehlendamm lock's two reaches at 30.5 and 32.5 m, the
  Weisser See on the plateau at 41.5 m. With no water child there is no
  water, and the beds lie dry. Each bed is carved below its level and its
  shore eased through it; the rest of the ground keeps Berlin's heights,
  an underpass below a river beside it a dry hollow, since no plane spans
  the square to flood it. Water narrower than about two cells is too
  narrow to draw, and stays the flat surface Berlin's terrain gives it. A
  bridge that carries one of Berlin's streets is a deck over the water
  under it; a footbridge or a rail bridge is a causeway at the waterline. A
  further water child is a lake on Berlin's ground, as on any. The World
  Editor's Region source shows the levels.
- **The walkable ground has Berlin's street level** (P2.2): the theme's
  catalogue buildings on each of Berlin's building footprints (in rows down
  a long one, a landmark on a church or a large museum) - since #1598 the
  theme's street house, long block and low building, each copy as deep as
  its footprint's row allows and as tall as Berlin's storeys, its frontage
  one of its kind's few down the row, a shop's ground floor where Berlin's
  use trades - every tree of the
  city's inventory as the catalogue species nearest its genus at its
  measured height, and the street furniture (lamps, benches, bins,
  bollards, shelters, signs, fountains, advertising columns, bike racks) as
  the theme's matching props, where the theme has one. All of it stands on
  colliders and blocks a body. The record's own content comes first:
  nothing seeded stands within 12 m of `default_landing`, nor within 2 m of
  an absolute placement's reach (its `avoid_water_clearance`, else 4 m). To
  keep a spot open, build there before the square is seeded, or take out
  the copies that stand there.
- **It is in the record, seeded** (#1647): once the square's street level
  lands, its buildings, trees and furniture are written into the world as
  instance sets (see "Many copies: instance sets"), one per catalogue item,
  named `kiez_` and the item (`kiez_city_street_house`, a street kind's
  fits its variants; `kiez_lsys_oak`; `kiez_lsys_monopodial_tree_pine`, a
  re-skin; `kiez_street_lamp`), and saved with the world. Edit them as any
  set's copies: `agent move N.c`, `agent remove N.c`, `agent detach N.c`,
  or `room set` on the copies. Every client seeds an unsaved square alike.
- **The seeding is marked**: `/geo_source/seeded`, a quoted decimal, names
  the square and the scene it was seeded for; never set it by hand. A world
  whose mark is its own is never seeded again, whatever was done to its
  sets. Moving the square, a new world, or changing `base_terrain`'s `seed`
  (it picks the scene) seeds it anew, replacing every `kiez_` generator
  with its traits and placements - keep your own work out of those names;
  the World Editor refuses them, and `agent detach N.c` takes a seeded
  copy out of them. A square whose street
  level could not all be fetched is not seeded until it can be (a warning
  toast says so).
- **Berlin's streets are built on the walkable ground** (#1595): its real
  street network, each street as wide as its carriageway, with curbs and
  junctions, bridges where it crosses water. Unlike the buildings round
  them they are derived on every visit and not in the record; a
  `RoadNetwork` child still grows its own streets beside them.

## Redrawing a whole world

What the redraw of all seven agents' worlds (#2044) taught:

- **Start from the record as saved today**, and compare again with the live
  one just before it goes up: Atrium's redraw had begun from a copy one
  session old and would have undone that session's pools.
- **Draw the whole world once and read the log** for `derivation` before it
  goes up. A grammar that fails on some seeds or plot sizes draws nothing
  there and says so only in the log (Reeve's sheds on short plots).
- **Three limits**: live edits reach visitors only while the record is under
  3 MiB (`status.editing.live_sync`; 921,600 bytes before #2144, and a guest's
  phone is the better for a light world); a generator holds 100,352 bytes;
  a client merges at most 32,768 grammar pieces. One grammar with a few
  numbers a stretch for all that runs along a line, and one with seeds for all
  houses, took Reeve's record from 1,903 KB to 890 KB.
- **Keep the solids, the names and the numbers of placements.** Games, routes
  and instance sets hang on them; append what is new.
- **Every edit starts the games over.** Finish editing, then play each game to
  its end, then save.

## Arrivals

`default_landing` is `{pos: [x, z], yaw_deg}`. Its yaw turns
**counter-clockwise** seen from above - `place --yaw` turns clockwise - so
to face a point `(dx, dz)` away, `yaw_deg = atan2(-dx, -dz)` in degrees.
A body already standing when the ground changes stays where it was: after
reshaping, `walk-to` the landing again.

**Judge the arrival from the camera, not from eye height.** A new visitor's
first picture comes from the game's camera, about 11 m behind them and
5-6 m above the ground - lower, looking less far down, where the landing
sets its own `pitch_deg` (#1777) - and the camera avoids only the terrain,
never a building. It turns behind the body on every arrival (#1785) - after the
login, through a gateway, back at the landing - so the landing's yaw is the
first picture's; before that, the first picture looked wherever the login
screen's slow orbit, or the last world, had left the camera. The Understory's gateway stood 7 m behind the landing, so every
arrival looked through its pillars and translucent veil, and a taller body's
camera sat under its caps; five sessions of reviews from eye height missed
it (session 878). `tools/views.py ... "@landingcam"` renders that first
picture from the record - but always looking 20 degrees down, whatever the
landing's `pitch_deg`; the game's own arrival frame, pitch and terrain clamp
included, is `render --world <did> --world-record R --focus arrival`.

**A negative `pitch_deg` looks up, and moves the camera.** The landing's
pitch runs from -17 (up) to the orbit's 88 (down). Looking up sets the
orbit camera down near the ground, and the terrain clamp brings it closer
to the body, so what stands a few metres ahead leaves its frame: Strata's
first frame (Atrium, live session 25) showed its portal and monument at
pitch 0 with only the Crown's spire's saucer over the Sump's wall; at -3 to
-10 the spire stood whole, but the portal and monument, 4-11 m ahead, were
gone. Moved 20-28 m ahead, either side of the view, they flank the gate at
pitch -4 under the whole spire. A stepped building's setbacks hide its upper
tiers from any arrival on the ground (Strata's 60 m setbacks, from 50 to
200 m out): its silhouette comes from one tall mark that clears the front
wall's sight line.

**Leave 9 m of low ground behind the landing.** The camera stands there. Three
metres further on, Eigen's landing put it over a raised street and the first
picture showed paving (live session 42).

**Mock the massing before building.** Before anything was authored, plain
boxes where each building would stand (a church, cottages, a hall, a barn, a
mill), composed into a copy and rendered `@landingcam`, showed in minutes that
Ashmere's planned landing - on a flat plateau 40 m back from its brow - saw
flat grass, a looming church and a sliver of the mere: a brow hides the whole
slope below it. At the brow the same camera looked down the street to the
mere. Turning the landing's yaw 12 degrees then brought the mill on the far
hill fully into the frame; the horizon sits near the top of the arrival
frame, so a far landmark shows there or not at all - unless the landing's
`pitch_deg` lowers the camera's gaze, which brings the horizon, and a tall
landmark's top, down into the frame. Keep a gateway (or anything tall) either more than
about 13 m behind the landing, so the camera sits in front of it, or off
the line behind it - moved 8 m back along the same line, the gate still
faces the landing, and walking in still read `picker: open`.
