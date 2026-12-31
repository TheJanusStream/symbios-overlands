//! Where a world's natural sounds stand (`super::audio::wild` writes what
//! they are).
//!
//! # What carries a sound
//!
//! Every sound hangs on a thing the world could have had anyway, and one an
//! older program draws and hears as well: a tree of the world's own stands,
//! a stone of its own rock, the gulls that already wheel over its water.
//! Three other ways were weighed:
//!
//! - **An unseen point.** An owner in the editor could not find it, pick it
//!   or move it, and a walker would hear a bird in empty air.
//! - **The scattered trees and stones themselves.** A stand is one thing
//!   drawn a hundred times over: it would be the same bird a hundred times.
//! - **A new kind of thing.** An older program refuses to save a world with
//!   a kind it does not know.
//!
//! So each sound is a plain item of its own, named after what it is
//! (`sound_thrush`): it can be found, moved, retuned or thrown away in the
//! World Editor like anything else, and [`PREFIX`] is how "New sound for
//! this world" tells what it may replace.
//!
//! A tree shares its mesh with the stand it is of (the L-system mesh cache
//! goes by content), so it costs a copy, not a second growing.
//!
//! # Where
//!
//! Round the landing at the distance that belongs to it, each on a bearing
//! of its own, so that turning one's head tells them apart; on dry ground,
//! and off all that the scatters keep off - buildings, paths, fields, the
//! arrival and the view down to the landmark. The water's own sounds stand
//! at its edge. Every number comes off the terrain probe with plain
//! arithmetic and `libm` (#1132), so every peer puts them in the same place.
//!
//! What people do and play sounds from the building it belongs to
//! (`super::audio::people`): the settlement's plan says which stands where.
//!
//! A player of music has a plain bench, by the front of the house they
//! belong to.
//!
//! It works on a whole record, a seeded one as its last step
//! ([`super::build`]) and a saved one its owner wants new sounds for
//! ([`renew`]), so both get theirs the same way.

use rand_chacha::ChaCha8Rng;
use rand_chacha::rand_core::SeedableRng;

use super::audio::wild::{self, Land, Perch, Wild};
use super::audio::{
    AmbientRecipe,
    people::{self, Played},
};
use super::build::GULLS;
use super::hour::{Mood, SignatureHour};
use super::settlement::{SettlementMember, SettlementPlan};
use super::siting::TerrainProbe;
use crate::basis::bounds::MAX_RELIABLE_PAYLOAD_BYTES;
use crate::catalogue::{StructureRole, entries_for};
use crate::pds::generator::GeneratorKind;
use crate::pds::generator::PrimCommon;
use crate::pds::record_size::{SOFT_RECORD_BUDGET_BYTES, serialized_record_bytes};
use crate::pds::types::Fp4;
use crate::pds::{
    Fp, Fp3, Generator, Placement, RoomRecord, SoundCarry, SovereignAudioConfig,
    SovereignMaterialSettings, TransformData,
};
use crate::seeded::scene::{SceneCharacter, ThemeArchetype, range_f32, unit_f32};

/// What the name of every item that is there for its sound begins with.
pub const PREFIX: &str = "sound_";

/// Sub-stream salt distinct from every sibling room deriver.
const HEARD_STREAM_SALT: u64 = 0x5EA2_D000_5EA2_D000;

/// A quarter of the circle golden: how far on from one sound's bearing the
/// next is tried, so that they spread round the landing.
const NEXT_BEARING: f32 = 2.399_963;
/// How many bearings are tried for one before it goes without.
const TRIES: u32 = 60;
/// How much ground a tree and a stone keep from what stands round them (m).
const TREE_GROUND: f32 = 4.0;
const STONE_GROUND: f32 = 1.5;
/// The steepest ground a tree stands on, and a stone (as rise over run).
const TREE_SLOPE: f32 = 0.55;
const STONE_SLOPE: f32 = 0.9;
/// How far over the water dry ground lies (m): the probe reads a shore by a
/// metre off.
const FREEBOARD: f32 = 0.6;
/// How far under the ground's own height a stone is set (m, of one as big as
/// the world's boulders): it lies in the ground, not on it.
const STONE_SINK: f32 = 0.35;
/// How big a sounding stone is, against the world's boulders. One size for
/// all the places of one sound: an absolute placement's own scale is not
/// drawn, so the size is the stone's ([`crate::grown::scale_about_ground`]).
const STONE_SIZE: (f32, f32) = (0.45, 0.8);
/// How far apart along the shore two places of one sound lie, at the least
/// (m).
const SHORE_APART: f32 = 45.0;
/// How far out from a shore that is built on - a quay with its street - a
/// sound's stone is moved (m), and in what steps.
const WALL: f32 = 40.0;
const WALL_STEP: f32 = 2.0;
/// How far from the landing the shore is looked for (m), and on how many
/// bearings.
const SHORE_LOOK: f32 = 240.0;
const SHORE_BEARINGS: u32 = 48;

/// The world's stone, and how its stands' trees are named.
const BOULDER: &str = "boulder";
const STAND: &str = "tree_scatter_";

/// One place a sound comes from.
#[derive(Clone, Copy, Debug)]
struct Spot {
    at: [f32; 2],
    /// Radians about +Y.
    yaw: f32,
}

/// A world's ground as the sounds are sited on it.
struct Site<'a> {
    probe: &'a TerrainProbe,
    landing: [f32; 2],
    /// Discs no carrier stands in: the middle, and how far round it.
    kept: Vec<([f32; 2], f32)>,
    /// Where the water begins on each bearing from the landing, nearest
    /// first: the point, and how far off it is.
    shores: Vec<([f32; 2], f32)>,
}

