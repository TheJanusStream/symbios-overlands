//! A plan built (#2117): the landmark, the theme's buildings and the small
//! things as a settlement's members, the houses as sets - one for each kind,
//! a dozen different ones shared by however many stand.

use std::collections::BTreeMap;

use super::style::Style;
use super::{Plot, Stand, Thing, Town, Use};
use crate::catalogue::{CatalogueEntry, StreetFit, StreetKind};
use crate::foundation::MEMBER_SINK;
use crate::pds::instances::{COPY_SCALE_ONE, centimetres, tenths_of_degree};
use crate::pds::{
    Generator, InstanceCopy, InstanceSolid, InstanceVariant, Placement, TransformData,
};
use crate::room::crafts::Ground;
use crate::room::land::Roll;
use crate::room::layout::Court;
use crate::room::scatters::TreeSpecies;
use crate::room::settlement::{SettlementCluster, SettlementMember, SettlementPlan, ground_radius};
use crate::room::viewpoint::{Viewpoint, arrival_pitch, with_room_behind};
use crate::seeded::names::HOUSES;
use crate::seeded::{Aspect, Recipe};

/// The dice of the dressing, apart from the plan's.
const DRESS_SALT: u64 = 0xD2E5_5000_2117_0002;

/// The dice of the house one walks into: dice of its own, or every settlement
/// would be another one for it, also where there is none.
const WALK_IN_SALT: u64 = 0xD2E5_5000_2174_0003;

/// How far the ground may fall under that house (m): its steps reach down
/// further than this.
const WALK_IN_FALLS: f32 = 0.6;

/// How far age darkens a wall, as a share of what a fire does to one: a
/// ruin is of clean stone, and its shape says that it is one.
pub const MOST_STAIN: f32 = 0.25;

/// How many different houses one set has at the most: each is grown and
/// drawn once, and shared by its copies.
const MOST_VARIANTS: usize = 9;

/// How many buildings of the Catalogue stand beside the landmark at the most, with the
/// one that can be walked into: each is 60 KB of a record and two hundred parts.
const MOST_BUILDINGS: usize = 3;

/// The smallest a house one walks into is drawn: its door is one to stoop at
/// under that.
const LEAST_ROOM: f32 = 0.95;

/// What the landmark, the buildings and the arrival may weigh in a record
/// (bytes): what is left of 700 KB beside the houses, the small things, a
/// jetty, a feature and the sounds. The house one walks into comes on top: inside of it
/// there was no room left for a chapel, a bath or a ball court in any world.
const MOST_WEIGHT: usize = 270_000;

/// And the small things, one of each kind.
const MOST_SMALL: usize = 90_000;

/// What people sell from.
const STALLS: [&str; 4] = [
    "market_stall",
    "trade_stall",
    "neon_kiosk",
    "vending_machine",
];

/// How much of a record `entry` takes (bytes): a building is a list of its
/// parts, 20 KB or 95 and nothing about it says which. Read once for each.
fn weight(entry: &'static dyn CatalogueEntry) -> usize {
    use std::sync::{LazyLock, Mutex};
    static WEIGHED: LazyLock<Mutex<BTreeMap<&'static str, usize>>> =
        LazyLock::new(Default::default);
    let known = |slug| {
        let weighed = WEIGHED.lock().unwrap_or_else(|held| held.into_inner());
        weighed.get(slug).copied()
    };
    if let Some(bytes) = known(entry.slug()) {
        return bytes;
    }
    let bytes = serde_json::to_vec(&entry.build("")).map_or(0, |made| made.len());
    let mut weighed = WEIGHED.lock().unwrap_or_else(|held| held.into_inner());
    weighed.insert(entry.slug(), bytes);
    bytes
}

/// The houses of one kind.
pub struct Houses {
    pub kind: StreetKind,
    pub entry: &'static dyn CatalogueEntry,
    /// The seed its one generator grows at.
    pub seed: u64,
    /// The different ones.
    pub variants: Vec<(StreetFit, u64)>,
    /// Where each stands, and which one it is.
    pub copies: Vec<(Plot, usize)>,
    /// Whether these are the walls that are left of such houses.
    pub broken: bool,
    /// Whether another people built them ([`crate::room::strange`]).
    pub guests: bool,
}

