# L-system design playbook

How to take a species request ("we need a birch") to a high-quality grammar
quickly. The goal is never "draws a plant that looks good" - it is **simulates
the plant's morphogenesis well enough that the four mileage levers fall out for
free**:

| Lever | What varies | Mechanism |
|---|---|---|
| **Age** | one individual over time | iteration count |
| **Individual** | specimens of one species | RNG seed → stochastic rules |
| **Re-skin** | species/season/biome variants | materials + the finalization pass |
| **Simulation** | related species from one grammar | `#define` constants |

A grammar that models growth gets all four. A grammar that draws a silhouette
gets none - it looks identical at every age, every seed, and can only be
re-coloured.

Sources: Prusinkiewicz & Lindenmayer, *The Algorithmic Beauty of Plants*
([ABOP](https://algorithmicbotany.org/papers/abop/abop.pdf)); Prusinkiewicz,
Karwowski & Lane, *[The L+C modeling language](https://algorithmicbotany.org/papers/sigcourse.2003/4-1-L+C.pdf)*;
Kurth (1994) on interpretation rules.

---

## 1. Engine capabilities (symbios 1.5 + symbios-turtle-3d 0.5)

Turtle symbols: `F` draw · `f` move (no draw, **no tropism**) · `+`/`-` yaw ·
`&`/`^` pitch · `\`/`/` roll · `|` turn around · `$` roll-to-horizontal ·
`!` **set** width (absolute, not a multiplier) · `[`/`]` push/pop ·
`~(id,scale)` spawn prop · `,` set material · `'` set colour (**branch
geometry only** - see §8) · `;` set UV **V**-scale (U always wraps once around
the tube).

`~(id,scale)` deserves spelling out, because §8 leans on it and both arguments
mislead. `id` indexes the generator's `prop_mappings` table - *not* the material
slot `,` sets - and an unmapped id does not fail, it silently falls back to a
leaf. `scale` is a multiplier on the generator's `prop_scale` field, which is
`0.045` in most species, so `~(0,22)` is about one world unit, not twenty-two.

Grammar source is **line-oriented**: one `#define` / `#ignore` directive, one
`omega:` axiom, or one rule per line, with `//` line comments. A grammar with no
`omega:` line derives to nothing and is reported as "derivation produced an
empty state"; a bad directive is reported with its line number, while axiom and
rule errors carry only the parser's message - so keep one rule per line and the
offender is obvious. Source and finalization blocks are each truncated at 16 KiB
by the record sanitiser.

```
omega: !(0.14)A(0.85,0.09)
```

Rule syntax - `[label:] [prob :] [left <] pred [> right] [: cond] -> successor`:

```
a1: 0.45 : A(l,w) : l > 0.05 -> !(w)F(l)[&(52)B(l*0.55,w*0.6)]/(137.5)A(l*0.95,w*0.9)
```

Supported and verified: stochastic weights, **weights and guards on the same
rule**, parametric modules, context-sensitivity (`A < B > C`) with
`#ignore: + - /`, `: *` as an always-true guard (what every finalization rule in
this catalogue writes), `#define` constants (inlined at compile time - free),
and a separate **finalization ruleset**. The parser also accepts a per-rule
`{ ignore: + - / }` postfix that shadows the global list for that rule alone
(`{ ignore: }` means "ignore nothing here") - unused in this catalogue so far,
but there if a context-sensitive rule needs its own view.

**Not supported:** the ABOP cut symbol `%` (branch self-pruning - how ABOP does
petal fall, frond shedding, autumn leaf drop). If a species needs organ
abscission, that is an upstream feature request.

Four more facts that are easy to get wrong, all found the expensive way on
the civic planter and garden bed (#972):

- **A guard's `and` is a single `&`** - `V(n) : n > 2 & n < 8 -> …`. The
  same character is the pitch symbol in a successor; in a guard it is the
  logical operator.
- **`~(id, sx, sy, sz)` scales a prop per axis.** A `Leaf` card is 0.5 × 0.8
  and a `Twig` card 0.7 × 1.0 before scaling, so a round sprite (a flower)
  on a leaf card wants `sx = 1.6 · sy` or it comes out oval.
- **A card lies in the plane of the turtle's heading and its pitch axis**
  (local X). A pitch `&` swings the card out of the stem's plane - off an
  outward-pointing tip it lays the card tangent to a ball, face outward - and
  a yaw `+` keeps it in the stem's plane, which is how ivy leaves lie flat
  against a wall. A card left pointing along a tip is edge-on from exactly
  the direction that tip faces.
- **A card's base, not its centre, sits at the turtle.** To centre a flower
  head on its stem tip, step back half the card's height along the pitched
  heading first: `&(48)f(-h)~(0,…)`.

Five more, found growing the cherry and the plane (#1763, #1764):

- **The `;` V-scale follows each tube's girth.** U wraps once round every
  tube whatever its girth, so one `;` squashes a bark pattern across a
  trunk and stretches it along a twig. Setting `;(c/v)` in each internode
  (width goes with vigour) keeps it the same on every tube - the cherry's
  lenticels are horizontal dashes on the trunk and the twigs alike. Too high
  a V-scale turns fine detail into a rope-like herringbone.
- **A card draws its whole sprite atlas.** A `Flower` of `variant_rows` x
  `variant_cols` is that many flowers on one card - the cherry's 4 x 3 is a
  cluster of twelve; only particles pick a single cell. Cards draw at alpha
  mask 0.5, so a sparse atlas thins away at a distance: petals that overlap
  hold the crown together to 150 m, separate ones fade it to bare sticks.
- **A Leaf texture's lobes follow the midrib**, as `cos(v (2n+1) pi)` along
  it, not a palmate fan: `lobe_count` 1.5 on a `Twig` card reads as a
  plane's or a maple's three to five points. The `Broadleaf` texture is
  truly palmate but one leaf per card, and the `tint_*` helpers do not
  reach it.
- **A per-plant age counter needs a rewrite at every stage.** A module
  stops counting once no rule rewrites it, so an apex past its last fork
  keeps the age it had there unless a rule steps it on (the cherry's `ag`).
  Its use: a finalization card scale may be an expression of the marker's
  parameters against growth-block defines, `~(0,0.6*min(1,ka+kb*n))`, so a
  sapling wears small blossom rather than the adult's.
- **The seed is part of the budget.** One grammar's triangles vary by up
  to a fifth between seeds; the plane ships at seed 6, and seed 2 would
  cost 9,206 triangles for its 7,648. Re-measure when changing a seed.

Seven more, found drawing the shrubs, the palm, the willow, the linden and
their like anew (#2154, #2155):

- **Dress a mark inside brackets of its own.** `,(1)` in a finalization rule
  holds until the next `]`: left open, the leaves' material is also the
  material of the wood after them, and a stem painted as a leaf is cut away by
  its alpha mask. The old coneflower's leaves stood in the air for that
  reason. A roll or a `|` left open turns everything that follows the same way.
- **After `$` the pitch signs are turned over.** `$` lays the turtle level, and
  from there `^` pitches toward the ground and `&` away from it; on an upright
  stem `&` leans outward.
- **Two capitals in a row are one name.** `LV(n)` is a module called `LV`:
  write `L V(n)`.
- **Set the first width in the axiom.** `omega: !(0.5) F(0.2)`: a tube without
  it takes the record's `width`, a dark lump at a small plant's foot.
- **`f` is the cheap way to hang something.** It has no tropism and draws no
  tube, so a whip of nothing but cards, `^(a)f(0.5)L` with `a` falling by a
  share a step, hangs straight without bending the limbs it starts from.
- **Maths works in an argument**: `min`, `max`, `floor`, `sin`, `cos`.
- **Angles inside the textures are not all alike.** A Needle's `needle_angle`
  is in degrees, a Twig's `leaf_angle` in radians.

Six more, found growing the banana, the agave and the garden's plants again
(#2157, #2158):

- **A long bent leaf is a `Blade`.** `~(id, width, length, arch)` with the prop
  shape `Blade`: a mesh with a leaf's outline, folded along its midrib, in
  metres at a `prop_scale` of 1. It arches away from the stem after `&`;
  `arch` is a third of the length for a leaf that leans and as much as the
  length for one that hangs. Give it a plain colour, not a leaf texture. It is
  36 triangles; a client older than it draws a leaf card instead.
- **A stiff pointed leaf is a flattened `Cone`**, 14 triangles: the agave's
  blades are `~(id, 0.8, 2.6, 0.24)`. Its middle sits at the turtle, so step
  half its length out first.
- **A rule takes 128 successors at the most.** One more, and the whole
  finalization is refused with `TooLarge` in the log: the plant stands there
  without its leaves. Build a bunch, a mast or a coil out of several modules,
  or in the growth rules.
- **Finalization is one pass.** A rule there may not lean on another one: what
  it writes is drawn, not rewritten.
- **A strand's first point keeps the width and colour from before it.** Set
  both, then `f(0)`, then draw: `'(0.3,0.4,0.1)!(0.2)f(0)F(1)`. Without the
  `f(0)` its foot is white, or a funnel.
- **Let a third of a stand differ.** A mast, a lantern or a flower that a
  weighted rule grants to some seeds makes a stand of three individuals look
  like many. Count how many seeds get it before choosing the species' own.

### Two traps particular to this engine

- **`age` is per-rewrite, not per-plant.** We now advance the state clock once
  per derivation step (`lsystem.rs`), but `derive` re-stamps every rewritten
  module, so `age` counts steps since a module was *last rewritten*. It is
  useful only for dormant modules whose guard hasn't opened yet (bud break,
  flowering onset). **For whole-plant age, carry your own counter:**
  `A(l,w,n) -> ... A(l*r,w*wr,n+1)`.
- **`elasticity` is global to the generator.** There is no per-branch override,
  so you cannot make twigs droop while the trunk stays stiff by tuning it. See
  §4 - subdivide instead.

---

## 2. Node rewriting vs edge rewriting

**Node rewriting** replaces a non-drawn *marker* at a vertex (`A`, `S`, `D`)
which re-emits itself: `A(l,w) -> !(w)F(l)[...]A(l*r,w*wr)`. The marker **is the
meristem** - the biological growing tip. Growth is subapical (new material
appears only at tips), which is what real plants do.

**Edge rewriting** replaces a *drawn segment*, preserving its endpoints and
polarity: `F -> F[+F]F[-F]F`. Every existing segment re-subdivides each step, so
the whole structure refines at once. This violates subapical growth - ABOP
concedes it "produces an acceptable visual effect in a still picture" but it is
not development.

**Rule of thumb:** anything with a trunk and a crown (trees, palms, bamboo,
shrubs) → **node rewriting**. Ferns, fractal filler, moss, coral, lichen →
**edge rewriting** is acceptable and often more compact. Every tree in this
catalogue is node-rewriting; that is correct and should stay.

---

## 3. Growth: make iterations mean age

**This is the single highest-leverage technique.** ABOP §1.10.3 proves two
grammars give *identical geometry* but different developmental meaning:

```
# Fractal - a tip's final size is computed at birth. Looks the same at every n.
A(s) -> F(s)[+A(s/R)][-A(s/R)]

# Developmental - new segments are born at BASE size, and everything already
# placed keeps growing. Iteration count IS age.
A     -> F(1)[+A][-A]
F(l)  -> F(l*lr)          # retrospective elongation
!(w)  -> !(w*vr)          # retrospective thickening
```

Prefer the second ("retrospective growth"). Old wood ends up genuinely longer
and thicker than new wood, the base accumulates girth, and a sapling and a
mature specimen are *the same ruleset at different `n`*. The saguaro's arms
(`lsys_cactus`) go one simpler: an arm adds a length a step, so the lowest is
the oldest and the longest without anybody saying so.

The alternative (**prospective**) carries explicit state and is needed when
growth must saturate or be non-monotonic:

```
d1: D(l,n) -> !(0.02)F(l)D(l + k*(lmax-l), n+1)     # sigmoid approach to lmax
```

Geometric length decay `l*r^n` totals `l0/(1-r)` - use that to bound a crown.

**Taper within one internode** isn't expressible via `!()` alone (one radius per
node). Emit sub-segments: `F(l/3)!(w*0.93)F(l/3)!(w*0.86)F(l/3)`. The same trick
in reverse - width *pulses* - gives bamboo its nodal rings.

### Width: the pipe model (da Vinci's rule)

Summed daughter cross-section equals the parent's: `w_parent^e = Σ w_child^e`.

- `e = 2.0` for conifers/excurrent forms; `e = 2.3–2.6` for broadleaves (fatter
  trunks relative to twigs - reads better at game distances).
- Symmetric n-way split, prospective: `w_child = w * n^(-1/e)` → binary `0.707`,
  ternary `0.577`.
- Retrospective: conservation holds when `vr = n^(1/e)` → binary `√2 ≈ 1.414`,
  ternary `√3 ≈ 1.732`. Going *under* the pipe value reads whippy/shrubby;
  going at or above it reads load-bearing.

Use these instead of hand-tuned tapers - it is what makes a trunk look like it
carries its crown.

---

## 4. Tropism, droop, and lean

Applied after each `F` (never after `f`):

```
angle = elasticity · |H × T|        axis = normalize(H × T)
```

Three consequences that dominate everything:

1. **Bend is per drawn segment and independent of segment length.** So
   **segment count is the real droop knob.** A whip drawn as 12×`F(0.15)` droops
   six times as hard as the same length drawn as 2×`F(0.9)`. Since elasticity is
   global, *this* is how you make one organ droop more than another: subdivide
   it, don't retune elasticity.
2. **Max bend is `elasticity` radians per segment** (at H⊥T). `0.05` ≈ 2.9°/seg
   (trunks), `0.3` ≈ 17°/seg (fern fronds).
3. **A vertical heading is a fixpoint.** `H × T = 0` when `H ∥ ±Y`, so a
   perfectly vertical axis *never* bends, at any elasticity.

### The two failure modes of the fixpoint

- **Silent no-op:** you raise elasticity to droop a vertical shoot; nothing
  happens.
- **Runaway shepherd's crook:** you add a per-segment pitch wander to break the
  symmetry - and because bend ∝ `sin θ`, the more it leans the harder it bends.
  Positive feedback curls the tip into a hook. This bit the palm redesign.

**Controlled lean = one-shot tilt at the base, then let tropism integrate a
smooth arc.** Never a per-segment wander:

```
g1: 0.4 : G -> T C          # vertical - stays dead straight (fixpoint)
g2: 0.3 : G -> &(3)T C      # 3° base tilt - gentle arc over the whole trunk
g3: 0.3 : G -> ^(3)/(40)T C
```

**Weeping forms** are mechanical failure, not inverted tropism: normal `T`, huge
segment counts, tiny widths. **Negative gravitropism** (`T = (0,+1,0)`) makes
`+Y` an attractor - drooped shoots curve back up; good for pioneers.

**Plagiotropism** (fir laterals holding horizontal) can't come from a global
`T = ±Y`. Two workarounds: cancel the droop with a small per-segment up-pitch
(`^(3)` cancels `e≈0.05`), or use **`$`**, which rolls the turtle so its left
vector is horizontal - preserving heading, flattening the branch *plane*. `$` is
the ABOP idiom for flat crowns. The spruce (`lsys_monopodial_tree`, #1708)
opens its branch rule `b1` with it, rolling each new whorl branch level before
its needle nodes are placed, so a node's side-up and side-down cards stay on
their sides; the birch, the oak and the apple (#1496) use it too, and the
plane and the cherry grown from them (#1764, #1763). The sympodial tree's old
planar `$`-flattened zigzag was retired long ago; the entry is the London
plane now. Note that `$` has the *same* fixpoint as
tropism, for the same reason: it builds its left vector from `Y × H`, so on a
vertical heading it silently does nothing. It flattens laterals, never the
leader.

---

## 5. Architecture: the vigour ratio

The ratio `r2/r1` (lateral contraction ÷ leader contraction) is the master knob
for tree architecture:

| Form | `r1` | `r2` | `r2/r1` | Reads as |
|---|---|---|---|---|
| Monopodial / excurrent | 0.9–0.95 | 0.5–0.65 | ~0.6 | Spruce, fir, young birch - conical, strong leader |
| Weak apical control | 0.85 | 0.75 | ~0.9 | Oak, maple |
| Sympodial | leader terminates | two ~equal | 1.0 | Dichotomous forks, lilac |
| Deliquescent | 0.75 | 0.85 | >1.1 | Trunk dissolves into the crown |

**Acrotony vs basitony - the tree/shrub switch.** Where the *biggest* laterals
sit. Retrospective grammars give **basitony for free** (early laterals have had
more steps to grow), which is why naive L-system trees look shrubby. To get a
tree you must actively make lateral vigour *rise* with node index:

```
# acrotony (tree)
a1: A(l,w,n) -> !(w)F(l)[&(45)B(l*(0.4+0.05*n), w*0.7)]/(137.5)A(l*0.92,w*0.88,n+1)
# basitony (shrub) - lowest branches longest, domed silhouette
a1: A(l,w,n) -> !(w)F(l)[&(60)B(l*(0.9-0.08*n), w*0.7)]/(137.5)A(l*0.9,w*0.88,n+1)
```

Mesotony (biggest branches mid-crown, very common in broadleaves) is a clamped
parabola in `n`.

**Deliquescence with age** - young excurrent, old decurrent, as real trees do -
is a guard on the counter:

```
a1: A(l,w,n) : n < 6  -> ... strong leader ...
a2: A(l,w,n) : n >= 6 -> ... leader replaced by two equals ...
```

### Positional information: say the outline once

A crown grown by ratios alone gets its outline from the seed, and mostly a
ragged one. Where a species is known by its outline, read the length of each
limb from its place instead (after Prusinkiewicz, Mündermann, Karwowski and
Lane, *The use of positional information in the modeling of plants*, 2001):

- **Limbs from one point** (bush, gorse, maple, dead shrub): the limb that
  leans `a` from upright is as long as an ellipsoid of height `h` and radius
  `r` is far that way, `1/sqrt((cos a / h)^2 + (sin a / r)^2)`, worked out
  beforehand and written into the axiom. The seed's forks then end on a dome.
- **Limbs along a leader** (linden, yew): length and lean are a function of
  the whorl's number, `B(1.78-(k-1.6)*(k-1.6)*0.08)` with `&(84-k*11)`: widest
  a third of the way up, closing over the top.
- **Limbs to one height** (the umbrella thorn): the height over `cos a`.

A flat shape takes its cards the same way: a frond's leaflets are as long as
their place on it says.

---

## 6. Phyllotaxis: get 137.5° exactly right

The golden angle is `360·τ⁻² ≈ 137.5°`. **ABOP Fig 4.2 shows 137.3 / 137.5 /
137.6 producing visibly different parastichies** - a tenth of a degree collapses
the spiral packing into radial gaps. Divergence angle is species identity:
jitter it by **at most ±1°**, and put the stochastic budget on topology instead.

| Arrangement | Roll | Examples |
|---|---|---|
| Spiral / alternate | `/(137.5)` | most trees - the default |
| Distichous (2-ranked) | `/(180)` | grasses, elm, fern pinnae |
| Decussate (opposite) | pairs, then `/(90)` | maple, ash, mints |
| Tristichous | `/(120)` | sedges |
| Whorl of n | `n` organs ~`360/n` apart | palm crowns, araucaria |

**Never use a repeating roll at a rational fraction of 360°** (90, 120, 72, 60,
45): successive nodes stack into visible vertical columns with radial gaps
between - azimuth-notch resonance. Whorls need `360/n`, so jitter each roll ±3–6°
(the palm crown does this) and offset each tier by a non-dividing angle. A
terminal, non-repeating ring (a single flower's petals) is safe at exactly
`/(72)` because it never iterates.

---

## 7. Stochastic variation: spend it on topology

ABOP §1.7 is explicit: *"Randomization of the interpretation alone has a limited
effect… the underlying topology remains unchanged. In contrast, stochastic
application of productions may affect both the topology and the geometry."*

Two specimens with jittered angles read as *the same model rotated*. Two with
different topology read as **different individuals**. So:

- Put seed variance into **branch / stall / abort choices**, whorl counts, and
  fork arity - as the palm's `g1/g2/g3` (stance) and `c1/c2/c3` (frond count) do.
- A **stall** alternative (`S -> S`, no growth this step) is what produces
  natural irregularity of internode spacing and crown density.
- Angles: Gaussian, σ ≈ 10–15% of the mean. Lengths: log-normal, σ ≈ 15–25%.
- Divergence angle: near-deterministic (§6).
- **Stochastic rules for within-species variation; `#define` constants for
  between-species.** Don't blur the two.

**Know where this lever does and does not reach.** The seed is authored *per
generator* - one catalogue entry, one seed - and a `Scatter` placement's
`local_seed` drives position, clustering, scale and tilt jitter, never the
derivation. What de-clones a wood is the scatter's `naturalness.individuals`
(#2156): with 3, as the seeded stands have it, its copies are in turn the plant
from its own seed, the seed after it and the one after that, each derived and
meshed once. So a species is to look good from its authored seed **and the two
after it**: `--dump` the entry, edit `seed`, and look (see the verification loop
in §10). In a scatter that names none, every copy is the same derivation, told
apart by yaw and scale alone.

---

## 8. Finalization = homomorphism (separating logic from appearance)

Our finalization ruleset is a real, named technique: **interpretation rules**,
introduced by Kurth (1994), spelled `homomorphism:` in cpfg/L-Py and
`interpretation:` in L+C. From the L+C paper: interpretation rules *"are applied
'on the side', producing modules that are passed to the graphical part of the
modeling program, and discarded once they have been interpreted"* - they do not
affect subsequent derivation.

**Therefore: the growth grammar should emit only abstract markers** - `L` leaf
site, `K` bud, `V` flower site, `P` leaflet pair - and finalization decides what
they *become*:

```
# summer                  # blossom                  # winter bare
L -> ,(1)[+(50)~(0,14)]   L -> ,(3)[~(1,9)]          L ->
                                                     K -> ,(0)~(2,4)
```

One skeleton, three seasons, zero grammar duplication. This is the re-skin lever
and it is why organ expression must **not** be inlined into growth rules.

Three mechanical notes:
- Finalization **clears the ruleset** and runs exactly **one** `derive(1)` - it
  is a single non-recursive pass. One marker, one expansion, no chaining.
- Because of that, **give every marker a finalization terminal**. A marker
  created on the last growth step otherwise renders nothing - that was a real
  silent gap in the palm (last-iteration leaflets were invisible).
- **Finalization inherits `#define` constants but not `#ignore`.** Clearing the
  ruleset leaves the constant table standing, so a finalization rule can spend a
  growth-block constant. The ignore list *is*
  cleared with the rules, so re-declare `#ignore:` inside the finalization block
  if a rule there needs context.

**`'` cannot tint a `~` prop.** Vertex colour reaches the tube mesher for branch
geometry, but a prop is baked into its material bucket with a flat white vertex
colour so it merges cleanly, so a `'` before a `~` is silently dropped. Organ
colour belongs to the **material slot** - which is the whole point of the
re-skin lever anyway.

**Material slot convention.** Slot `0` is always the woody surface - bark, or
whatever stands in for it (bamboo cane, fern rachis, the cactus's succulent
skin). Above that the catalogue runs two families: **0 bark / 1 foliage**
(birch, acacia, bamboo, bush, hazel, gorse, the garden bed's fern - the
catalogue's `lsys_fern` is one turned card since #1711 - palm, monopodial,
poplar, mangrove, yew, linden, maple, false acacia, weeping willow, the dead
shrub's bare twigs, and the plane, `lsys_sympodial_tree`), with what else a
species has after it - the gorse's flowers, the palm's nuts and dead fronds,
the bronzing leaf cards of `lsys_oak` and `lsys_young_oak`, the untextured
fruit of `lsys_apple` - and **0 stem / 2 leaf / 3 flower**, slot `1` empty
(the coneflower, whose cone is `4`, the trailing ivy without a flower, and the
cherry, `lsys_flowering_tree`). `lsys_cactus` ships slot `0` alone.

Palettes and biome tinting do *not* key off the numbering - `PlantVariant::apply`
names the slot it re-skins per species - so the rule that actually binds is
narrower: **slot 0 is bark, and every foliage slot must be re-tinted by the
species' own variants, or a re-skin silently misses it.** Prefer
`0` bark / `1` twig-cluster / `2` leaf / `3` flower-fruit in a *new* species so
the numbering eventually means something, but never assume it of an existing one
- read the entry.

Worth adding later: **decomposition rules** ("consists of", applied recursively
*within* a step and affecting derivation) are a distinct tier from interpretation
rules ("develops into"). Having both is how you share an organ cluster across
many species without copy-paste.

---

## 9. Failure modes

| Symptom | Cause | Fix |
|---|---|---|
| Crown balls up into a solid blob | Branch count grows `n^k` while length decays `r^k` | Keep `n·r³ < 1`: ternary `r < 0.693`, binary `r < 0.794`. Or add a stochastic terminate rule. |
| Visible vertical columns / radial gaps | Divergence at a rational fraction of 360° | Use 137.5 (§6); jitter whorl rolls. |
| Droop knob does nothing | Vertical heading is a tropism fixpoint | Tilt off vertical, or increase segment count. |
| Tip curls into a shepherd's crook | Per-segment pitch wander + `sin θ` feedback | One-shot base tilt only. |
| Bare sticks at low iteration counts | Markers never expressed | Finalization terminal for *every* marker. |
| Tree looks like a shrub | Retrospective growth gives basitony free | Make lateral vigour rise with node index (§5). |
| Trunk looks too thin to hold the crown | Hand-tuned taper below pipe-model | `vr = n^(1/e)` (§3). |
| Age sweep plateaus (all old ages identical) | Growth is fractal, not developmental | Adopt retrospective growth (§3). |
| Self-intersection | Context-free grammars have no spatial awareness | Reduce angle spread, add roll jitter. True fixes (space colonization, environmental sensitivity) are out of scope; foliage hides most of it. |

---

## 10. Recipe: species request → grammar

1. **Classify the architecture.** Monopodial / sympodial / deliquescent /
   rosette / clump-forming? Pick `r1`, `r2` from §5.
2. **Choose rewriting mode.** Trunk-and-crown → node; fractal filler → edge (§2).
3. **Skeleton first, no organs.** Get the silhouette and the age sweep right
   with bare wood. Use retrospective growth (§3) so `n` = age.
4. **Set width** from the pipe model (§3).
5. **Set phyllotaxis** (§6) - exactly 137.5 unless the species is distichous,
   decussate or whorled.
6. **Add tropism** - pick elasticity for the *stiffest* organ, then control
   per-organ droop by segment subdivision (§4).
7. **Add stochastic alternatives on topology** - 2–3 per recursive rule (§7).
8. **Only now add organs**, as bare markers, expressed in finalization (§8).
9. **Render the age sweep** (`--ages 2,3,5,7,10`) and iterate. Then render two
   or three seeds at the default age to confirm individuals differ.
10. **Record the tuning** in the module doc comment - future readers need the
    *why*, especially for angle constants.

### Verification loop

```bash
cargo run --bin render -- --catalogue lsys_birch --ages 3,5,7,9,11
cargo run --bin render -- --catalogue lsys_birch --variant list          # named re-skins
cargo run --bin render -- --catalogue lsys_birch --variant autumn_gold --ages 5,9
cargo run --bin render -- --catalogue lsys_birch --dump > /tmp/x.json   # edit + re-render
cargo run --bin render -- --generator /tmp/x.json --ages 3,5,7,9,11     # no recompile
```

The `--generator` loop avoids a rebuild per grammar edit - use it while tuning,
then bake the final grammar back into the catalogue entry. `--variant` composes
with `--ages`, which is how you check the re-skin lever without touching a
symbol of the grammar. There is no `--seed` flag: to confirm that individuals
differ, `--dump`, edit `seed` in the JSON, and re-render through `--generator`.

Two ceilings bound the loop. `iterations` is clamped to **12** by the record
sanitiser (the forge's own slider stops there too), and `--ages` deliberately
does *not* sanitise - so a sweep past 12 renders a plant no fetched room record
draws. Beyond that, derivation aborts at the 2²⁰-symbol state cap. Keep the
top of a sweep at or below 12, and ship a species a step or two under it for
headroom: a seeded stand ages its species a step either way
(`iterations_delta`), and the seeded-room builder clamps the sum to the cap,
so a species shipped at the cap cannot age. Ship it at the step at which it is
complete, not later: a step less is then a younger plant (#2154). `lsys_birch` is the exception: it
is Ashmere's birch (#1496), designed at 12 and shipped as its room record
saved it, so a seeded birch stand that rolls +1 grows at 12 all the same.

Inside the app there is a shorter loop still: the L-system forge renders the last
compile outcome under its code editor - the parser's error in red (line-numbered
where it knows one), or a quiet "grammar compiled" tick - so a broken grammar
announces itself without a render round-trip. Use the render tool for *shape*,
the forge for *syntax*.

---

## 11. Nesting a species in a prop

A catalogue prop can carry a real plant: an `LSystem` node at any depth of
its tree (the civic planter and garden bed were the first, #972). What that
buys and what it costs:

- **Scale is one number.** A nested plant's cards are meshes under its node,
  so a uniform `Transform.scale` instances the whole species.
- **Age is the other number.** In a developmental grammar the iteration
  count is the plant's age (§3), so a bed-sized specimen can be *grown*
  rather than shrunk: a younger bush has fewer leaves (half the triangles),
  a younger fern shorter fronds. Re-age the copy's `iterations`; never edit
  the species for one prop.
- **A second individual is a seed and a variant** - the same grammar with
  its own `seed` and a named re-skin (`variant::apply_named`).
- **Cache.** Derivations are cached per `base_ref/path`: every copy of a
  prop in a room shares one derivation per plant (a seeded room registers
  one generator per prop slug), but two identical plants at two paths are
  two derivations.
- **The socio finish reaches it.** `pds::material_finish` walks L-system
  materials maps, so a Rich room glosses and whitens every leaf card. The
  render tool never applies it; check a finished dump through `--generator`.
- **The grammar cannot see its container.** A shoot that droops a step too
  soon runs through the rim it was meant to hang over, and the stone hides
  it in every render. Fix it in the morphogenesis (a shoot's first internode
  drawn as one stiff segment climbs a rim - the droop knob of §4 read
  backwards), and guard it from the derived geometry:
  `util::nested_plants` derives each plant through the spawn path's own
  skeleton and places it by the built node transform;
  `assert_plants_clear_solids`, `assert_plants_stand_on_their_parent` and
  `assert_soil_sits_under_its_rim` state the three relations every planted
  container has.