impl<'a> Site<'a> {
    fn of(record: &RoomRecord, probe: &'a TerrainProbe) -> Self {
        let landing = record
            .default_landing
            .as_ref()
            .map_or([0.0; 2], |landing| landing.pos.0);
        // The record's own places, before the full map has walked any: what
        // the seed can know, and every peer alike.
        let mut kept: Vec<_> =
            crate::grounds::keep_off::kept_ground(record, &crate::grounds::keep_off::AsWritten)
                .into_iter()
                .map(|(x, z, square)| ([x, z], square.sqrt()))
                .collect();
        // A lake's own rectangle: the probe reads its floor as dry land.
        let layers = crate::pds::room::water::terrain_layers(record);
        let half = probe.half_extent();
        kept.extend(
            layers
                .iter()
                .filter(|layer| layer.scale.x < 1.0 || layer.scale.z < 1.0)
                .map(|layer| {
                    let reach = layer.scale.x.max(layer.scale.z) * half;
                    ([layer.translation.x, layer.translation.z], reach)
                }),
        );
        let mut site = Self {
            probe,
            landing,
            kept,
            shores: Vec::new(),
        };
        site.shores = site.find_shores();
        site
    }

    fn inside(&self, [x, z]: [f32; 2]) -> bool {
        let edge = self.probe.half_extent() - self.probe.cell_size();
        x.abs() <= edge && z.abs() <= edge
    }

    fn off_landing(&self, bearing: f32, away: f32) -> [f32; 2] {
        [
            self.landing[0] + libm::cosf(bearing) * away,
            self.landing[1] + libm::sinf(bearing) * away,
        ]
    }

    fn find_shores(&self) -> Vec<([f32; 2], f32)> {
        let water = self.probe.water_y();
        // Half a cell at a time out to the water.
        let step = self.probe.cell_size() * 0.5;
        let mut shores = Vec::new();
        for k in 0..SHORE_BEARINGS {
            let bearing = k as f32 * std::f32::consts::TAU / SHORE_BEARINGS as f32;
            let mut away = step;
            while away <= SHORE_LOOK {
                let at = self.off_landing(bearing, away);
                if !self.inside(at) {
                    break;
                }
                if self.probe.height_between(at) < water {
                    // Half a step back: at the water's edge, not in it.
                    let back = away - step * 0.5;
                    shores.push((self.off_landing(bearing, back), back));
                    break;
                }
                away += step;
            }
        }
        // Equal distances keep the order of their bearings, as every peer's
        // do.
        shores.sort_by(|a, b| a.1.total_cmp(&b.1));
        shores
    }

    /// Whether a carrier that keeps `ground` metres round it may stand at
    /// `at`, on ground no steeper than `steepest`.
    fn takes(&self, at: [f32; 2], ground: f32, steepest: f32) -> bool {
        self.inside(at)
            && self.probe.height_between(at) >= self.probe.water_y() + FREEBOARD
            && self.probe.slope_at(at) <= steepest
            && self.kept.iter().all(|&(middle, round)| {
                let (dx, dz) = (at[0] - middle[0], at[1] - middle[1]);
                let least = round + ground;
                dx * dx + dz * dz >= least * least
            })
    }

    /// A spot at `wild`'s distance from the landing, on the next bearing
    /// that has room for it.
    fn on_the_land(&self, wild: &Wild, bearing: &mut f32, rng: &mut ChaCha8Rng) -> Option<Spot> {
        let steepest = if wild.perch == Perch::Tree {
            TREE_SLOPE
        } else {
            STONE_SLOPE
        };
        for _ in 0..TRIES {
            *bearing += NEXT_BEARING;
            let away = range_f32(rng, wild.away.0, wild.away.1);
            let spot = turned(rng, self.off_landing(*bearing, away));
            if self.takes(spot.at, ground_of(wild.perch), steepest) {
                return Some(spot);
            }
        }
        None
    }

    /// The next place along the shore for `wild`: the nearest within its
    /// distance that is not beside one it already has. Where the shore is
    /// built on - a quay, a street along it - its stone lies in the water
    /// before it ([`Self::before_the_wall`]).
    fn at_the_water(&self, wild: &Wild, taken: &[Spot], rng: &mut ChaCha8Rng) -> Option<Spot> {
        let spot = turned(rng, [0.0; 2]);
        self.shores
            .iter()
            .filter(|&&(_, away)| (wild.away.0..=wild.away.1).contains(&away))
            .filter(|&&(at, _)| {
                taken.iter().all(|spot| {
                    let (dx, dz) = (at[0] - spot.at[0], at[1] - spot.at[1]);
                    dx * dx + dz * dz >= SHORE_APART * SHORE_APART
                })
            })
            .find_map(|&(at, away)| self.before_the_wall(at, away))
            .map(|at| Spot { at, ..spot })
    }

    /// The shore's point `at`, `away` metres from the landing, or where that
    /// is ground something keeps, the first free one farther out on the same
    /// bearing. `None` where all of [`WALL`] is kept.
    fn before_the_wall(&self, at: [f32; 2], away: f32) -> Option<[f32; 2]> {
        let out = [
            (at[0] - self.landing[0]) / away,
            (at[1] - self.landing[1]) / away,
        ];
        let steps = (WALL / WALL_STEP) as usize;
        (0..=steps)
            .map(|k| {
                let far = k as f32 * WALL_STEP;
                [at[0] + out[0] * far, at[1] + out[1] * far]
            })
            .find(|&p| {
                self.inside(p)
                    && self.kept.iter().all(|&(middle, round)| {
                        let (dx, dz) = (p[0] - middle[0], p[1] - middle[1]);
                        let least = round + STONE_GROUND;
                        dx * dx + dz * dz >= least * least
                    })
            })
    }
}

fn ground_of(perch: Perch) -> f32 {
    if perch == Perch::Tree {
        TREE_GROUND
    } else {
        STONE_GROUND
    }
}

fn turned(rng: &mut ChaCha8Rng, at: [f32; 2]) -> Spot {
    Spot {
        at,
        yaw: range_f32(rng, 0.0, std::f32::consts::TAU),
    }
}

/// The most a world may weigh with its sounds in it, and with its player
/// (bytes). All of a world is sent to its visitors in one piece at every
/// change, and past this it goes packed, and less often (#2144): a few seeds
/// in a thousand were heavy enough for their sounds to push them over. What
/// lies between is the owner's to build with.
const WORLD_WITH_SOUNDS: usize = MAX_RELIABLE_PAYLOAD_BYTES - 50 * 1024;
const WORLD_WITH_MUSIC: usize = MAX_RELIABLE_PAYLOAD_BYTES - 100 * 1024;
/// What one placement weighs, at the most.
const PLACED: usize = 400;

