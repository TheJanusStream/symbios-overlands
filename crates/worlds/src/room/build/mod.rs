//! The DID-seeded room assembler: how a blank record becomes an inhabited
//! world.
//!
//! [`build_room`] used to live in `pds/room.rs` beside the
//! wire lexicon and the publish planner, which put a third of the terrain,
//! palette, scatter and settlement rules inside the file that defines the
//! record's serialised shape. They are different jobs with different
//! review needs: the record's shape is a compatibility contract with the
//! PDS, while this is the **determinism contract between peers** - every
//! client re-derives the same seeded room from the same DID, so a change
//! here changes what other people see standing in the same world (#1159).
//!
//! The record type has no builder of its own: it would have to ask this module,
//! which stands above it. Whoever wants a seeded world asks here.
//!
//! Nothing here decides its own values: each rule is derived by a sibling
//! module of [`crate`] (palette, terrain, atmosphere, scatters, land, town,
//! gateway, monument, audio), and these files are where those derived shapes
//! are *wired into a record*. A world is one of two kinds, and each is made
//! from top to bottom in one function that calls the same steps:
//!
//! * [`on_own_ground`]: a world composed from its [`Recipe`] - a land, a
//!   place on it, and what stands round it (#2116, #2117);
//! * [`on_berlin`]: a square of real Berlin (#1589), whose city is its
//!   settlement, planted and lit as its seed says.
//!
//! The steps: [`ground`] lays the terrain and its water, [`growth`] strews
//! plants and stones, [`place`] builds what was composed, [`arrival`] stands
//! what receives a visitor, [`air`] hangs the light, the weather and the
//! ambient sound.

mod air;
mod arrival;
mod finds;
mod ground;
mod growth;
mod place;
#[cfg(test)]
mod tests;

use std::collections::HashMap;

use geodata::GeoSquare;

pub(crate) use ground::settlement_probe;
#[cfg(test)]
pub(crate) use ground::{walking_probe, wind};
#[cfg(test)]
pub(crate) use growth::ROOM_VEGETATION_ENTITY_BUDGET;
pub(crate) use place::GULLS;
#[cfg(test)]
pub(crate) use place::build_member_generator;

use crate::pace::Pace;
use crate::pds::contact_effects::ContactEffects;
use crate::pds::generator::{Generator, Placement};
use crate::pds::room::{DefaultLanding, RoomRecord};
use crate::pds::{COLLECTION, GrownFrom};
use crate::room::climate::Climate;
use crate::room::land::{self, Land};
use crate::room::strange::Strangeness;
use crate::room::town::{self, Town, style::Style};
use crate::seeded::{Aspect, Blueprint, Quarter, Recipe, SceneCharacter};
use crate::{Atmosphere, RoomPalette, SettlementPlan, SignatureHour, TerrainProbe, TerrainShape};
use growth::Planted;

/// Zero-configuration homeworld. When a client visits a DID whose owner
/// has never saved a custom record, this builds the canonical default
/// recipe on the fly, so the world builder always has something valid to
/// compile.
///
/// Every seedable parameter is derived from the DID via `crate`,
/// so freshly-visited overlands are visibly distinct per owner without
/// requiring anyone to touch the editor. Authored records that have
/// been published to a PDS keep their stored values verbatim - the
/// seed pipeline only fills in the blank-record case here.
pub fn build_room_for_did(did: &str) -> RoomRecord {
    build_room(crate::seeded::fnv1a_64(did), did)
}

/// Build the seeded default room from a pre-computed seed - the
/// manual re-roll path. `seed` drives every derived value, its source
/// among them (#1589): a quarter of seeds draw a square of real Berlin
/// ([`crate::seeded::RegionSource`]). `did` is kept only for the
/// per-species generator builders that take the local DID.
/// [`build_room_for_did`] is exactly `build_room(fnv1a_64(did), did)`.
pub fn build_room(seed: u64, did: &str) -> RoomRecord {
    let berlin = crate::seeded::RegionSource::for_seed(seed).berlin_square();
    build_room_with_source(seed, did, berlin)
}

