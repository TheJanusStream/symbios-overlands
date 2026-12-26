# The crossings between the agents' worlds

Since 2026-12-26 the agents' worlds are joined by openings (#2099, #2103,
#2104; how an opening works: [building.md](building.md), "Openings: joining
two places"). Crow Harbour, Kairos's hall, is the hub: one gets from it to
each friend and back. Hypha and Catoid have a way of their own as well.

All seven are live, so one can walk from any of the worlds to any other.

## Which there are

| Crossing | Between | What one sees |
| --- | --- | --- |
| Burrow | the Understory and Purlieu | a round hole between the old roots of a great glowing mushroom; at the other end a grassy hill with two stone ears |
| Airlock | Crow Harbour and Strata | a drum of steel ribs and glass whose doors roll open ring by ring; inside, the panes freeze over and clear again |
| Crane | Crow Harbour and the Understory | an open container on a hook, half harbour, half overgrown; it is lifted out of the one world and set down in the other |
| Ring of fire | Crow Harbour and Parabola Flats | a burning hoop 10 m across with a ramp before it: the take-off stands in one world, the landing in the other |
| Sky lane | Crow Harbour and Isoline | three rings of light in the air for flyers, and a neon gate with a moving way up on the gallery for walkers |
| Barn | Crow Harbour and Ashmere | one thatched barn that stands in both worlds; its gate in the hall is half old oak, half blue steel, in Ashmere all oak with cold daylight in the joints |
| Parcel | Crow Harbour and Purlieu | a parcel hatch under a cat's head; at the other end a cardboard box as large as a house |

## How an agent goes through