/// What a world weighs while its sounds are given to it (bytes).
struct Weight(usize);

impl Weight {
    fn of(record: &RoomRecord) -> Self {
        Self(serialized_record_bytes(record).unwrap_or(usize::MAX))
    }

    /// Whether the world may have `thing` as well and weigh no more than
    /// `most`; it is counted in if so.
    fn takes<T: serde::Serialize>(&mut self, thing: &T, places: usize, most: usize) -> bool {
        let bytes = serialized_record_bytes(thing).unwrap_or(usize::MAX);
        let with = self.0.saturating_add(bytes).saturating_add(places * PLACED);
        let takes = with <= most;
        if takes {
            self.0 = with;
        }
        takes
    }
}

/// Give the seeded world `record` all that is heard in it: its nature, and
/// what the people of the place `plan` do and play. `how` it is: the mood it
/// stands in, and how lively it is, `0..1`.
pub(super) fn all_sounds(
    record: &mut RoomRecord,
    probe: &TerrainProbe,
    plan: &SettlementPlan,
    scene: &SceneCharacter,
    seed: u64,
    how: (Mood, f32),
) {
    let houses = houses(record, plan);
    sounds_of(record, probe, houses, scene, seed, how);
}

/// The sounds of nature, and those of the people of `houses`.
fn sounds_of(
    record: &mut RoomRecord,
    probe: &TerrainProbe,
    houses: Vec<House>,
    scene: &SceneCharacter,
    seed: u64,
    (mood, lively): (Mood, f32),
) {
    let mut site = Site::of(record, probe);
    // Without what it remembers of its making, which it has not yet when it
    // is given its first sounds: the same ones fit in later.
    let grown = record.grown.take();
    let mut weight = Weight::of(record);
    record.grown = grown;
    wild_sounds(record, &mut site, &mut weight, scene, seed, mood);
    let played = played_by(scene, seed, mood, lively);
    people_sounds(
        record,
        &mut site,
        &mut weight,
        houses,
        scene.theme,
        played,
        seed,
    );
}

/// What the people of a place play and do: of a quiet one no music, and long
/// rests between; of a lively one short ones.
fn played_by(scene: &SceneCharacter, seed: u64, mood: Mood, lively: f32) -> Vec<Played> {
    /// How lively a place is at the least that has a player.
    const PLAYER: f32 = 0.2;
    let rests = 1.7 - 1.4 * lively;
    let mut played = people::of(scene, seed, mood);
    played.retain(|played| !played.music || lively >= PLAYER);
    for played in &mut played {
        played.rest = (played.rest.0 * rests, played.rest.1 * rests);
    }
    played
}

/// One of the place's own buildings: the name of its generator, and what
/// is known of it.
type House = (String, SettlementMember);

/// The buildings of `plan` that stand in `record`, under the names the build
/// gives them.
fn houses(record: &RoomRecord, plan: &SettlementPlan) -> Vec<House> {
    let mut houses = Vec::new();
    for (ci, cluster) in plan.clusters.iter().enumerate() {
        let landmark = cluster.landmark.iter().map(|member| {
            let name = match ci {
                0 => "landmark".to_string(),
                _ => format!("landmark_{ci}"),
            };
            (name, *member)
        });
        let secondaries = cluster.secondaries.iter().enumerate().map(|(i, member)| {
            let name = match ci {
                0 => format!("settlement_secondary_{i}"),
                _ => format!("settlement_c{ci}_secondary_{i}"),
            };
            (name, *member)
        });
        houses.extend(
            landmark
                .chain(secondaries)
                .filter(|(name, _)| record.generators.contains_key(name)),
        );
    }
    houses
}

/// The seeded buildings that stand in a saved world, the landmark first, and
/// the theme they are of.
///
/// Its owner may have moved them, and the seed may say another place today
/// than when the world was saved, so neither is asked: each is known by how
/// it is built, among the entries of the Catalogue - those of `theme` first,
/// and the others where the landmark is none of them. One nobody knows, a
/// ruin say, still stands there, and can carry a sound that asks for no
/// house in particular. `guests` are another people who may have built the
/// landmark ([`super::strange`]): the place is of its theme all the same.
fn standing_houses(
    record: &RoomRecord,
    did: &str,
    theme: ThemeArchetype,
    guests: Option<ThemeArchetype>,
) -> (ThemeArchetype, Vec<House>) {
    let mut found: Vec<(&String, &Generator, SettlementMember)> = record
        .placements
        .iter()
        .filter_map(|placement| {
            let Placement::Absolute {
                generator_ref,
                transform,
                avoid_water_clearance,
                ..
            } = placement
            else {
                return None;
            };
            let named = generator_ref.starts_with("landmark")
                || generator_ref.starts_with("settlement_") && generator_ref.contains("secondary_");
            let (name, tree) = record.generators.get_key_value(generator_ref)?;
            let [x, _, z] = transform.translation.0;
            let [_, y, _, w] = transform.rotation.0;
            named.then_some((
                name,
                tree,
                SettlementMember {
                    slug: "",
                    offset: [x, z],
                    yaw_rad: 2.0 * libm::atan2f(y, w),
                    scale: 1.0,
                    grammar_seed: 0,
                    clearance: avoid_water_clearance.0,
                },
            ))
        })
        .collect();
    found.sort_by_key(|(name, ..)| name.as_str());
    let kit = |theme| -> Vec<(&'static str, Generator)> {
        [StructureRole::Landmark, StructureRole::Secondary]
            .into_iter()
            .flat_map(|role| entries_for(theme, role))
            .map(|entry| (entry.slug(), entry.build(did)))
            .collect()
    };
    let known = |kit: &[(&'static str, Generator)], tree: &Generator| {
        kit.iter()
            .find(|(_, built)| built_alike(built, tree))
            .map(|&(slug, _)| slug)
    };
    let landmark = found
        .iter()
        .find(|(name, ..)| name.as_str() == "landmark")
        .map(|&(_, tree, _)| tree);
    let others = ThemeArchetype::ALL.into_iter().filter(|&t| t != theme);
    let (theme, kit) = std::iter::once(theme)
        .chain(others)
        .map(|other| {
            let mut kits = kit(other);
            kits.extend(guests.filter(|_| other == theme).into_iter().flat_map(kit));
            (other, kits)
        })
        .find(|(_, kit)| landmark.is_none_or(|tree| known(kit, tree).is_some()))
        .unwrap_or_else(|| (theme, kit(theme)));
    let houses = found
        .into_iter()
        .map(|(name, tree, mut member)| {
            member.slug = known(&kit, tree).unwrap_or_default();
            (name.clone(), member)
        })
        .collect();
    (theme, houses)
}

/// Whether two trees have the same parts in the same order, whatever their
/// sizes and colours - and what a grammar grows, the same grammar.
fn built_alike(a: &Generator, b: &Generator) -> bool {
    let kind = match (&a.kind, &b.kind) {
        (
            GeneratorKind::Shape {
                grammar_source: a, ..
            },
            GeneratorKind::Shape {
                grammar_source: b, ..
            },
        ) => a == b,
        (a, b) => std::mem::discriminant(a) == std::mem::discriminant(b),
    };
    kind && a.children.len() == b.children.len()
        && a.children
            .iter()
            .zip(&b.children)
            .all(|(a, b)| built_alike(a, b))
}

/// Those of `houses` `played` may sound from, the fittest first.
fn homes(played: &Played, houses: &[House]) -> Vec<House> {
    if played.homes.is_empty() {
        return houses.to_vec();
    }
    let of = |home: &&'static str| {
        let home = *home;
        houses.iter().filter(move |(_, m)| m.slug == home).cloned()
    };
    played.homes.iter().flat_map(of).collect()
}