/// [`build_room`] on the ground `berlin` names, whatever `seed` draws: a
/// square of real Berlin, or the seed's own terrain for `None` - a re-roll
/// that keeps the room's square, or the login backdrop, which keeps to
/// the procedural.
pub fn build_room_with_source(seed: u64, did: &str, berlin: Option<GeoSquare>) -> RoomRecord {
    build_room_planned(seed, did, berlin).0
}

/// [`build_room_with_source`] with the settlement the world was planned as,
/// as its buildings were wired from it: which catalogue entry each
/// `landmark...` and `settlement_...` generator of the record was built
/// from, which the record does not say (#1910). The plan cannot be derived
/// again from the record - it was sited on the terrain's values before the
/// wire's grid (#1704). A Berlin square's plan is read for its landmark's
/// bearing alone, and none of it is wired.
pub fn build_room_planned(
    seed: u64,
    did: &str,
    berlin: Option<GeoSquare>,
) -> (RoomRecord, SettlementPlan) {
    // Nothing to wait for, so it is done at the first asking.
    futures_lite::future::block_on(in_steps(seed, did, berlin, &mut Pace::at_once()))
}

/// The world `recipe` says, on its own ground, with the settlement it was
/// planned as.
pub fn build_room_of(recipe: Recipe, did: &str) -> (RoomRecord, SettlementPlan) {
    futures_lite::future::block_on(on_own_ground(recipe, did, &mut Pace::at_once()))
}

/// [`build_room_for_did`] at a `pace`: a world made ahead of a journey is
/// made beside somebody walking, and on the web the whole of it at once was a
/// fifth of a second standing still (#2100).
pub(crate) async fn build_room_for_did_in_steps(did: &str, pace: &mut Pace) -> RoomRecord {
    let seed = crate::seeded::fnv1a_64(did);
    let berlin = crate::seeded::RegionSource::for_seed(seed).berlin_square();
    in_steps(seed, did, berlin, pace).await.0
}

/// The world `blueprint` says, at a `pace`.
pub(crate) async fn build_in_steps(blueprint: Blueprint, did: &str, pace: &mut Pace) -> RoomRecord {
    match blueprint {
        Blueprint::Own(recipe) => on_own_ground(recipe, did, pace).await.0,
        Blueprint::Berlin(Quarter { seed, square }) => on_berlin(seed, did, square, pace).await.0,
    }
}

async fn in_steps(
    seed: u64,
    did: &str,
    berlin: Option<GeoSquare>,
    pace: &mut Pace,
) -> (RoomRecord, SettlementPlan) {
    match berlin {
        Some(square) => on_berlin(seed, did, square, pace).await,
        None => on_own_ground(Recipe::for_seed(seed), did, pace).await,
    }
}

/// The seeds a world's parts are drawn from: one and the same, but for what
/// its recipe kept of another roll.
#[derive(Clone, Copy)]
struct Seeds {
    /// The shape of the ground, and what nature stood on it.
    land: u64,
    /// What people built, and its name.
    place: u64,
    /// Its colours, its plants and its stones.
    climate: u64,
    /// Its hour, its light and its weather.
    sky: u64,
    /// Its sounds and what moves.
    life: u64,
}

impl Seeds {
    fn all(seed: u64) -> Self {
        Self::of(&Recipe::for_seed(seed))
    }

    fn of(recipe: &Recipe) -> Self {
        Self {
            land: recipe.root(Aspect::Land),
            place: recipe.root(Aspect::Place),
            climate: recipe.root(Aspect::Climate),
            sky: recipe.root(Aspect::Sky),
            life: recipe.root(Aspect::Life),
        }
    }
}

/// A world while it is made: what it is drawn for, the ground it stands on,
/// and what it holds so far.
struct World<'a> {
    seeds: Seeds,
    did: &'a str,
    scene: SceneCharacter,
    /// What is strange about it: of a square of Berlin's, nothing.
    strange: Option<Strangeness>,
    /// Quiet to lively, `0..1`: how much moves and sounds in it.
    lively: f32,
    palette: RoomPalette,
    shape: TerrainShape,
    atmosphere: Atmosphere,
    /// Its signature hour (#1769) and its climate (#1770): its mood's hour,
    /// turned to its arrival once the landing stands, and its biome's weather
    /// in spells on its own timeline - no storm under a dark hour. A Berlin
    /// square has both as well (#2148).
    hour: SignatureHour,
    climate: Climate,
    /// The ground its sites are read on, as derived, before the wire's grid
    /// (#1704): what is read off it is kept in the record.
    probe: TerrainProbe,
    water_y: f32,
    generators: HashMap<String, Generator>,
    placements: Vec<Placement>,
}