impl Houses {
    /// What the set is named by in a record.
    pub fn name(&self) -> String {
        let word = match self.kind {
            StreetKind::House => "house",
            StreetKind::Block => "block",
            StreetKind::Low => "low",
            StreetKind::Detached => "detached",
            StreetKind::Hall => "hall",
        };
        let whose = match (self.broken, self.guests) {
            (true, _) => "_left",
            (_, true) => "_guests",
            _ => "",
        };
        format!("{HOUSES}{word}{whose}")
    }

    pub fn generator(&self, prosperity: f32, wear: f32) -> Generator {
        let street = self.entry.street().expect("a house is a street building");
        let left = self.broken.then(|| super::remains::walls(street)).flatten();
        crate::grown::grow_flush(
            self.entry,
            left.unwrap_or_else(|| street.generator()),
            self.seed,
            // A street house is drawn whole whatever its wear: it only stains.
            (prosperity, wear.min(MOST_STAIN)),
            1.0,
        )
    }

    pub fn placement(&self) -> Placement {
        let street = self.entry.street().expect("a house is a street building");
        Placement::Instances {
            generator_ref: self.name(),
            transform: TransformData::default(),
            snap_to_terrain: true,
            solid: InstanceSolid::Shell,
            variants: self
                .variants
                .iter()
                .map(|&(fit, seed)| {
                    let mut params = street.fit_values(fit);
                    if self.broken {
                        // All that is left to say of it is how large it was.
                        params
                            .0
                            .retain(|name, _| name == "Frontage" || name == "Depth");
                    }
                    InstanceVariant {
                        seed: Some(seed),
                        params,
                    }
                })
                .collect(),
            copies: self
                .copies
                .iter()
                .map(|(plot, variant)| InstanceCopy {
                    x_cm: centimetres(plot.lot.frame.at[0]),
                    z_cm: centimetres(plot.lot.frame.at[1]),
                    // A copy turns clockwise, a yaw counter-clockwise.
                    yaw_ddeg: tenths_of_degree(-plot.lot.frame.yaw().to_degrees()),
                    variant: *variant as u32,
                    scale_pm: COPY_SCALE_ONE,
                    y_cm: centimetres(-MEMBER_SINK),
                })
                .collect(),
            line: None,
        }
    }
}

/// Whether `tree` is all there when it is drawn merged with its copies: it
/// gives no light and no sound, nothing of it moves, burns or is written on.
pub(crate) fn is_still(tree: &Generator) -> bool {
    use crate::pds::{GeneratorKind, SovereignAudioConfig};
    let still = matches!(tree.audio, SovereignAudioConfig::None)
        && tree.sound.is_none()
        && tree.spin.is_none()
        && tree.slide.is_none()
        && tree.swell.is_none()
        && tree.light.is_none();
    let plain = !matches!(
        tree.kind,
        GeneratorKind::Terrain(_)
            | GeneratorKind::Water { .. }
            | GeneratorKind::RoadNetwork(_)
            | GeneratorKind::Portal { .. }
            | GeneratorKind::Gateway { .. }
            | GeneratorKind::Zone(_)
            | GeneratorKind::Collectible(_)
            | GeneratorKind::Inhabitants(_)
            | GeneratorKind::Rules(_)
            | GeneratorKind::ParticleSystem(_)
            | GeneratorKind::Sign { .. }
            | GeneratorKind::Unknown
    );
    still && plain && tree.children.iter().all(is_still)
}

/// The kinds that stand in a garden, against those that belong in the wild.
const GARDEN_TREES: [TreeSpecies; 12] = [
    TreeSpecies::LanternTree,
    TreeSpecies::Blossom,
    TreeSpecies::Birch,
    TreeSpecies::Linden,
    TreeSpecies::Maple,
    TreeSpecies::Sympodial,
    TreeSpecies::WeepingWillow,
    TreeSpecies::Palm,
    TreeSpecies::Acacia,
    TreeSpecies::Mangrove,
    TreeSpecies::Monopodial,
    TreeSpecies::Banana,
];