/// How far from the landing a building may stand to be given a sound (m): a
/// tune carries some 200.
const NEIGHBOURS: f32 = 190.0;

/// Give the settlement, whose buildings are `free`, `all` its people play
/// and do, set down by `seed`.
///
/// A sound of work is the building's own, and a building has one before any
/// has two. A player has a bench by the front of theirs: a tune's notes are
/// up to 67 KB, a big house fills its own record nearly to the brim, and an
/// owner may want the one without the other.
fn people_sounds(
    record: &mut RoomRecord,
    site: &mut Site,
    weight: &mut Weight,
    mut free: Vec<House>,
    theme: ThemeArchetype,
    all: Vec<Played>,
    seed: u64,
) {
    // Who lives past hearing is heard by nobody who arrives.
    free.retain(|(_, house)| {
        crate::room::paths::distance2(house.offset, site.landing) < NEIGHBOURS * NEIGHBOURS
    });
    let mut taken: Vec<House> = Vec::new();
    let mut rng = ChaCha8Rng::seed_from_u64(seed ^ BENCH_STREAM_SALT);
    for played in all {
        if played.music {
            // Before any other house rather than nowhere, or by a street.
            let spot = homes(&played, &free)
                .iter()
                .chain(&free)
                .find_map(|(_, member)| site.by_the_front(member, &mut rng))
                .or_else(|| site.by_a_street(record));
            let mut bench = a_bench(theme);
            give(&mut bench, &played);
            if let Some(spot) = spot
                && weight.takes(&bench, 1, WORLD_WITH_MUSIC)
            {
                let name = format!("{PREFIX}{}", played.name);
                record.generators.insert(name.clone(), bench);
                record.placements.push(standing(&name, &spot, 0.0));
            }
            continue;
        }
        let audio = SovereignAudioConfig::from_sequence(&played.recipe);
        if !weight.takes(&audio, 0, WORLD_WITH_SOUNDS) {
            continue;
        }
        let mut tried = homes(&played, &free);
        // One that belongs to one house alone goes where another is: the
        // talk in the saloon with the creak of its sign.
        if !played.homes.is_empty() {
            tried.extend(homes(&played, &taken));
        }
        let home = tried.into_iter().find(|(name, _)| {
            let house = record.generators.get_mut(name);
            house.is_some_and(|house| give_if_it_fits(house, &played))
        });
        if let Some(home) = home {
            free.retain(|(name, _)| *name != home.0);
            taken.push(home);
        }
    }
}

/// `part` sounds as `played` does.
fn give(part: &mut Generator, played: &Played) {
    part.audio = SovereignAudioConfig::from_sequence(&played.recipe);
    part.sound = Some(SoundCarry::reaching(played.reach).resting(played.rest.0, played.rest.1));
}

/// What is published round a building's own bytes, at the most: its name and
/// its type.
const WRAPPER: usize = 160;

/// Give the building `house` the sound `played`, and say so; one whose
/// record has no room for it stays as it was.
fn give_if_it_fits(house: &mut Generator, played: &Played) -> bool {
    let mut sounding = house.clone();
    let Some(part) = first_silent(&mut sounding) else {
        return false;
    };
    give(part, played);
    let fits = serialized_record_bytes(&sounding)
        .is_some_and(|bytes| bytes + WRAPPER <= SOFT_RECORD_BUDGET_BYTES);
    if fits {
        *house = sounding;
    }
    fits
}

/// Sub-stream salt distinct from every sibling room deriver.
const BENCH_STREAM_SALT: u64 = 0x5EA2_B000_5EA2_B000;
/// How far a bench keeps from what stands round it (m), and the steepest
/// ground it is set on (as rise over run).
const BENCH_GROUND: f32 = 1.0;
const BENCH_SLOPE: f32 = 0.3;
/// How far off the plot of its house a bench is tried (m), and how far round
/// from the middle of the front (radians), nearest first: to one side, so
/// that it leaves the door free.
const BENCH_OFF: [f32; 4] = [0.2, 1.5, 3.5, 6.0];
const BENCH_ROUND: [f32; 6] = [0.35, 0.6, 0.9, 1.3, 1.8, 2.5];