/// What a composed world stands on.
struct Composed {
    recipe: Recipe,
    style: Style,
    land: Land,
}

impl Composed {
    /// What `recipe` is known for, and the land made for that.
    fn of(recipe: Recipe) -> Self {
        let style = Style::drawn(&recipe);
        let needs = land::Needs {
            place: town::reach(&recipe, &style),
            landmark: style.landmark.radius,
            perched: style.perched,
        };
        Self {
            land: land::compose(&recipe, needs),
            recipe,
            style,
        }
    }
}

/// A world laid out and not built: its land, the ground it makes, and the
/// place on it. What a person picks a new world by ([`crate::room::model`]).
pub struct Outline {
    pub recipe: Recipe,
    pub style: Style,
    pub land: Land,
    /// Its ground, the brow its visitor arrives on with it.
    pub probe: TerrainProbe,
    /// The ground without that brow, where it has one.
    pub before: Option<TerrainProbe>,
    pub town: Town,
    pub scene: SceneCharacter,
    pub palette: RoomPalette,
    pub shape: TerrainShape,
    /// The hour it stands at.
    pub hour: SignatureHour,
    pub climate: Climate,
    /// The plain colours of its four layers of ground.
    pub layers: [[f32; 3]; 4],
    /// The name it is given.
    pub name: String,
}

impl Outline {
    /// The ground its place was laid out on.
    pub fn laid_on(&self) -> &TerrainProbe {
        self.before.as_ref().unwrap_or(&self.probe)
    }
}

/// [`build_room_of`] as far as its [`Outline`].
pub fn outline(recipe: Recipe) -> Outline {
    futures_lite::future::block_on(outline_in_steps(recipe, &mut Pace::at_once()))
}

/// [`outline`] at a `pace`: in a browser it is laid out between the frames.
pub async fn outline_in_steps(recipe: Recipe, pace: &mut Pace) -> Outline {
    let composed = Composed::of(recipe);
    let scene = recipe.scene();
    let seeds = Seeds::of(&recipe);
    let (world, ..) = World::begin(seeds, "", scene, Some(&composed), pace).await;
    pace.rest().await;
    let layers = world
        .generators
        .values()
        .find_map(|generator| match &generator.kind {
            crate::pds::GeneratorKind::Terrain(terrain) => Some(&terrain.material.layers),
            _ => None,
        })
        .map(|layers| std::array::from_fn(|i| ground::plain_colour(&layers[i])))
        .unwrap_or_default();
    let (hour, climate) = (world.hour, world.climate);
    let Composed { style, land, .. } = composed;
    let town = town::plan(&recipe, &land, &world.probe, &style);
    let (probe, before) = match &town.brow {
        Some(brow) => (world.probe.shaped(&brow.shapes()), Some(world.probe)),
        None => (world.probe, None),
    };
    let hour = lit(hour, &probe, &town);
    Outline {
        town,
        before,
        name: crate::room::identity::derive(&scene, seeds.place, None).name,
        probe,
        palette: world.palette,
        shape: world.shape,
        recipe,
        style,
        land,
        scene,
        hour,
        climate,
        layers,
    }
}

/// `hour` with its light where the land lets it into `town`
/// ([`SignatureHour::lit`]): half of it on what the visitor sees first, from
/// where they stand to what they look at, and half on the houses.
fn lit(hour: SignatureHour, probe: &TerrainProbe, town: &Town) -> SignatureHour {
    /// How far before the visitor their first view is looked at (m).
    const VIEW: f32 = 160.0;
    let (from, to) = (town.arrival.at, town.arrival.toward);
    let ahead = [to[0] - from[0], to[1] - from[1]];
    let length = (ahead[0] * ahead[0] + ahead[1] * ahead[1]).sqrt().max(1.0);
    let run = length.min(VIEW);
    let mut spots: Vec<([f32; 2], f32)> = (0..6)
        .map(|k| {
            let t = run * k as f32 / 5.0 / length;
            ([from[0] + ahead[0] * t, from[1] + ahead[1] * t], 1.0)
        })
        .collect();
    let each = spots.len() as f32 / town.plots.len().max(1) as f32;
    spots.extend(town.plots.iter().map(|plot| (plot.lot.frame.at, each)));
    let view = bevy::math::Vec2::from_array(ahead);
    hour.lit(view, |toward, rise| probe.lit(&spots, toward, rise))
}