/// The place's own trees as sets, of one or two of the kinds that grow in
/// its country (`grown`, each with the generator it stands under).
pub fn trees(town: &Town, grown: &[(TreeSpecies, String)]) -> Vec<Placement> {
    let kinds: Vec<&String> = grown
        .iter()
        .filter(|(species, _)| GARDEN_TREES.contains(species))
        .map(|(_, name)| name)
        .take(2)
        .collect();
    kinds
        .iter()
        .enumerate()
        .filter_map(|(k, name)| {
            // Two of the first for one of the second.
            let copies: Vec<InstanceCopy> = town
                .trees
                .iter()
                .enumerate()
                .filter(|(i, _)| kinds.len() == 1 || (i % 3 == 2) == (k == 1))
                .map(|(i, &(at, size))| InstanceCopy {
                    x_cm: centimetres(at[0]),
                    z_cm: centimetres(at[1]),
                    yaw_ddeg: (i as i32 * 1_373) % 3_600,
                    variant: 0,
                    scale_pm: (size * COPY_SCALE_ONE as f32) as _,
                    y_cm: centimetres(-0.1),
                })
                .collect();
            (!copies.is_empty()).then(|| Placement::Instances {
                generator_ref: (*name).clone(),
                transform: TransformData::default(),
                snap_to_terrain: true,
                solid: InstanceSolid::Trunk,
                variants: vec![InstanceVariant {
                    seed: None,
                    params: Default::default(),
                }],
                copies,
                line: None,
            })
        })
        .collect()
}

/// A place built.
pub struct Dressed {
    pub plan: SettlementPlan,
    /// Where a visitor arrives, and what they look at.
    pub viewpoint: Viewpoint,
    pub houses: Vec<Houses>,
}

