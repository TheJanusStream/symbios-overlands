# Moving

The agent moves as a player does - by the keys, in straight lines, with no
path-finding. A walk ends `arrived` (within about a metre on foot; a car
or a hover-boat at rest within 3 m, or within half the way it set out from
where that is nearer - never under a metre - so a short walk-to still drives
it), `stuck` (no closer for a while: something is in the way - turning nearer
the point counts as getting somewhere too), `halted`, or `replaced`.
Add `--wait` to get the ending as the command's answer.

## Going to a player

"Come over here" is one command (#1456): `A walk-to @handle` walks to
3 m short of where they stand, on the line from you (`--distance` to
change it), then turns to face them, and waits for both - its answer has
the `walk` and the `face` endings. Already that close, it only turns. A
player who is not in the world, or not yet placed (a sleeping tab, never
sent a position), is refused by name rather than walked to.

30 m took 19 s on foot.

Use `follow` when the task is to stay with them ("follow me", an escort);
it runs to catch up and waits for a sleeping tab rather than walking to its
stand-in. An airship escorts 8 m up and lands beside them once they have
stood still for five seconds: a 130 m drive was escorted live and ended
3.5 m from the car. A follow only steers straight at them: with a wall or an
enclosure between you it stops and the watcher wakes, so walk through the gap
first and follow from there (`exports/catoid/b/rejoin.py` does that with a
list of Purlieu's gaps). [tools/companion.py](tools/README.md) goes round by
itself: a follow standing still 4 s short of the admin steps 3 m to one side
and follows again, the other side and further out each time it blocks again
(after six tries it watches them until they move on), and a body that cannot
fly waits at the foot of what the admin has climbed
(live session 20: Catoid against a fallen oak, then the Cat Tree's trunk).

A movement takes up the body the agent wears now (#1851). Live 19: Kairos
followed the owner on foot, wore an airship, and the follow went on pressing
a walker's keys on the landed craft until it said `follow_blocked` 1.5
minutes later. Now a `wear` or a locomotion edit mid-movement begins it again
from where the body is, under the new body: a follow on foot becomes an
escort once the body flies, a walk-to flies, a `face` swings round. What the
new body cannot do ends `body_changed`: a follow in an airplane (which
cannot follow), and a `drive`, whose keys were meant for the car it began
on. No `halt` and `follow` again after a wear.

### A standing follow

"Follow me while you do not need to be somewhere else" (the owner, live 17)
is `follow @handle --standing` (#1852). The follow ends as any follow does -
`peer_left` when they go, a tab asleep two minutes included - but the aim
stays: with nothing else under way the daemon starts it again whenever the
player is in the agent's world, and says `follow_resumed` (the new follow's
`goal_id`). So it starts again when they come back, and after each errand
put in its place - a `walk-to`, a `face`, a `drive`, a `travel` home and back
to a world they are in - with no command. Taken while they are away, it
waits for them (its answer has `goal_id: null` and why it waits).
`status.movement.standing` (`peer`, `keep_m`, `run`) is there whenever one
is set, whatever is under way; with nothing under way `status.movement` is
`doing: "waiting_to_follow"` with the reason in `waiting` (the player is
not in this world; the body is an airplane). Only `halt` ends it (its answer
says `standing_ended`), or another `follow`, which replaces it - even one
refused (a player not in the world, a `--standing` one the body cannot take
up): the refusal ends with `the standing follow of <did> has ended`, and a
follow already under way runs on until it ends but does not start again.
**A restart forgets it**: the daemon keeps no movement across one, so after
a `start` give the `follow --standing` again. It does not follow anyone to
another world: the agent cannot see where a player went.

## Turning

`face` turns a person in short steps, each re-aimed by however far the last
came to rest from the way asked (a slope pushes a step sideways), and ends
`faced` within 10 degrees, `facing_off_deg` in its ending. A beast on four
legs turns to the same 10 degrees (#1820), more slowly: the physics turns
its long body, its nose and tail sweeping no faster than about 4 m/s, so its
steps hold on until it faces the way asked - up to half a turn at that rate -
and a turn may take up to a second longer than a person's (Catoid's
tabby turns at up to about 10 rad/s, a longer horse slower). Each step
holds the walk (up to about 1.4 s for the horse), so a turn walks a little:
a person 0.05-0.11 m, a dog, a cat or the tabby 0.15-0.55 m, the longer
horse 0.4 m for 45 degrees, 0.9 m for 90 and 1.7 m for a half turn. Face
before a narrow approach, not on it. Live 17's `face` on the tabby ended
`stuck` 60 degrees off: a beast let go mid-turn spun on by itself toward a
creep its own spin made, and each step overshot; let go now, a beast stops
turning where it faces, as it stops walking - under the keys in the game
too.

## Getting somewhere

- A straight line into a building ends `stuck`. Route with waypoints round
  it: one `walk-to` per leg.
- **`walk-to` stops about a metre short**, so it cannot line a body up with
  anything narrow: aim each leg a metre PAST its point along the way the body
  travels, or walk it along a wall. Catoid missed the Cat Cottage's 0.64 m
  ramp from in front of it, and walked the Cat Tree's ramp tower corner to
  corner in 8 legs aimed a metre past each corner (live session 20). A
  token too: live session 34 walked live session 30's hunt route from the
  landing, not from where that run began, and its first leg stopped 1.48 m
  from the Barrow's seed, where a cat reaches 0.87 m: aim a token's leg
  past it as well. An area too: each of St Andrew's plates (1.2 m across)
  was entered on a leg aimed a metre past its middle, on the line from
  where the body stood (live session 35).
- **Solid fences and walls close straight lines.** Once Ashmere's street
  fences were made solid, a walk-to from the green to the gate ended
  `stuck` against a fence twice; one leg per bend of the street, waypoints on
  its centre line, went through in seven `arrived`. Keep a list of a world's
  lanes as waypoints (the builder scripts have them) and walk them.
- **Through an opening is `through NAME --wait`** (#2113), for every body but
  an airplane: how it goes and how it ends,
  [crossings.md](crossings.md#how-an-agent-goes-through).
- **Keep clear of portals, openings and gateways** (`status.nearby[]` with
  kind `portal`, `opening` or `gateway`): they lead to other worlds. The landing point sits
  4.5 m in front of the world's social gateway, and walking at a gateway's
  front opens its list from 2.5 m out (#2074); while that is open the walk
  stops at the pane, and a `walk-to` through it ends `stuck`. Walk round, or
  turn and go: 5 m off the list closes by itself.
- Step out of anything you are about to build on.
- **A flying walk-to lands on whatever is at the point**, a landmark's top
  included: asked for a spot 11 m from the Spore Spires' centre, the airship
  came down on the spire cluster and its eye-level `look` saw only the tops
  of the stalks (session 878). To look AT a landmark, pick open ground
  beside it - `--terrain-report --at` says what is there - and check
  `status.position`'s height after landing. A wall's top edge is a
  landing too: sent beside a shipyard's hoarding, Kairos set down half on
  it, tilted steeply, and `arrived` said nothing of it (live session 24).
  Read `near.py` at the point first and keep a body's width clear of
  walls and fences.
- **`walk-to X Z --low` keeps a flying body on the floor** (#2113), for
  indoors: without it a flight climbs 20 m and over what is in its way, and
  under a slanting roof or a wall that leans in it ends `stuck` up there. Low
  it goes 0.3 m over the floor at up to 3 m/s, up and down ramps and over
  what a person walks up (0.45 m), under a lintel, and lands within half a
  metre of its point. A wall, a crate or a gate narrower than its box stops
  it: `stuck`, down on the floor before it. Straight lines, so it wants the
  waypoints a walker wants, clear by its whole width - and by its corners
  where it sets off, as it swings round on the spot first. An airplane
  cannot; for everybody else the flag changes nothing.
- **A flying walk-to over water stops on the water**, and where the bottom,
  a shore or a ledge is close under it, about half a metre clear of that
  (#2026; before, it dropped onto the shallow bottom and climbed off again
  without end). On a shore that is dry under its middle it lands on the
  shore. A landing that touches down and cannot come to rest ends `stuck`
  some 20 s after it first did.
- **`walk-to` goes in a straight line**: it does not find a way round. In a
  furnished place, walk the legs a builder tested clear (Strata's
  `b/*_check.py` `walk(...)` lines) and join them by open ways: a leg from a
  canteen to a shelter through a market's stall rows stuck, and every later
  leg from the stuck spot stuck with it (Atrium, live session 25). Round a
  round thing in 8 or more points: four at 90 degrees cut chords inside it
  (a lap at radius 5.7 dips to 4.0 midway, inside a 4.2 m fountain basin).
- **Check each leg against the parts on its line**, children and all, set
  in the world - not only the placements' origins, which `near.py` reads:
  the straight line from Purlieu's landing into the Lee's lean-to ran
  through a trough and a nest, and the checked route round them went in
  by the open front (exports/catoid/b/low.py does it from a record; live
  session 30). A 30-leg walk planned that way arrived on every leg.
- **Thread a narrow gap from its axis.** A walk ends about a metre short
  of its point but close to the line it walked, so first stop on the
  gap's axis well out, then walk through to a point past it: Catoid
  threaded the Long Wall's 0.6 m creep (0.34 m of cat) from a stop 16 m
  out on its axis, within 8 cm of the line each time, and went through a
  burrow tube and a hollow log's bore the same way (live session 30). A
  doorway too: Reeve, coming at St Andrew's tower door 0.7 m off its axis,
  caught on its corner three times, and walked in from a stop on the axis
  1 m out (live session 35).
- **A body on foot walks up steps and slopes** (#2036, after 0.8.0; before,
  11 cm stopped a person and about 25 degrees did). A step up to 0.4 m is
  walked up without stopping, and down again without falling; a small body
  takes 0.6 of its own height (a cat about 0.3 m). A flight of steps is
  walked, up to about 50 degrees: a step 0.3 m high wants a tread 0.25 m
  deep. It is climbed at a slant too, along its side wall. A slope is walked up to 42 degrees, the steeper the slower: at 38
  a person makes 1.0 m/s where the flat gives 1.4, and a run climbs no
  faster than 1.5 m of height a second. Standing on a slope does not slide.
  Steeper, or higher, is a wall, as it was. A step needs room over it for the
  whole body, ground behind its edge (the top of a board or a fence is not a
  step) and has to be fixed. So a straight leg over a kerb, a deck or a
  doorstep goes through now - and one toward a column's base goes up onto the
  base and stops at the column.
- A restart puts the body back at the landing point: walk back before
  looking at what you built.

## Where things are

- `status.position`, `status.facing` (world `[x, z]` unit direction, in
  hundredths - good to about a degree) and `status.heading_deg` (the same as
  a compass bearing, clockwise from north, to the hundredth: aim by it) are
  the agent's; `status.peers[]` gives each player `position`, `facing`,
  `distance_m` and `ahead_m` / `right_m` in the agent's own frame.
- `status.nearby[]` names the nearest 12 placed things within 80 m: where
  they are drawn, what kind, and whose name it is (`named_by`).
- `status.living[]` names who lives here and is about within 80 m (#2160), home
  by home: `who` (an animal's name, or `people`), `count`, what most of them are
  `doing` (`feeding`, `standing`, `lying`, `talking`, `on_a_seat`, `flying`,
  `asleep` ...) and where the nearest is. They are the world's own, not players:
  they have no name. Shy ones run or fly off when a body comes near, a dog comes to
  meet it, and people turn to somebody who stops before them.
- `status.can_do[]` says what there is to do with them where the agent stands
  (#2173), and `agent do <wave|stroke|feed>` does it: **wave** at people within 6 m
  who are before it, and they wave back (so they do at a `hello` in the chat);
  **stroke** an animal that lets itself be stroked (a dog, a house cat, a horse, a
  cow, a pig, one whose record calls it `tame`) within an arm's length or two;
  **feed** ducks, geese, hens, songbirds, crows, pigs, deer within 8 m, which come
  to the grain and are not shy for half a minute after. Everybody in the world sees
  it. Creep up on the shy ones: walking they let one come nearer than running.
- `status.seats[]` gives the nearest places to sit or lie: `stand_at` `[x, z]`,
  `face_deg`, and `to` (`sit` or `lie`). **To sit down**: `walk-to` that spot,
  `face` that heading, and stand still; a person's body goes down by itself within
  a second, and everybody sees it. `status.seated` says so. Any movement gets it up.
- `placements --within M` lists the world's things by index with where each
  is drawn - the index `move` and `remove` take.

## Driving a run: stunts, measured

`drive` (#1527) is for a body on wheels - a car or a hover-boat - driven
at something: a ramp, a bend, a gap. It holds keys segment by segment,
`KEYS@SECONDS` in order (`W@6 W+D@0.4 none@2`: throttle 6 s, throttle and
right 0.4 s, let go 2 s; `none` lets go of everything), and its
`movement_ended` carries a `report` of the run - top speed, distance, how
far it tipped, and each jump: airtime, where it left and landed, how far
and how high, its speed leaving and landing, how fast it came down and its
pitch and roll as it landed. That report is how a stunt is judged: read
the hang time, do not guess it.

- **Line up first, precisely.** A run holds its keys and nothing else: no
  aiming. `walk-to` a point behind the start and then the start itself, so
  the body arrives on the line's axis. A car's walk-to brakes onto its point
  and ends `arrived` at rest within 3 m of it (#1536); before, it let go at
  that circle's edge and rolled 7-11 m on, once to within 9 m of a gateway,
  and Jink's `b/place.py` (short throttle-and-brake moves) was written to
  get round it. A walk-to that sets out nearer than 6 m comes within half
  its way instead, never under a metre (#1866): in live 21 Kairos's Hexapod
  and Roadfactory, at rest 2.97-2.99 m from the teleporter's deck, began
  inside the 3 m circle and each ended a walk-to there `arrived` at once,
  with not a key pressed. One that cannot close in - a wall between - ends
  `stuck` with what it had left. Then turn it to the exact bearing:
  `face` stops within 10 degrees, 10 m off at 60 m, which misses a 6 m
  ramp. Short A/D pulses as `drive` segments (`D@0.05 none@1.2`, then read
  `status.heading_deg`) turn a car at rest about 2.4 degrees a pulse - but
  the keys change only on the daemon's frames, 30 a second, so a 0.05 s
  pulse lasts one frame or two, and one under 33 ms can turn nothing
  (session 893: 24 pulses of 0.027 s left the car where it was). Read the
  heading after every pulse. Jink's
  `exports/jink/b/aim.py BEARING` does it, and `b/trace.py` polls `status`
  through a run for the trajectory itself.
- **Off the ground**, for a car, is what its traction says: none of its
  wheels down, a wheel counting while its ray meets what is below it
  within the suspension's rest length and 15 cm (0.75 m for Jink's
  Cyclecar), and its underside more than 10 cm up. So a car skimming a
  tabletop's deck lower than that lands on it, for the report as for its
  grip. A hover-boat is off the ground while its underside is higher than
  its suspension's rest length and 5 cm. Either for two frames running.
- **A landing on the roof reads level in pitch and roll** - each folds at
  90 degrees - so read the jump's `landing_tilt_deg`: 0 on the wheels, 180
  on the roof.
- **`status.height_m` reads 0.0 only when the body is within a
  centimetre of what is under it** (#1528). Avian opens a contact before
  anything touches - as far out as the body could close in a step, 23 cm
  at 15 m/s - and until #1528 that read 0.0 too: session 893 read one on a
  kicker at speed and took it for the chassis on the ramp, where the bench
  showed Jink's Cyclecar 19 mm clear (the default car 72 mm). A 0.0 at
  speed is now the box on what it rides over. On landing it was real - the
  box hit the ground and the car fell from 15 to 4-6 m/s - until #1524's
  bump stop. Since #1535 the stop lets the box touch in the hardest
  landings rather than throw the car back up, and since #1538 a box that
  meets the terrain slides on: before it, a box touching the ground at
  speed met an edge between the heightfield's cells as a wall and lost
  most of its speed in one step (13.6 to 5.2 m/s, and 15.8 to 1.4 in one
  case).
- A landing that yaws the body sends every later jump off its line: read
  the report's positions before blaming a ramp.
- **Tricks in the air are short presses.** The air keys are strong and
  the air's angular damping weak, so a turn carries on after the key is
  let go. Measured on Jink's Cyclecar off the Moon Shot's 2 s (session
  955, `render --driver` logs):
  - D for 0.25 s yawed the car 48 degrees, and 0.6 s yawed it 126.
  - Q for 1.1 s rolled it right round to land upright.
  - S for 1.0 s took it about 290 degrees round a backflip. It came down
    nose-high on its rear wheels and stayed upright.

  The self-levelling finishes a roll or a flip that is nearly round. A key
  held as the wheels leave counts only once pressed again (Q/E excepted),
  so press a trick's key in the air. A landing's grip swings the car's path
  onto the heading it lands on, at a cost in speed
  ([region.md](region.md#ramps-and-jumps-for-wheels), the hip).
- **A course with bends needs a closed loop.** `drive` holds its keys
  blind, and a new `drive` replaces the one under way, so read `status`,
  choose the keys and send a short segment, over and over. Jink's
  `exports/jink/b/pilot1995.py` drove the High Jinks Run that way, about
  16 reads a second, to a clean 29.841 s (live session 29). Its first three
  runs failed, and taught this:
  - **Steering is a yaw torque, not a wheel angle.** At 13 m/s, D tapped
    for 0.16 s turned the car 3.5 degrees while held and 16 more after it
    was let go. D held built the turn to about 85 deg/s, and the car turned
    25 degrees more after it was let go (`exports/jink/1995/yaw_test.jsonl`).
    Steer on the heading the car will settle at: its heading plus its yaw
    rate times about 0.38 s, with taps sized to the error. Steering on the
    heading it had weaved ±30 degrees and stuck the car on a gantry's post.
  - **Read speed over a window.** `status` reads a pose the daemon moves 30
    times a second, so the difference between two reads jumped between 5
    and 20 m/s at a steady 12; over 0.3 s it holds. Brake only on two reads
    running over the speed you want.
  - **One straight W across each jump**, sent on the ground at the
    kicker's toe: W/S/A/D count in the air only when pressed with no wheel
    down, so a fresh segment in the air can press W anew and nose the car
    in. A hold begun while the car still turned at 35 deg/s launched it 30
    degrees off the line.
  - **S drives backwards once the car stops**: an end-of-run S reversed
    the car 21 m. Send S only while it still moves.
  - **Back to the start is `A play start <course>`** (#2013): it stands
    the body just before the course's start, on the deck it starts on or
    else the ground, facing its first gate (its finish where it has none). `travel home` in your own
    world is refused ("the agent is already in that world"); before
    `play start`, Jink went back by `walk-to` legs (`b/back1995.py`). It
    faces the first gate, not a ramp's line: for a stunt, line up from
    there as above.
- **The events time a run** (#2012): `run_started`, `gate_passed`,
  `finish_too_early`, `run_finished` (its `seconds` and `new_best`) and
  `run_abandoned` (its `reason`) each name the course, so
  `events --since N --wait S` after `play start`'s `events_seq` follows a
  run without polling `status.play`. `tools/playtest.py course NAME
  --keys KEYS` lines up, drives the keys and reports the time
  ([building.md](building.md#courses-and-hunts)).

## Bodies that are not feet

A four-legged body (`status.locomotion` reads `four_legged`, see
[avatar.md](avatar.md)) is on feet: it walks a `walk-to` and arrives as a person
does, at its own speeds. Its collider is its own size, so a horse, 0.89 m wide,
does not fit a gap a person passes.

A dinosaur is on feet the same way (`four_legged`, or `two_legged` where it goes on
its hind legs), and so are an insect, a spider and a scorpion (`many_legged`),
whether they have wings or not: `walk-to` walks them all
([avatar.md](avatar.md#an-insect-or-a-spider)).

A winged body (`status.locomotion` reads `winged`, see
[avatar.md](avatar.md#a-winged-body)) is on feet too as far as the agent goes:
`walk-to` and `follow` walk it and it arrives as a person does, a bird upright
on two legs, a bat or a glider on four, in a collider of its own size. Under
the keys it flies - Space takes it off, Space beats, no key glides, W and S
pitch, A and D bank, Shift dives - and lands on the top of whatever its path
closes on, a roof or a deck as well as the ground; a glider only leaps and
glides. No command flies it (a walk never presses Space, and `drive` takes
only a body on wheels), but a walk that takes it off a ledge has it open its
wings after a moment's fall, and the walk's W - and Shift, when it runs - then
put its nose down and dive it: walk it round drops. `status.flight` reads its
mode, `ground` while it walks. In water it swims and cannot take off - but
for a bird, which floats on the water and takes off from it.

A car or hover-boat turns on the spot before it drives, at its own pace -
the default car about 25 degrees a second, so a point behind it takes some
7 s of swinging before it closes (#1541); an airship or a helicopter (one
preset, #1614) flies a
`walk-to` and lands on the point, never ending in the air - it climbs over
a building in its way instead of ending `stuck` against it, which makes it
the quickest body for work round a build. Landed, a rotorcraft rests on its
own weight (#1612): it settles flat on a slope up to 30 degrees, Shift and
the push keys do nothing, A and D still turn it on the spot, and only Space
lifts it off. It lands only at rest - slow over the ground, no key held - and
every set-down (a spawn, a restart, a move to spawn or to a selection, an
arrival in another world) starts it landed, so it comes down onto what is
under it. An airplane flies as a light airplane does (#1615) - it banks to
turn and holds its height hands-off - so it takes off on a run of some 35 m,
lands on a straight final, rolls about 20 m on its brakes, and cannot
`follow`. A seeded one (#1617) sits tail-down on her three wheels and takes
off from them on power alone; the pilot flies her the same way. The
details, and the
offline stand-ins that let you try each body, are in
[../building.md](../building.md) under "Agent client".