impl Site<'_> {
    /// Where a bench by the front of `house` has room, facing as it does.
    fn by_the_front(&mut self, house: &SettlementMember, rng: &mut ChaCha8Rng) -> Option<Spot> {
        // A catalogue building's front is its -Z.
        let front = libm::atan2f(-libm::cosf(house.yaw_rad), -libm::sinf(house.yaw_rad));
        let side = if unit_f32(rng) < 0.5 { 1.0 } else { -1.0 };
        for off in BENCH_OFF {
            let away = house.ground_radius() + BENCH_GROUND + off;
            for round in BENCH_ROUND {
                for side in [side, -side] {
                    let bearing = front + side * round;
                    let at = [
                        house.offset[0] + libm::cosf(bearing) * away,
                        house.offset[1] + libm::sinf(bearing) * away,
                    ];
                    if self.takes(at, BENCH_GROUND, BENCH_SLOPE) {
                        self.kept.push((at, BENCH_GROUND));
                        return Some(Spot {
                            at,
                            yaw: house.yaw_rad,
                        });
                    }
                }
            }
        }
        None
    }
}

/// How near the landing a bench by a street stands at the least, and at the
/// most (m).
const STREET_BENCH: (f32, f32) = (22.0, 150.0);

impl Site<'_> {
    /// Where a bench beside one of the streets of `record` has room, facing
    /// it: the nearest to the landing that is not at the visitor's elbow.
    fn by_a_street(&mut self, record: &RoomRecord) -> Option<Spot> {
        use crate::room::town::along;
        let terrain = crate::pds::find_terrain_config(record)?;
        let mut spots: Vec<(f32, Spot)> = Vec::new();
        let paths = &terrain.paths;
        let wide = paths.tracks.iter().map(|way| (&way.line, way.width.0));
        let lanes = paths.lines.iter().map(|line| (line, paths.width.0));
        for (line, width) in wide.chain(lanes) {
            let line: Vec<[f32; 2]> = line.iter().map(|point| point.0).collect();
            let off = width * 0.5 + BENCH_GROUND + 0.2;
            let stops = (crate::room::town::length(&line) / 3.0) as usize;
            for (stop, side) in (0..=stops).flat_map(|stop| [(stop, 1.0), (stop, -1.0)]) {
                let (on, [dx, dz]) = along(&line, stop as f32 * 3.0);
                let out = [-dz * side, dx * side];
                let at = [on[0] + out[0] * off, on[1] + out[1] * off];
                let away = crate::room::paths::distance2(at, self.landing).sqrt();
                if (STREET_BENCH.0..STREET_BENCH.1).contains(&away) {
                    let yaw = crate::room::settlement::facing([-out[0], -out[1]]);
                    spots.push((away, Spot { at, yaw }));
                }
            }
        }
        spots.sort_by(|(a, _), (b, _)| a.total_cmp(b));
        let (_, spot) = spots
            .into_iter()
            .find(|(_, spot)| self.takes(spot.at, BENCH_GROUND, BENCH_SLOPE))?;
        self.kept.push((spot.at, BENCH_GROUND));
        Some(spot)
    }
}

/// How high a bench's seat is, how long, how deep and how thick (m).
const SEAT: [f32; 4] = [0.45, 1.5, 0.36, 0.07];
/// How long its legs are (m): well into the ground, for a slope.
const LEG: f32 = 0.8;

/// The bench a player sits on: weathered wood, or steel under neon.
fn a_bench(theme: ThemeArchetype) -> Generator {
    let material = if theme == ThemeArchetype::Cyberpunk {
        SovereignMaterialSettings {
            base_color: Fp3([0.20, 0.21, 0.24]),
            metallic: Fp(0.8),
            roughness: Fp(0.45),
            ..Default::default()
        }
    } else {
        SovereignMaterialSettings {
            base_color: Fp3([0.36, 0.27, 0.18]),
            roughness: Fp(0.9),
            ..Default::default()
        }
    };
    let part = |at: [f32; 3], size: [f32; 3]| {
        let mut part = Generator::from_kind(GeneratorKind::Cuboid {
            size: Fp3(size),
            common: PrimCommon::with_material(material.clone()),
        });
        part.transform.translation = Fp3(at);
        part
    };
    let [high, long, deep, thick] = SEAT;
    let mut seat = part([0.0, high - thick * 0.5, 0.0], [long, thick, deep]);
    for side in [-1.0, 1.0] {
        let leg = [side * (long * 0.5 - 0.2), -(thick + LEG) * 0.5, 0.0];
        seat.children.push(part(leg, [0.09, LEG, deep * 0.85]));
    }
    // Whoever comes by may sit down on it (#2160).
    let mut place = Generator::from_kind(GeneratorKind::Seat(crate::pds::life::SeatParams::sit(2)));
    place.transform.translation = Fp3([0.0, thick * 0.5, 0.0]);
    seat.children.push(place);
    seat
}

/// The first part of `tree` with no sound of its own, the nearest to its
/// root: a smithy's coals keep their crackle.
fn first_silent(tree: &mut Generator) -> Option<&mut Generator> {
    let mut level = vec![tree];
    while !level.is_empty() {
        let mut next = Vec::new();
        for node in level {
            if matches!(node.audio, SovereignAudioConfig::None) {
                return Some(node);
            }
            next.extend(node.children.iter_mut());
        }
        level = next;
    }
    None
}

/// How many times over a world may be given new sounds before they come
/// round again.
const TURNS: u64 = 16;

/// The seed a world's sounds are drawn from at its `turn`th time: its own
/// at the first.
fn sound_seed(seed: u64, turn: u64) -> u64 {
    seed.wrapping_add(turn.wrapping_mul(0x9E37_79B9_7F4A_7C15))
}