/// `town` built in `style`: its gate, monument and banner stand as `court`
/// needs them round the arrival.
pub fn dress(
    recipe: &Recipe,
    town: &Town,
    style: &Style,
    land: &crate::room::land::Land,
    probe: &crate::TerrainProbe,
    court: Court,
) -> Dressed {
    let mut roll = Roll::new(recipe.seed_of(Aspect::Place) ^ DRESS_SALT);
    // What a record may still take, once the arrival and the landmark have
    // theirs: a medieval gate is five times a camp's.
    let pool_seed = Some(recipe.seed);
    let court_weight: usize = [
        crate::room::gateway::gateway_entry(recipe.theme, pool_seed),
        crate::room::monument::monument_entry(recipe.theme, pool_seed),
    ]
    .into_iter()
    .flatten()
    .map(weight)
    .sum();
    let mut spent = court_weight + weight(style.landmark.entry);
    // A quarter another people built is one more kind of house.
    let guests = style
        .strange
        .guests
        .and_then(|_| crate::room::strange::quarter(town))
        .and_then(|(kind, plots)| Some((style.guest_street(kind)?, plots)));
    spent += guests.as_ref().map_or(0, |(entry, _)| weight(*entry));
    let mut room_left = MOST_WEIGHT.saturating_sub(spent);
    let landmark = SettlementMember {
        slug: style.landmark.entry.slug(),
        offset: town.landmark.frame.at,
        yaw_rad: town.landmark.frame.yaw(),
        scale: style.landmark.scale,
        grammar_seed: style.landmark.seed,
        clearance: style.landmark.entry.footprint().clearance * style.landmark.scale,
    };

    // Each building once, in the first stand it fits; then a second time
    // round, where a theme has few.
    let mut pool = style.buildings(land.kind);
    let mut left: Vec<&Stand> = town.stands.iter().collect();
    let mut buildings = Vec::new();
    // Before them all one house that somebody can walk into (#2174), unless the landmark
    // is one: where it has room and no more than it needs, as a ball court or a church
    // finds no other.
    if style.landmark.entry.walk_in().is_none() {
        let mut roll = Roll::new(recipe.seed_of(Aspect::Place) ^ WALK_IN_SALT);
        let seed = roll.seed();
        let open = |entry: &dyn CatalogueEntry, stand: &Stand| {
            let radius = ground_radius(entry, LEAST_ROOM);
            entry.walk_in().is_some()
                && radius <= stand.room
                && probe.footprint(stand.frame.at, radius).relief <= WALK_IN_FALLS
        };
        let narrowest = (0..left.len())
            .filter(|&at| pool.iter().any(|entry| open(*entry, left[at])))
            .min_by(|&a, &b| left[a].room.total_cmp(&left[b].room));
        if let Some(at) = narrowest {
            let stand = left.remove(at);
            let fitting: Vec<usize> = (0..pool.len()).filter(|&i| open(pool[i], stand)).collect();
            if let Some(i) = roll.weighted(&fitting, |_| 1) {
                let entry = pool.remove(i);
                let scale = (stand.room / ground_radius(entry, 1.0)).min(1.0);
                buildings.push(member(entry, stand, scale, seed));
            }
        }
    }
    let open = buildings.len();
    let mut empty = Vec::new();
    while !left.is_empty() && !pool.is_empty() && buildings.len() < MOST_BUILDINGS {
        let stand = left.remove(0);
        let fitting: Vec<usize> = (0..pool.len())
            .filter(|&i| ground_radius(pool[i], 0.8) <= stand.room)
            // The first is stood whatever it takes.
            .filter(|&i| buildings.len() == open || weight(pool[i]) <= room_left)
            .collect();
        let seed = roll.seed();
        let Some(i) = roll.weighted(&fitting, |i| 1 + 3 * u32::from(pool[i].leads())) else {
            empty.push(stand);
            continue;
        };
        let entry = pool.remove(i);
        spent += weight(entry);
        room_left = MOST_WEIGHT.saturating_sub(spent);
        let scale = (stand.room / ground_radius(entry, 1.0)).min(1.0);
        buildings.push(member(entry, stand, scale, seed));
    }

    // And what is built for the shore, at the water's edge.
    let mut pool = style.shore_buildings();
    for stand in &town.shore_stands {
        let fitting: Vec<usize> = (0..pool.len())
            .filter(|&i| ground_radius(pool[i], 0.75) <= stand.room)
            .collect();
        let seed = roll.seed();
        let Some(i) = roll.weighted(&fitting, |i| 1 + u32::from(pool[i].leads())) else {
            continue;
        };
        let entry = pool.remove(i);
        let scale = (stand.room / ground_radius(entry, 1.0)).min(1.0);
        buildings.push(member(entry, stand, scale, seed));
    }

    // Small things: one or two kinds for each use, over and over, so that
    // each is one drawing for all its copies, and 20 KB of the record.
    let mut uses: BTreeMap<u8, Vec<&'static dyn CatalogueEntry>> = BTreeMap::new();
    let mut things = Vec::new();
    // What the great ones took too much the small ones go without.
    let mut small_left = MOST_SMALL.saturating_sub(spent.saturating_sub(MOST_WEIGHT));
    // A market is stalls first of all, whatever else is dear.
    if town
        .things
        .iter()
        .filter(|thing| thing.used == Use::Market)
        .count()
        > 5
    {
        let stalls: Vec<_> = style
            .things(Use::Market)
            .into_iter()
            .filter(|entry| STALLS.contains(&entry.slug()))
            .collect();
        if !stalls.is_empty() {
            let stall = roll.pick(&stalls);
            small_left = small_left.saturating_sub(weight(stall));
            uses.insert(1, vec![stall]);
        }
    }
    // Where people live in huts, a stand no building took is one more.
    empty.extend(left);
    let huts: Vec<Thing> = empty
        .into_iter()
        .filter(|_| town.things.iter().any(|thing| thing.used == Use::Hut))
        .map(|&stand| Thing {
            stand,
            used: Use::Hut,
        })
        .collect();
    // In a quiet place some of them are indoors, or sold their cart.
    let mut quiet = Roll::new(recipe.seed_of(Aspect::Life) ^ DRESS_SALT);
    let kept = (0.4 + 1.2 * recipe.sliders.lively).min(1.0);
    for thing in town.things.iter().chain(&huts) {
        let people = matches!(thing.used, Use::Market | Use::Kerb | Use::Yard);
        if !quiet.chance(if people { kept } else { 1.0 }) {
            continue;
        }
        let (key, most) = match thing.used {
            Use::Centre => (0, 1),
            Use::Market => (1, 2),
            Use::Wayside => (2, 2),
            Use::Yard => (3, 2),
            Use::Kerb => (4, 1),
            Use::Hut => (5, 2),
            Use::Sail => (6, 1),
            Use::Seat => (7, 1),
            Use::Light => (8, 1),
            Use::Fire => {
                if let Some(entry) = style.things(Use::Fire).first().copied() {
                    let scale = (thing.stand.room / entry.footprint().clearance).clamp(1.0, 2.2);
                    things.push(member(entry, &thing.stand, scale, roll.seed()));
                }
                continue;
            }
            Use::Fence => {
                if let Some(entry) = style.fence() {
                    things.push(member(entry, &thing.stand, 1.0, roll.seed()));
                }
                continue;
            }
            Use::Arch => {
                // As wide as the way that goes through it.
                if let Some((entry, opening)) = style.arch() {
                    let scale = ((thing.stand.room * 2.0 + 0.5) / opening).clamp(0.9, 1.9);
                    let seed = roll.seed();
                    things.push(member(entry, &thing.stand, scale, seed));
                }
                continue;
            }
        };
        // The lights before a place are its streets' own, where these have one.
        let there = uses.get(&2).cloned().unwrap_or_default();
        let kinds = uses.entry(key).or_insert_with(|| {
            let mut all = style.things(thing.used);
            if let (Use::Light, Some(&light)) = (thing.used, all.first()) {
                if there.iter().any(|one| one.slug() == light.slug()) {
                    return all;
                }
                if weight(light) > small_left && !there.is_empty() {
                    return there[..1].to_vec();
                }
            }
            let lightest = all.iter().copied().min_by_key(|entry| weight(*entry));
            // The middle of a square takes no more than its share.
            let may = if thing.used == Use::Centre {
                small_left / 2
            } else {
                small_left
            };
            let mut some = Vec::new();
            while some.len() < most && !all.is_empty() {
                let entry = all.remove(roll.count(0, all.len() - 1));
                if some.iter().map(|&one| weight(one)).sum::<usize>() + weight(entry) <= may {
                    some.push(entry);
                }
            }
            // One of a kind anyway, the lightest it has; a square can do
            // without its middle.
            if some.is_empty() && thing.used != Use::Centre {
                some.extend(lightest);
            }
            small_left =
                small_left.saturating_sub(some.iter().map(|&one| weight(one)).sum::<usize>());
            some
        });
        let (which, seed) = (roll.unit(), roll.seed());
        let fitting: Vec<_> = kinds
            .iter()
            .filter(|entry| entry.footprint().clearance <= thing.stand.room + 0.6)
            .collect();
        if let Some(entry) =
            fitting.get(((which * fitting.len() as f32) as usize).min(fitting.len().max(1) - 1))
        {
            let mut stood = member(**entry, &thing.stand, 1.0, seed);
            // A lamp whose arm reaches along +X turns it over the way.
            if let Some(crate::catalogue::Lining::Post { face, .. }) = entry.lines_paths() {
                stood.yaw_rad += face;
            }
            things.push(stood);
        }
    }

    let viewpoint = arrive(town, style, probe, court);
    // The arrival may have stepped on along the street: nobody stands in the
    // legs of an arch.
    things.retain(|thing| {
        crate::room::land::apart(thing.offset, viewpoint.landing) - thing.ground_radius() > 2.5
    });
    let plan = SettlementPlan {
        clusters: vec![SettlementCluster {
            landmark: Some(landmark),
            secondaries: buildings,
            props: things,
        }],
        viewpoint: Some(viewpoint),
    };
    Dressed {
        plan,
        viewpoint,
        houses: houses(town, style, guests, &mut roll),
    }
}