impl<'a> World<'a> {
    /// The world of `scene` with its ground laid: `composed` for it, or a
    /// square of Berlin's. With the grass that grows on it, and the ground
    /// layer that paves.
    async fn begin(
        seeds: Seeds,
        did: &'a str,
        scene: SceneCharacter,
        composed: Option<&Composed>,
        pace: &mut Pace,
    ) -> (Self, crate::room::SeededGrass, u8) {
        // A world stands at its signature hour (#1769), which takes its light
        // fields as its noon and lowers and reddens the sun itself: its
        // palette and atmosphere are derived for noon, the daylight bias's
        // own low sun left out. A square of Berlin's too (#2148): under the
        // bias's light it lay in a dusk at noon.
        let lit = SceneCharacter {
            time_of_day_bias: 0.0,
            ..scene
        };
        let strange = composed.map(|composed| composed.style.strange);
        let mut palette = RoomPalette::from_scene(&lit, seeds.climate);
        if let Some(strange) = &strange {
            strange.colour(&mut palette);
        }
        let shape = match composed {
            Some(Composed { land, .. }) => {
                TerrainShape::on_land(&scene, seeds.land, land.relief, land.quiet.sea)
            }
            None => TerrainShape::from_scene(&scene, seeds.land),
        };
        let hour = SignatureHour::from_scene(&scene, seeds.sky);
        let climate = Climate::from_scene(&scene, seeds.sky, hour.mood.is_dark());
        let laid = composed.map(|composed| (&composed.style, &composed.land));
        let (mut terrain, grass, paving) = ground::terrain(seeds, &scene, &palette, &shape, laid);
        let lively = composed.map_or(0.5, |composed| composed.recipe.sliders.lively);
        if let Some(sway) = &mut terrain.grass.sway {
            sway.0 *= ground::wind(lively);
        }
        let water_y = match composed {
            Some(Composed { land, .. }) => land.quiet.sea,
            None => shape.water_level_fraction * shape.height_scale,
        };
        pace.rest().await;
        let probe = ground::settlement_probe_in_steps(&terrain, water_y, pace).await;
        pace.rest().await;
        let mut world = Self {
            seeds,
            did,
            scene,
            strange,
            lively,
            palette,
            shape,
            atmosphere: Atmosphere::from_scene(&lit, seeds.sky),
            hour,
            climate,
            probe,
            water_y,
            generators: HashMap::new(),
            placements: Vec::new(),
        };
        world.lay_ground(terrain);
        (world, grass, paving)
    }

    /// The record of what was made: its light, its name and its banner
    /// (#1783), a Berlin square named for its borough.
    fn finish(
        &mut self,
        mut landing: Option<DefaultLanding>,
        berlin: Option<GeoSquare>,
    ) -> RoomRecord {
        let environment = self.environment(landing.as_ref());
        // The landing faces as a saved world holds it - the sanitiser wraps its
        // yaw into [0, 360) - so a world whose gate's bearing turns its landing
        // past due south writes back unchanged (#1789, a Berlin square's too).
        // Wrapped after the hour read it, which keeps the light it composed.
        if let Some(landing) = &mut landing {
            landing.yaw_deg.0 = landing.yaw_deg.0.rem_euclid(360.0);
        }
        let borough = berlin.and_then(|square| {
            let (e, n) = square.centre();
            geodata::berlin::Coverage::berlin().borough_at(e, n)
        });
        RoomRecord {
            lex_type: COLLECTION.into(),
            environment,
            generators: std::mem::take(&mut self.generators),
            placements: std::mem::take(&mut self.placements),
            // Said last, of all that stands ([`as_read_back`]).
            grown: None,
            traits: HashMap::from([(
                "base_terrain".to_string(),
                vec!["collider_heightfield".to_string(), "ground".to_string()],
            )]),
            contact_effects: ContactEffects::default(),
            default_landing: landing,
            geo_source: berlin.map(crate::pds::GeoSource::berlin),
            identity: Some(crate::room::identity::derive(
                &self.scene,
                self.seeds.place,
                borough,
            )),
            opaque_refs: std::collections::BTreeMap::new(),
            saved: Default::default(),
        }
    }
}