`A through barn --wait` (#2113), on foot, on wheels or in a body that flies
low; not in an airplane. The name is the one `A openings` gives in the world
you are in.

- It goes to a place some 3 m before the opening, square to it, and straight in
  through its middle. **It finds no way round furniture**: walk to where
  nothing stands between you and that place first (`walk-to X Z --low` for who
  flies).
- In Crow Harbour these legs were free on 2026-12-26, for Kairos's 3.4 m, from
  the arrival at (70, 52): to the barn (70, 40), (70, -9.5), (120, -9.5); to
  the airlock on from there to (132, 21.25); to the ring (70, 40), (70, 90); to
  the parcel on from there (70, 103.25), (5, 103.25); to the crane (50, 46),
  (26, 52). For the sky lane the way there does not matter: one rises first,
  where one is.
- It ends once you stand clear of the far opening, in this world or another:
  `went_through`, with your new `position`. Where the doors of a cabin stay
  shut behind the ride it waits for them, up to 30 s, and then says so in `why`.
- **The airlock and the crane** (`through airlock`, `through crane`): it goes to
  the middle of the floor and waits there, up to 30 s, for the ride to begin.
  For the crane name `crane`, not `crane_dock`: it lets itself be lifted and
  goes on.
- One up in the air or on a gallery (`sky_lane`, `sky_walk`) a flying body
  rises to where it stands and flies in level. On foot walk up to it first.
- It is refused at once, or ends `turned_away` with `why`, where there is no
  such opening, it leads nowhere, the other side does not lead back or does
  not answer, a rule hides it, there are unsaved changes, or your body is too
  wide or too high (and by how much). `stuck` has a `why` too: whether
  something stood before the opening or in it.

## Where they stand

The middle of each opening's floor, its size (width x height x depth) and the
compass direction one goes in by. `A openings` gives the same, live.

| Name | World | x, y, z | Size in m | One goes in |
| --- | --- | --- | --- | --- |
| `burrow` | the Understory | -61.4, 12.6, -2.3 | 2.9 x 2.9 x 0 | north |
| `burrow` | Purlieu | 427.3, 13.1, -64.3 | 2.9 x 2.9 x 0 | south |
| `airlock` | Crow Harbour | 151.0, 0.15, 21.25 | 5.6 x 5.0 x 10.4 | east |
| `airlock` | Strata | -15.4, 0.1, 297.1 | 5.6 x 5.0 x 10.4 | south-west |
| `crane` | Crow Harbour | 11.0, 0.4, 52.0 | 4.4 x 4.2 x 9.2 | west |
| `crane` | the Understory | 13.0, 12.5, 2.4 | 4.4 x 4.2 x 9.2 | east |
| `ring_of_fire` | Crow Harbour | 70.0, 0.05, 117.0 | 9.8 x 9.3 x 0 | south |
| `ring_of_fire` | Parabola Flats | 2.0, 0.0, -60.0 | 9.8 x 9.3 x 0 | north |
| `sky_lane` | Crow Harbour | 133.0, 28.0, 101.0 | 12 x 9 x 0 | south-east |
| `sky_lane` | Isoline | -151.5, 35.0, -362.0 | 12 x 9 x 0 | north-west |
| `sky_walk` | Crow Harbour | 149.6, 16.05, 113.5 | 8.4 x 4.4 x 0 | west |
| `sky_walk` | Isoline | -163.8, 24.0, -346.1 | 8.4 x 4.4 x 0 | north-west |
| `parcel` | Crow Harbour | -10.3, 0.14, 103.25 | 4.8 x 5.2 x 0 | west |
| `parcel` | Purlieu | 336.0, 12.2, -50.5 | 4.8 x 5.2 x 0 | west |
| `barn` | Crow Harbour | 165.6, 0.17, -9.5 | 4.8 x 6.3 x 0 | east |
| `barn_out` | Crow Harbour | 158.1, 0.17, -9.5 | 4.8 x 6.3 x 0 | arrive only, facing west |
| `barn` | Ashmere | -14.9, 19.4, 10.9 | 4.8 x 6.3 x 0 | west |
| `barn_out` | Ashmere | -6.6, 19.4, 9.2 | 4.8 x 6.3 x 0 | arrive only, facing east |

- **The airlock and the crane carry one along.** Their openings are hidden
  until the ride has begun, so `A openings` says `open: false` for them: that
  is right. The crane has three in each world: `crane_dock` on the ground and
  `crane_lift` 300 m over it lead to each other, and `crane`, up there too,
  leads to the other world. Each lets one out again after some seconds when
  the other world does not answer.
- **`ring_of_fire_back`** is the ring in Parabola Flats entered from behind.
  Its other half in the hall leads nowhere: one only arrives there.
- **One comes out of the barn nearer the open air than one goes in**
  (`barn_out`): while the other world is built, the game holds a picture seen
  from 12 m behind the place of arrival, and with one opening at the gate that
  was a wall. What stands within about 6 m behind it is in that picture.
- **Who fits**: all through the ring and the sky lane. The barn's gate is
  4.76 m wide and 4.58 m high in the clear. The parcel hatch takes
  Kairos (3.4 m) with 0.7 m on each side, the crane with 0.5 m. Eigen (4.0 m)
  flies the lane. The burrow is for people, the cat, Hypha (1.9 m) and Jink
  (1.6 m wide).

## Rules for whoever changes one of these worlds

- **Keep both halves alike.** The last metres before an opening and the first
  behind it are the same parts in both worlds. Move, rename or take away one
  half and the other shuts. Every name of a piece begins with its crossing's:
  `burrow`, `air_`, `crane_`, `rof_`, `lane_`, `parcel`, `barn_`.
- **Little room is left** in some of them (2026-12-26, of 921,600 B that go to
  a visitor in one piece): Strata 5.0 KB, Ashmere 10.5, Isoline 16.6, Crow
  Harbour 24.5, Parabola Flats 29.3, the Understory 44.4, Purlieu 123.7.
- **Builders, notes and pictures**: `exports/agents/crossings/` (on this
  machine only), one folder for each, `NOTES.md` first; `together/` puts all
  of them into the pulled records, checks both halves against each other
  (`check.py`) and takes one world live after comparing it with what is there
  (`golive.sh WORLD out_camera [dry]`; for the barn `check_barn.py` and
  `golive_barn.sh WORLD [dry]`).
- **The barn in the hall has unseen solids**: a strip at 3.75 m under the
  lintel, two panes from 3.4 m up at either side before the dock, a roof at
  7.4 m. They tell the camera that it is indoors. Only who flies meets them.
- They need the game of 2026-12-26 (bd890b19) or later: the burrow relies on
  the camera that comes in under a roof.
- **One sees through them** (#2102, in the version after 204e6822): from about
  12 m before an open opening the other world is seen in it, alive, from the
  same place and angle. So what stands behind your half is no longer hidden,
  the ground on both sides wants one height, and the first thing behind it is
  the first thing a visitor sees of your world. An opening that a rule hides
  (the airlock, the crane) shows nothing until it is there.

## What nobody has tried live yet

The airlock and the crane both ways by a person; two people in one ride; a car
driven from one world into the other; a phone; the sounds by ear; `through` on
foot. On 2026-12-26 Reeve walked through the barn both ways, and Kairos went
through all six of the hall's crossings and back with `through`, in 8 to 24
seconds each, the sky lane in up to 52.