/// The copies of one small thing (`members`, of the generator `made` called
/// `name`): those that stand as placements of their own, and the others as a
/// set, which is drawn merged - a stall is a hundred parts and more. The one
/// nearest `landing` stays whole, a few of what gives light, sounds or moves, and
/// all of what is walked through.
pub fn crowd<'a>(
    members: &[&'a SettlementMember],
    landing: [f32; 2],
    name: &str,
    made: &Generator,
) -> (Vec<&'a SettlementMember>, Option<Placement>) {
    let far = |member: &SettlementMember| crate::room::land::apart(member.offset, landing);
    let mut members = members.to_vec();
    let whole = if !is_still(made) {
        (260 / parts(made)).clamp(3, 14)
    } else {
        1
    };
    if members.len() <= whole || THROUGH.contains(&members[0].slug) {
        return (members, None);
    }
    members.sort_by(|a, b| far(a).total_cmp(&far(b)));
    let rest = members.split_off(whole);
    let set = Placement::Instances {
        generator_ref: name.to_string(),
        transform: TransformData::default(),
        snap_to_terrain: true,
        solid: InstanceSolid::Box,
        variants: vec![InstanceVariant {
            seed: None,
            params: Default::default(),
        }],
        copies: rest
            .iter()
            .map(|member| InstanceCopy {
                x_cm: centimetres(member.offset[0]),
                z_cm: centimetres(member.offset[1]),
                yaw_ddeg: tenths_of_degree(-member.yaw_rad.to_degrees()),
                variant: 0,
                scale_pm: COPY_SCALE_ONE,
                y_cm: centimetres(-MEMBER_SINK),
            })
            .collect(),
        line: None,
    };
    (members, Some(set))
}