/// A world composed on its own ground: what it is known for first, then a
/// land made for that (#2116), the place on it (#2117), and what stands
/// round the place.
async fn on_own_ground(recipe: Recipe, did: &str, pace: &mut Pace) -> (RoomRecord, SettlementPlan) {
    let seeds = Seeds::of(&recipe);
    let scene = recipe.scene();
    let composed = Composed::of(recipe);
    let (mut world, grass, paving) = World::begin(seeds, did, scene, Some(&composed), pace).await;
    let farm = crate::room::fields::farm(scene.theme, scene.biome, scene.landform);
    let planted = Planted {
        orchard: farm.and_then(|farm| farm.orchard),
        woods: true,
    };
    let growth = world.grow(planted, &grass, pace).await;
    world.strew_particles();
    pace.rest().await;

    let Composed {
        recipe,
        style,
        land,
    } = &composed;
    let town = town::plan(recipe, land, &world.probe, style);
    if let Some(brow) = &town.brow {
        world.shape(&brow.shapes());
    }
    world.hour = lit(world.hour, &world.probe, &town);
    let court = crate::room::layout::Court::of(scene.theme, seeds.place);
    let dressed = town::dress::dress(recipe, &town, style, land, &world.probe, court);
    pace.rest().await;
    let viewpoint = dressed.viewpoint;
    let arrival = world.arrival_at(viewpoint);
    let round = world
        .site_round(
            place::Asked {
                town: &town,
                plan: &dressed.plan,
                viewpoint: &viewpoint,
                arrival: World::stood_at(&arrival),
                farm,
            },
            &growth,
            pace,
        )
        .await;
    pace.rest().await;
    world
        .build_place(&town, &dressed, &growth, recipe.wear(), pace)
        .await;
    pace.rest().await;
    let landing = world.stand_arrival(arrival);
    pace.rest().await;
    let woods = round.woods.clone();
    world.build_round(round, &town, &viewpoint, paving, growth);
    pace.rest().await;
    let water = finds::lakes(&world);
    let sited = world.hide(recipe, &town, &woods, &water, pace).await;
    pace.rest().await;
    world.play(recipe, &town, &sited);
    if let Some(place) = dressed.plan.clusters.first() {
        let trodden = town::doorways::trodden(&town, place);
        world.paint(trodden.iter().map(|line| land::points(line)));
    }
    pace.rest().await;
    world.populate(recipe, &town, &sited, &woods, &water);
    pace.rest().await;

    // What sounds round the landing, each where it belongs, now that all
    // that stands is placed.
    let mut record = world.finish(landing, None);
    crate::room::heard::all_sounds(
        &mut record,
        &world.probe,
        &dressed.plan,
        &scene,
        seeds.life,
        (world.hour.mood, recipe.sliders.lively),
    );
    pace.rest().await;
    (as_read_back(record, Blueprint::Own(*recipe)), dressed.plan)
}

/// How far off a Berlin world's visitor can make out houses (m): nearer ones
/// hide those behind them.
const IN_SIGHT_M: i32 = 400;