/// The world whose seed is `seed` hears new sounds: a new air, new nature
/// round its landing, and new sounds of work and music at those of its
/// seeded buildings that still stand. What the owner made sound themself is
/// left as it is, and so is everything that is not a sound.
///
/// The air it has says which time this is, so a world saved with the older
/// music gets first what its seed gives today, and each time after that the
/// next.
pub fn renew(record: &mut RoomRecord, seed: u64, did: &str) {
    let berlin = record
        .geo_source
        .as_ref()
        .and_then(crate::pds::GeoSource::berlin_square);
    let scene = record.scene_of(seed);
    // The mood it stands in, which its land may have moved from the one its
    // seed drew; the seed's where its owner lets the day turn.
    let mood = berlin.is_none().then(|| {
        Mood::of(&record.environment)
            .unwrap_or_else(|| SignatureHour::from_scene(&scene, seed).mood)
    });
    let air = |turn| {
        let recipe = AmbientRecipe::from_scene_in(&scene, sound_seed(seed, turn), mood).recipe;
        // As the record reads back: the wire's grid.
        let air = SovereignAudioConfig::from_sequence(&recipe);
        crate::pds::read_back(&air).unwrap_or(air)
    };
    let turn = (0..TURNS)
        .find(|&turn| air(turn) == record.environment.ambient_audio)
        .map_or(0, |turn| (turn + 1) % TURNS);
    record.environment.ambient_audio = air(turn);

    record.placements.retain(|placement| {
        let name = placement.generator_ref();
        let stays = name.is_none_or(|name| !name.starts_with(PREFIX));
        if !stays && let Some(grown) = &mut record.grown {
            grown.unmark(placement);
        }
        stays
    });
    record
        .generators
        .retain(|name, _| !name.starts_with(PREFIX));
    // Under a name of its owner's own a sound is the owner's.
    for (name, tree) in &mut record.generators {
        if name == GULLS || name.starts_with("landmark") || name.starts_with("settlement_") {
            hush(tree, name == GULLS);
        }
    }

    // A square of Berlin has its city in place of a seeded nature.
    let Some(mood) = mood else { return };
    let Some(GeneratorKind::Terrain(terrain)) = record
        .generators
        .values()
        .map(|tree| &tree.kind)
        .find(|kind| matches!(kind, GeneratorKind::Terrain(_)))
    else {
        return;
    };
    if record.generators.len() + NEW_THINGS > crate::pds::sanitize::limits::MAX_GENERATORS
        || record.placements.len() + NEW_THINGS > crate::pds::sanitize::limits::MAX_PLACEMENTS
    {
        return;
    }
    let water = crate::pds::room::water::room_water_level(record).unwrap_or(f32::MIN);
    let probe = super::build::settlement_probe(terrain, water);
    let sound_seed = sound_seed(seed, turn);
    let recipe = match record
        .grown
        .as_ref()
        .and_then(crate::pds::GrownFrom::blueprint)
    {
        Some(crate::seeded::Blueprint::Own(recipe)) => Some(recipe),
        _ => None,
    };
    let guests = recipe.and_then(|recipe| super::strange::Strangeness::of(&recipe).guests);
    let (theme, houses) = standing_houses(record, did, scene.theme, guests);
    let scene = SceneCharacter { theme, ..scene };
    let before = record.placements.len();
    let lively = recipe.map_or(0.5, |recipe| recipe.sliders.lively);
    sounds_of(record, &probe, houses, &scene, sound_seed, (mood, lively));
    if let Some(grown) = &mut record.grown {
        for sound in record.placements.iter().skip(before) {
            grown.mark(sound);
        }
    }
}

/// The most carriers one world is given.
const NEW_THINGS: usize = 16;

/// Take the sounds a seed gave `tree` out of it: a building's, and the
/// gulls' cries.
fn hush(tree: &mut Generator, gulls: bool) {
    if gulls || people::is_seeded(&tree.audio) {
        tree.audio = SovereignAudioConfig::None;
        tree.sound = None;
    }
    for child in &mut tree.children {
        hush(child, false);
    }
}

/// Give the world `record` the natural sounds of `seed`, standing in `mood`
/// on the ground of `site`.
fn wild_sounds(
    record: &mut RoomRecord,
    site: &mut Site,
    weight: &mut Weight,
    scene: &SceneCharacter,
    seed: u64,
    mood: Mood,
) {
    let land = Land {
        shore: site.shores.first().map(|&(_, away)| away),
        gulls: record.generators.contains_key(GULLS),
    };
    let tree = a_tree(record);
    let stone = record
        .generators
        .get(BOULDER)
        .cloned()
        .unwrap_or_else(a_stone);
    let mut rng = ChaCha8Rng::seed_from_u64(seed ^ HEARD_STREAM_SALT);
    let mut bearing = range_f32(&mut rng, 0.0, std::f32::consts::TAU);
    for wild in wild::of(scene, seed, mood, land) {
        let mut carry = SoundCarry::reaching(wild.reach);
        if let Some((least, most)) = wild.rest {
            carry = carry.resting(least, most);
        }
        let audio = SovereignAudioConfig::from_sequence(&wild.recipe);
        if wild.perch == Perch::Flock {
            if let Some(flock) = record.generators.get_mut(GULLS)
                && weight.takes(&audio, 0, WORLD_WITH_SOUNDS)
            {
                flock.audio = audio;
                flock.sound = Some(carry);
            }
            continue;
        }
        let mut spots: Vec<Spot> = Vec::new();
        for _ in 0..wild.places {
            let spot = if wild.perch == Perch::Shore {
                site.at_the_water(&wild, &spots, &mut rng)
            } else {
                site.on_the_land(&wild, &mut bearing, &mut rng)
            };
            let Some(spot) = spot else { continue };
            site.kept.push((spot.at, ground_of(wild.perch)));
            spots.push(spot);
        }
        if spots.is_empty() {
            continue;
        }
        let tree = tree.as_ref().filter(|_| wild.perch == Perch::Tree);
        let mut carrier = tree.unwrap_or(&stone).clone();
        let mut sunk = 0.0;
        if tree.is_none() {
            let size = range_f32(&mut rng, STONE_SIZE.0, STONE_SIZE.1);
            crate::grown::scale_about_ground(&mut carrier, size);
            sunk = size * STONE_SINK;
        }
        carrier.audio = audio;
        carrier.sound = Some(carry);
        if !weight.takes(&carrier, spots.len(), WORLD_WITH_SOUNDS) {
            continue;
        }
        let name = format!("{PREFIX}{}", wild.name);
        record.generators.insert(name.clone(), carrier);
        let placed = spots.iter().map(|spot| standing(&name, spot, sunk));
        record.placements.extend(placed);
    }
}

/// The tree of the first stand the world has.
fn a_tree(record: &RoomRecord) -> Option<Generator> {
    record
        .generators
        .iter()
        .filter(|(name, tree)| {
            name.starts_with(STAND) && matches!(tree.kind, GeneratorKind::LSystem { .. })
        })
        .min_by_key(|(name, _)| name.as_str())
        .map(|(_, tree)| tree.clone())
}