/// What a way goes through, or a person: a set's copy is met as a box.
const THROUGH: [&str; 6] = [
    "torii_gate",
    "cable_arch",
    "glyph_arch",
    "carport",
    "pole_barn",
    "tarp_shelter",
];

/// How many parts a tree has.
fn parts(tree: &Generator) -> usize {
    1 + tree.children.iter().map(parts).sum::<usize>()
}

fn member(
    entry: &'static dyn CatalogueEntry,
    stand: &Stand,
    scale: f32,
    seed: u64,
) -> SettlementMember {
    SettlementMember {
        slug: entry.slug(),
        offset: stand.frame.at,
        yaw_rad: stand.frame.yaw(),
        scale,
        grammar_seed: seed,
        clearance: entry.footprint().clearance * scale,
    }
}

/// The plots as sets: a kind's variants shared out among the fits it is
/// built at, each fit's by how many stand.
/// `guests` is what another people build, and on which plots.
fn houses(
    town: &Town,
    style: &Style,
    guests: Option<(&'static dyn CatalogueEntry, Vec<usize>)>,
    roll: &mut Roll,
) -> Vec<Houses> {
    let of = |kind| style.street(kind);
    let Some((entry, theirs)) = guests else {
        let mut sets = sets(&town.plots, false, of, roll);
        sets.extend(self::sets(&town.broken, true, of, roll));
        return sets;
    };
    let whose = |theirs_too: bool| -> Vec<Plot> {
        let plots = town.plots.iter().enumerate();
        plots
            .filter(|(i, _)| theirs.contains(i) == theirs_too)
            .map(|(_, plot)| *plot)
            .collect()
    };
    let mut sets = sets(&whose(false), false, of, roll);
    sets.extend(self::sets(&town.broken, true, of, roll));
    let built = self::sets(&whose(true), false, |_| Some(entry), roll);
    sets.extend(built.into_iter().map(|set| Houses {
        guests: true,
        ..set
    }));
    sets
}

fn sets(
    of: &[Plot],
    broken: bool,
    street: impl Fn(StreetKind) -> Option<&'static dyn CatalogueEntry>,
    roll: &mut Roll,
) -> Vec<Houses> {
    let mut sets = Vec::new();
    if of.is_empty() {
        return sets;
    }
    for kind in StreetKind::ALL {
        let plots: Vec<Plot> = of
            .iter()
            .filter(|plot| plot.kind == kind)
            .copied()
            .collect();
        let grown = roll.seed();
        let Some(entry) = street(kind).filter(|_| !plots.is_empty()) else {
            continue;
        };
        // The fits most houses have, and every other house at the nearest of
        // them no wider than its lot.
        let mut counted: BTreeMap<StreetFit, usize> = BTreeMap::new();
        for plot in &plots {
            *counted.entry(plot.fit).or_default() += 1;
        }
        let mut fits: Vec<(StreetFit, usize)> = counted.into_iter().collect();
        fits.sort_by_key(|&(fit, n)| (std::cmp::Reverse(n), fit));
        fits.truncate(MOST_VARIANTS);
        let mut variants: Vec<(StreetFit, u64)> =
            fits.iter().map(|&(fit, _)| (fit, roll.seed())).collect();
        // What room is left goes to the fits that stand most often.
        let mut k = 0;
        while variants.len() < MOST_VARIANTS.min(plots.len()) {
            variants.push((fits[k % fits.len()].0, roll.seed()));
            k += 1;
        }
        let mut turn: BTreeMap<StreetFit, usize> = BTreeMap::new();
        let copies = plots
            .into_iter()
            .filter_map(|plot| {
                let fit = fits
                    .iter()
                    .map(|&(fit, _)| fit)
                    .filter(|fit| fit.frontage <= plot.fit.frontage)
                    .min_by_key(|fit| {
                        let off = |a: u16, b: u16| u32::from(a.abs_diff(b));
                        off(fit.frontage, plot.fit.frontage) * 4
                            + off(fit.depth, plot.fit.depth) * 2
                            + u32::from(fit.trade != plot.fit.trade) * 3
                            + u32::from(fit.storeys.abs_diff(plot.fit.storeys))
                    })?;
                let own: Vec<usize> = (0..variants.len())
                    .filter(|&i| variants[i].0 == fit)
                    .collect();
                let next = turn.entry(fit).or_default();
                let variant = own[*next % own.len()];
                *next += 1;
                Some((plot, variant))
            })
            .collect();
        sets.push(Houses {
            kind,
            entry,
            seed: grown,
            variants,
            copies,
            broken,
            guests: false,
        });
    }
    sets
}

/// The arrival a plan asks for, with what stands round it and how far the
/// camera looks down.
fn arrive(town: &Town, style: &Style, probe: &crate::TerrainProbe, court: Court) -> Viewpoint {
    let arrival = town.arrival;
    let way = crate::room::land::unit([
        arrival.toward[0] - arrival.at[0],
        arrival.toward[1] - arrival.at[1],
    ]);
    let landmark = town.landmark.frame.at;
    let top = probe.height_between(landmark) + style.landmark.top;
    let most = arrival.layout.most_pitch();
    let pitch_at = |at| arrival_pitch(probe, at, way, landmark, top, most);
    let landing = with_room_behind(probe, arrival.at, way, pitch_at(arrival.at));
    Viewpoint {
        landing,
        toward: way,
        way,
        pitch: pitch_at(landing),
        layout: arrival.layout,
        stands: arrival
            .layout
            .stands(landing, way, arrival.gate_right, &court),
    }
}

impl Town {
    /// The ground it keeps from what is sited after it: its houses, its
    /// squares and its streets.
    pub fn ground(&self) -> Vec<Ground> {
        let oblong = |lot: &super::Lot, more: f32| {
            let [w, d] = lot.half;
            let (short, long) = (w.min(d), w.max(d));
            let run = long - short * 0.6;
            let ends = if w >= d {
                [[-run, 0.0], [run, 0.0]]
            } else {
                [[0.0, -run], [0.0, run]]
            };
            let [a, b] = ends.map(|p| lot.frame.out(p));
            Ground {
                a,
                b,
                r: short + more,
            }
        };
        let houses = self.plots.iter().map(|plot| oblong(&plot.lot, 1.5));
        let squares = self.squares.iter().map(|square| oblong(square, 1.0));
        let streets = self.streets.iter().flat_map(|street| {
            street.line.windows(2).map(|pair| Ground {
                a: pair[0],
                b: pair[1],
                r: street.painted * 0.5,
            })
        });
        let fields = self.fields.iter().flat_map(|field| {
            // As rows along it, so that its corners are kept as well.
            let [w, d] = field.half;
            let rows = (d / 9.0).ceil().max(1.0);
            let r = d / rows;
            (0..rows as usize).map(move |k| {
                let z = -d + r * (2.0 * k as f32 + 1.0);
                let [a, b] = [[-w, z], [w, z]].map(|p| field.frame.out(p));
                Ground { a, b, r }
            })
        });
        houses.chain(squares).chain(streets).chain(fields).collect()
    }
}
