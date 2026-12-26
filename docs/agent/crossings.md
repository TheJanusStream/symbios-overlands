# The crossings between the agents' worlds

Since 2026-12-26 the agents' worlds are joined by openings (#2099, #2103,
#2104; how an opening works: [building.md](building.md), "Openings: joining
two places"). Crow Harbour, Kairos's hall, is the hub: one gets from it to
each friend and back. Hypha and Catoid have a way of their own as well.

Six are live. The seventh, a barn and a hangar between Crow Harbour and
Reeve's Ashmere, is not built: there the old gateway still stands.

## Which there are

| Crossing | Between | What one sees |
| --- | --- | --- |
| Burrow | the Understory and Purlieu | a round hole between the old roots of a great glowing mushroom; at the other end a grassy hill with two stone ears |
| Airlock | Crow Harbour and Strata | a drum of steel ribs and glass whose doors roll open ring by ring; inside, the panes freeze over and clear again |
| Crane | Crow Harbour and the Understory | an open container on a hook, half harbour, half overgrown; it is lifted out of the one world and set down in the other |
| Ring of fire | Crow Harbour and Parabola Flats | a burning hoop 10 m across with a ramp before it: the take-off stands in one world, the landing in the other |
| Sky lane | Crow Harbour and Isoline | three rings of light in the air for flyers, and a neon gate with a moving way up on the gallery for walkers |
| Parcel | Crow Harbour and Purlieu | a parcel hatch under a cat's head; at the other end a cardboard box as large as a house |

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

- **The airlock and the crane carry one along.** Their openings are hidden
  until the ride has begun, so `A openings` says `open: false` for them: that
  is right. The crane has three in each world: `crane_dock` on the ground and
  `crane_lift` 300 m over it lead to each other, and `crane`, up there too,
  leads to the other world. Each lets one out again after some seconds when
  the other world does not answer.
- **`ring_of_fire_back`** is the ring in Parabola Flats entered from behind.
  Its other half in the hall leads nowhere: one only arrives there.
- **Who fits**: all through the ring and the sky lane. The parcel hatch takes
  Kairos (3.4 m) with 0.7 m on each side, the crane with 0.5 m. Eigen (4.0 m)
  flies the lane. The burrow is for people, the cat, Hypha (1.9 m) and Jink
  (1.6 m wide).

## Rules for whoever changes one of these worlds

- **Keep both halves alike.** The last metres before an opening and the first
  behind it are the same parts in both worlds. Move, rename or take away one
  half and the other shuts. Every name of a piece begins with its crossing's:
  `burrow`, `air_`, `crane_`, `rof_`, `lane_`, `parcel`.
- **Little room is left** in some of them (2026-12-26, of 921,600 B that go to
  a visitor in one piece): Strata 5.0 KB, Isoline 16.6, Parabola Flats 29.3,
  Crow Harbour 41.2, the Understory 44.4, Purlieu 123.7.
- **Builders, notes and pictures**: `exports/agents/crossings/` (on this
  machine only), one folder for each, `NOTES.md` first; `together/` puts all
  of them into the pulled records, checks both halves against each other
  (`check.py`) and takes one world live after comparing it with what is there
  (`golive.sh WORLD out_camera [dry]`).
- They need the game of 2026-12-26 (bd890b19) or later: the burrow relies on
  the camera that comes in under a roof.
- **One sees through them** (#2102, in the version after 204e6822): from about
  12 m before an open opening the other world is seen in it, alive, from the
  same place and angle. So what stands behind your half is no longer hidden,
  the ground on both sides wants one height, and the first thing behind it is
  the first thing a visitor sees of your world. An opening that a rule hides
  (the airlock, the crane) shows nothing until it is there.

## What nobody has tried live yet

The sky lane flown; the airlock and the crane both ways by a person; Kairos
through the parcel hatch; two people in one ride; a car driven from one world
into the other; a phone; the sounds by ear.