/// A plain stone, for a world that has no boulders left.
fn a_stone() -> Generator {
    Generator::from_kind(GeneratorKind::Sphere {
        radius: Fp(0.8),
        resolution: 1,
        common: Default::default(),
    })
}

/// A sound's carrier where it stands, `sunk` metres into the ground.
fn standing(name: &str, spot: &Spot, sunk: f32) -> Placement {
    let half = spot.yaw * 0.5;
    Placement::Absolute {
        generator_ref: name.to_string(),
        transform: TransformData {
            translation: Fp3([spot.at[0], -sunk, spot.at[1]]),
            // libm's (#1132), as a settlement member's.
            rotation: Fp4([0.0, libm::sinf(half), 0.0, libm::cosf(half)]),
            scale: Fp3([1.0; 3]),
        },
        snap_to_terrain: true,
        avoid_water: false,
        avoid_water_clearance: Fp(0.0),
        seed: None,
        params: Default::default(),
        size: Default::default(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::seeded::RegionSource;

    /// Seeds nobody picked that stand on their own ground.
    fn seeds() -> impl Iterator<Item = u64> {
        (100..).filter(|&seed| RegionSource::for_seed(seed).berlin_square().is_none())
    }

    fn landing_of(record: &RoomRecord) -> [f32; 2] {
        record.default_landing.as_ref().expect("it lands").pos.0
    }

    /// Every placed carrier of a sound: its name, and where it stands.
    fn carriers(record: &RoomRecord) -> Vec<(String, [f32; 2])> {
        record
            .placements
            .iter()
            .filter_map(|placement| match placement {
                Placement::Absolute {
                    generator_ref,
                    transform,
                    ..
                } if generator_ref.starts_with(PREFIX) => {
                    let [x, _, z] = transform.translation.0;
                    Some((generator_ref.clone(), [x, z]))
                }
                _ => None,
            })
            .collect()
    }

    /// A seeded world has things to hear round its landing, near and far, on
    /// both sides - and not so many that it is a zoo.
    #[test]
    fn a_seeded_world_sounds_all_round() {
        let mut all = Vec::new();
        for seed in seeds().take(24) {
            let record = crate::build_room(seed, "did:plc:heard");
            let [x, z] = landing_of(&record);
            let carriers = carriers(&record);
            println!(
                "seed {seed}: {:?}",
                carriers
                    .iter()
                    .map(|(name, at)| format!(
                        "{} {:.0} m",
                        &name[PREFIX.len()..],
                        (at[0] - x).hypot(at[1] - z)
                    ))
                    .collect::<Vec<_>>()
            );
            for (name, at) in &carriers {
                let away = (at[0] - x).hypot(at[1] - z);
                assert!(
                    away < 245.0,
                    "seed {seed}: {name} is {away} m off, out of hearing"
                );
                let sound = &record.generators[name].sound;
                assert!(
                    sound.is_some(),
                    "seed {seed}: {name} does not say how it carries"
                );
            }
            assert!(
                carriers.len() <= 14,
                "seed {seed}: {} places sound",
                carriers.len()
            );
            all.push(carriers.len());
        }
        let few = all.iter().filter(|&&n| n < 3).count();
        assert!(few <= 1, "worlds with next to nothing to hear: {all:?}");
    }

    /// What carries a sound is a thing an older program has too: a tree or a
    /// stone, of the world's own.
    #[test]
    fn every_carrier_is_a_tree_a_stone_or_a_bench() {
        for seed in seeds().take(8) {
            let record = crate::build_room(seed, "did:plc:heard");
            let mut bench = a_bench(SceneCharacter::for_seed(seed).theme);
            bench.transform = TransformData::default();
            // As the record has been: on the wire's grid.
            let bench = crate::pds::read_back(&bench).expect("a bench can be saved");
            for (name, carrier) in &record.generators {
                if !name.starts_with(PREFIX) {
                    continue;
                }
                // Of any size: a stone is smaller than the boulders.
                let plain = |thing: &Generator| {
                    let mut plain = thing.clone();
                    plain.audio = SovereignAudioConfig::None;
                    plain.sound = None;
                    plain.transform = TransformData::default();
                    plain
                };
                let carrier = plain(carrier);
                assert!(
                    carrier == bench
                        || record
                            .generators
                            .iter()
                            .any(|(other, thing)| !other.starts_with(PREFIX)
                                && plain(thing) == carrier),
                    "seed {seed}: {name} is like nothing in its world"
                );
            }
        }
    }

    fn seeded_sound(tree: &Generator) -> bool {
        people::is_seeded(&tree.audio) || tree.children.iter().any(seeded_sound)
    }

    /// The sounds alone take no world past what its visitors can be sent:
    /// the first three seeds here were 17 to 36 KiB over it with them.
    #[test]
    fn a_heavy_world_is_not_pushed_over_by_its_sounds() {
        for seed in [3172, 3187, 3212, 4152].into_iter().chain(seeds().take(4)) {
            let record = crate::build_room(seed, "did:plc:heard");
            let bytes = serialized_record_bytes(&record).expect("it can be saved");
            let sounds = record
                .generators
                .iter()
                .any(|(name, tree)| name.starts_with(PREFIX) || seeded_sound(tree));
            println!("seed {seed}: {} KiB, sounds {sounds}", bytes / 1024);
            assert!(
                !sounds || bytes <= WORLD_WITH_SOUNDS + 1024,
                "seed {seed}: {bytes} B"
            );
        }
    }

    /// A settlement's work and music sound from it, every record of them
    /// stays within what one may weigh, and a player nearly always finds a
    /// place for the bench.
    #[test]
    fn a_settlement_sounds_from_its_buildings() {
        let (mut sounds, mut players) = (0, 0);
        let of = |seed| people::of(&SceneCharacter::own_ground(seed), seed, Mood::Day);
        let peopled = seeds().filter(|&seed| of(seed).iter().any(|played| played.music));
        for seed in peopled.take(16) {
            let record = crate::build_room(seed, "did:plc:heard");
            let mut names: Vec<&String> = record
                .generators
                .iter()
                .filter(|(_, tree)| seeded_sound(tree))
                .map(|(name, _)| name)
                .collect();
            names.sort();
            println!(
                "seed {seed}: {:?} {names:?}, {} KiB",
                SceneCharacter::for_seed(seed).theme,
                serialized_record_bytes(&record).unwrap_or_default() / 1024
            );
            assert!(names.len() <= 3, "seed {seed}: {names:?}");
            for name in &names {
                let bytes = serialized_record_bytes(&record.generators[*name]);
                let bytes = bytes.expect("it can be saved") + WRAPPER;
                assert!(
                    bytes <= SOFT_RECORD_BUDGET_BYTES,
                    "seed {seed}: {name} is {bytes} B"
                );
            }
            sounds += usize::from(!names.is_empty());
            let plays = record
                .generators
                .iter()
                .any(|(name, tree)| name.starts_with(PREFIX) && seeded_sound(tree));
            players += usize::from(plays);
        }
        println!("of 16 worlds {sounds} hear people and {players} a player");
        // The rest are too heavy for a tune, or have no level ground for it.
        assert!(players >= 12, "{players} of 16 players have a place");
    }

    /// New sounds for a world: other ones, nothing else touched, what the
    /// owner made themself kept - and a second time others again.
    #[test]
    fn new_sounds_change_the_sounds_alone() {
        fn silent(record: &RoomRecord) -> serde_json::Value {
            fn quiet(tree: &mut Generator) {
                tree.audio = SovereignAudioConfig::None;
                tree.sound = None;
                tree.children.iter_mut().for_each(quiet);
            }
            let mut record = record.clone();
            record.environment.ambient_audio = SovereignAudioConfig::None;
            record
                .placements
                .retain(|p| p.generator_ref().is_none_or(|n| !n.starts_with(PREFIX)));
            record.generators.retain(|n, _| !n.starts_with(PREFIX));
            record.generators.values_mut().for_each(quiet);
            // Its marks follow its sounds.
            record.grown = None;
            serde_json::to_value(record).expect("it can be saved")
        }
        let did = "did:plc:heard";
        let mut heard = [0, 0];
        for seed in seeds().take(10) {
            let first = crate::build_room(seed, did);
            let mut own = first.clone();
            let bell = SovereignAudioConfig::Patch {
                patch: Default::default(),
            };
            let mut mine = a_stone();
            mine.audio = bell.clone();
            own.generators.insert("my_bell".into(), mine);
            // One of the seed's own, under a name of theirs.
            let kept = first
                .generators
                .iter()
                .filter(|(name, _)| name.starts_with(PREFIX))
                .min_by_key(|(name, _)| name.as_str())
                .map(|(_, tree)| tree.clone())
                .expect("it sounds");
            own.generators.insert("my_thrush".into(), kept.clone());
            let mut second = own.clone();
            renew(&mut second, seed, did);
            assert_eq!(silent(&second), silent(&own), "seed {seed}");
            assert_eq!(second.generators["my_bell"].audio, bell, "seed {seed}");
            assert_eq!(second.generators["my_thrush"], kept, "seed {seed}");
            assert_ne!(
                second.environment.ambient_audio, first.environment.ambient_audio,
                "seed {seed}: the same air"
            );
            let mut third = second.clone();
            renew(&mut third, seed, did);
            assert_ne!(
                third.environment.ambient_audio, second.environment.ambient_audio,
                "seed {seed}: the same air again"
            );
            // A settlement that stands elsewhere than today's plan has it
            // is still heard.
            let people = |record: &RoomRecord| {
                record.generators.contains_key("landmark")
                    && record.generators.values().any(seeded_sound)
            };
            let mut moved = first.clone();
            for placement in &mut moved.placements {
                if let Placement::Absolute {
                    generator_ref,
                    transform,
                    ..
                } = placement
                    && (generator_ref.starts_with("landmark")
                        || generator_ref.starts_with("settlement_"))
                {
                    transform.translation.0[0] += 5.0;
                }
            }
            moved.environment.ambient_audio = bell.clone();
            renew(&mut moved, seed, did);
            heard[0] += usize::from(people(&first));
            heard[1] += usize::from(people(&moved));
            // An old world comes to what its seed gives today.
            let mut old = first.clone();
            old.environment.ambient_audio = bell.clone();
            renew(&mut old, seed, did);
            assert_eq!(
                old.environment.ambient_audio, first.environment.ambient_audio,
                "seed {seed}"
            );
            let mut names: Vec<_> = first.generators.keys().collect();
            let mut old_names: Vec<_> = old.generators.keys().collect();
            names.sort();
            old_names.sort();
            assert_eq!(names, old_names, "seed {seed}");
        }
        assert!(heard[0] > 0, "none of these worlds has people to hear");
        assert_eq!(heard[0], heard[1], "of today's place, and moved");
    }

    /// A world saved before its land was composed hears new air of the climate
    /// it has, which its seed drew in the way of its days (#2116).
    #[test]
    fn an_older_world_hears_the_climate_it_was_saved_with() {
        let did = "did:plc:heard";
        let seed = (0..200)
            .find(|&seed| {
                let [then, now] = [
                    SceneCharacter::suited_ground(seed),
                    SceneCharacter::own_ground(seed),
                ];
                then.biome != now.biome
                    && crate::seeded::RegionSource::for_seed(seed)
                        .berlin_square()
                        .is_none()
            })
            .expect("a seed that draws another climate today");
        let mut composed = crate::build_room(seed, did);
        let mut older = composed.clone();
        older.grown = None;
        for tree in older.generators.values_mut() {
            if let GeneratorKind::Terrain(terrain) = &mut tree.kind {
                terrain.shapes.clear();
            }
        }
        assert!(composed.is_composed() && !older.is_composed());
        assert_eq!(
            older.scene_of(seed).biome,
            SceneCharacter::suited_ground(seed).biome
        );
        for world in [&mut composed, &mut older] {
            world.environment.ambient_audio = SovereignAudioConfig::None;
            renew(world, seed, did);
        }
        assert_ne!(
            older.environment.ambient_audio,
            composed.environment.ambient_audio
        );
    }
}