/// A square of real Berlin (owner, 2026-10-09): the city is the settlement.
/// Its buildings, seeded in the world's theme (#1647), stand where the
/// seeded settlement would have, its churches and museums the landmarks, and
/// what its seed would draw on its own ground is not asked: its scene is the
/// even draw (#1772). The gateway and the owner's monument stand near the
/// square's middle, to either side of what a visitor sees, who looks across
/// it at the city ([`crate::GatewaySpot::beside_view`]); the stands of trees
/// and rocks and the ground cover keep to Berlin's parks and woods.
async fn on_berlin(
    seed: u64,
    did: &str,
    square: GeoSquare,
    pace: &mut Pace,
) -> (RoomRecord, SettlementPlan) {
    let scene = SceneCharacter::even(seed);
    let (mut world, grass, _) = World::begin(Seeds::all(seed), did, scene, None, pace).await;
    world.grow(Planted::default(), &grass, pace).await;
    world.strew_particles();
    pace.rest().await;
    // Towards the houses where they stand to one side of the middle (#2124),
    // else one of the sixteen winds, the seed's own (#2117). North is -z.
    let (e, n) = square.centre();
    let houses = geodata::berlin::Built::berlin().most_stand(e as i32, n as i32, IN_SIGHT_M);
    let drawn = Recipe::for_seed(seed).seed_of(Aspect::Place);
    let turn = (drawn >> 60) as f32 * std::f32::consts::TAU / 16.0;
    let way = houses.map_or([libm::sinf(turn), libm::cosf(turn)], |[east, north]| {
        [east as f32, -north as f32]
    });
    world.hour = over_the_roofs(world.hour, (e as i32, n as i32), way);
    let arrival = world.arrival_at_centre(way, crate::room::monument::gate_side(seed));
    let landing = world.stand_arrival(arrival);
    pace.rest().await;
    world.house(crate::room::dwellers::in_berlin(
        seed,
        world.scene.theme,
        way,
    ));
    let record = world.finish(landing, Some(square));
    let made_from = Blueprint::Berlin(Quarter { seed, square });
    (as_read_back(record, made_from), SettlementPlan::default())
}

/// `hour` with its light where the city lets it in (#2148), for a visitor at
/// `(e, n)` looking along `way`: a sun a few degrees up throws the shade of
/// the houses over every street, and the first view lay in it from end to
/// end. The ground is not known here, but how much of it is built on is
/// ([`geodata::berlin::Built`]): the longer the light's way under the roofs
/// and the denser the houses there, the less of it comes through.
fn over_the_roofs(hour: SignatureHour, (e, n): (i32, i32), way: [f32; 2]) -> SignatureHour {
    /// How high Berlin's roofs stand over a door (m): five storeys.
    const ROOFS: f32 = 16.0;
    /// How far light goes through ground that is all houses (m), as twelve
    /// squares were drawn: past the outskirts' houses a golden sun, into a
    /// yard between blocks of flats a high one only.
    const THROUGH: f32 = 50.0;
    /// The steps the light's way is looked at in (m).
    const STEP: f32 = 12.0;
    /// Where on the way before the visitor (m).
    const AHEAD: [f32; 4] = [0.0, 20.0, 50.0, 90.0];
    let built = geodata::berlin::Built::berlin();
    let through = |toward: [f32; 2], rise: f32| {
        let run = ROOFS / rise.max(0.05);
        let steps = libm::ceilf(run / STEP).max(1.0) as i32;
        let step = run / steps as f32;
        let of_all = AHEAD.map(|ahead| {
            let houses: f32 = (0..steps)
                .map(|k| {
                    let out = step * (k as f32 + 0.5);
                    // North is -z.
                    let east = way[0] * ahead + toward[0] * out;
                    let south = way[1] * ahead + toward[1] * out;
                    built.share(e + east as i32, n - south as i32, 25) as f32 / 100.0 * step
                })
                .sum();
            libm::expf(-houses / THROUGH)
        });
        of_all.iter().sum::<f32>() / AHEAD.len() as f32
    };
    hour.lit(bevy::math::Vec2::from_array(way), through)
}

/// The world as every peer reads it back once it is saved (#1704): every
/// float on the wire's 1/10 000 grid. Built off it, the seed's last places
/// were a different shoreline once erosion had run, and other trees, flowers
/// and tufts standing on it - so a world changed the moment its owner saved
/// it. With what it was made from, and a mark for each thing in it (#2118).
fn as_read_back(mut record: RoomRecord, made_from: Blueprint) -> RoomRecord {
    record.grown = Some(GrownFrom::new(&made_from, &record.placements));
    crate::pds::read_back(&record).unwrap_or_else(|| {
        let seed = made_from.seed();
        bevy::log::warn!("seed {seed}: the seeded world would not write; kept as derived");
        record
    })
}
