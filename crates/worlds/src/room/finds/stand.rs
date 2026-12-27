//! What stands at a place to find (#2120): a scene of a few things, a light
//! among them, and a line on a board for whoever stops and reads.
//!
//! A [`Scene`] speaks of its place - one looks *ahead* there, and comes from
//! *behind* or wherever the trail ends - and knows no theme. Its things are
//! the world's own: what its town has standing in its yards costs a copy no
//! more than a line, one or two pieces of the theme's Catalogue nobody has in
//! town are what a place is known by, and the rest is plain stone and wood
//! ([`super::made`]) in the world's colours. No scene is met twice in a world.

use super::made::{self, Coats, Small};
use super::{Find, Finds, ROOM, Spot, hollow::Through};
use crate::pds::generator::{Generator, Placement};
use crate::pds::types::{Fp, Fp3, Fp4, TransformData};
use crate::room::land::{Frame, Roll, apart, unit};
use crate::room::settlement::facing;
use crate::room::siting::TerrainProbe;
use crate::room::town::{along, length};
use crate::seeded::ThemeArchetype;
use crate::seeded::names::{FIND, SETTLEMENT_PROP};

/// What the theme's pieces that only its places to find have may weigh
/// together, in bytes of the record.
const BUDGET: usize = 20_000;

/// How far a thing is let into the ground (m): the ground of a place is made
/// even, and the drawn land is finer than what evens it.
const LET_IN: f32 = 0.06;

/// What happens at a place.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Scene {
    /// One thing that stands there by itself, and a seat before it.
    Lone,
    /// Standing stones round something.
    Ring,
    /// Lights on both sides of the way up to something.
    Avenue,
    /// Somebody lives here.
    Camp,
    /// Something was here once.
    Ruin,
    /// Something was washed up, or left.
    Wreck,
    /// A frame round the view.
    Window,
    /// A table for two.
    Table,
    /// A chair for a giant.
    Giant,
    /// A door without a house.
    Door,
    /// Steps that end in the air.
    Stairs,
    /// A row of the same thing, waiting.
    Queue,
    Cairns,
    /// A bed under the sky.
    Bed,
    /// A gate of stone round a view.
    Gate,
    /// A pool that shines.
    Pool,
    /// In a cave: crystals.
    Crystals,
    /// In a cave: what somebody hid.
    Hoard,
    /// In a cave: what somebody is afraid of, or prays to.
    Altar,
    /// In a cave: somebody lives here.
    Den,
}

impl Scene {
    const ALL: [Self; 20] = [
        Self::Lone,
        Self::Ring,
        Self::Avenue,
        Self::Camp,
        Self::Ruin,
        Self::Wreck,
        Self::Window,
        Self::Table,
        Self::Giant,
        Self::Door,
        Self::Stairs,
        Self::Queue,
        Self::Cairns,
        Self::Bed,
        Self::Gate,
        Self::Pool,
        Self::Crystals,
        Self::Hoard,
        Self::Altar,
        Self::Den,
    ];

    /// How well it suits `spot` in a world as `strange` as that.
    fn suits(self, spot: Spot, strange: f32) -> u32 {
        use Spot::*;
        let odd = (strange * 5.0) as u32;
        match (self, spot) {
            (Self::Crystals | Self::Hoard | Self::Altar | Self::Den, Cave) => 3,
            (Self::Pool, Cave) => 2,
            (_, Cave) | (Self::Crystals | Self::Hoard | Self::Altar | Self::Den, _) => 0,
            (Self::Lone, Summit | Ledge | Open) => 3,
            (Self::Lone, _) => 1,
            (Self::Ring, Open | Glade | Hollow) => 4,
            (Self::Ring, Summit | Island) => 2,
            (Self::Avenue, Open | Glade) => 3,
            (Self::Avenue, Hollow) => 2,
            (Self::Camp, Hollow | Island | Glade) => 4,
            (Self::Camp, Shore) => 2,
            (Self::Ruin, Glade | Hollow) => 4,
            (Self::Ruin, Summit | Island) => 2,
            (Self::Wreck, Shore | Island) => 5,
            (Self::Window, Ledge | Summit) => 4,
            (Self::Window, Shore) => 2,
            (Self::Table, Ledge | Island | Shore) => 1 + odd / 2,
            (Self::Table, Summit | Glade) => 1 + odd / 2,
            (Self::Giant, Open | Summit | Hollow) => odd,
            (Self::Door, Open | Ledge | Island | Glade) => odd,
            (Self::Stairs, Open | Summit | Glade | Hollow) => odd,
            (Self::Queue, Open | Shore | Hollow) => odd,
            (Self::Cairns, Summit | Ledge) => 2,
            (Self::Cairns, Shore) => 1,
            (Self::Bed, Summit | Glade | Ledge) => odd,
            (Self::Gate, Summit | Ledge | Shore | Island) => 2,
            (Self::Pool, Glade | Hollow) => 3,
            _ => 0,
        }
    }

    /// What it is called, and what the board there says.
    fn words(self, spot: Spot) -> (&'static [&'static str], &'static [&'static str]) {
        match self {
            Self::Lone => (
                &[
                    "The Old One",
                    "The Listener",
                    "The Last Post",
                    "The Watcher",
                ],
                &[
                    "It was here before the town.",
                    "It hears better than it talks.",
                    "Sit down. It likes company.",
                    "Nobody remembers carrying it up here.",
                ],
            ),
            Self::Ring => (
                &["The Dancers", "The Seven", "The Meeting", "The Round"],
                &[
                    "Count them. Then count them again.",
                    "They stand still while you look.",
                    "They were talking until you came.",
                    "The one in the middle has the word.",
                ],
            ),
            Self::Avenue => (
                &["The Long Walk", "The Procession", "The Lit Way"],
                &[
                    "Walk it slowly. That is the point of it.",
                    "Every light was lit by somebody else.",
                    "It takes as long as you need.",
                ],
            ),
            Self::Camp => (
                &[
                    "The Hideout",
                    "Nobody's Camp",
                    "The Quiet House",
                    "Far Enough",
                ],
                &[
                    "Back soon. Keep the fire going.",
                    "Whoever finds it may stay the night.",
                    "No post, no neighbours, no hurry.",
                    "I came for a day. That was a while ago.",
                ],
            ),
            Self::Ruin => (
                &["The First Town", "What Was Left", "The Old Place"],
                &[
                    "They moved to where the town is now.",
                    "The roof went first. The view stayed.",
                    "Somebody still sweeps here.",
                    "Careful. It is only holding itself up.",
                ],
            ),
            Self::Wreck => match spot {
                Spot::Island | Spot::Shore => (
                    &["The Landfall", "The Late Arrival", "High Tide"],
                    &[
                        "All of us got off. None of us left.",
                        "The sea wants it back.",
                        "She was not built for this. Nor was I.",
                    ],
                ),
                _ => (
                    &["The Late Arrival", "End of the Line"],
                    &["It got this far.", "Parts wanted. Any parts."],
                ),
            },
            Self::Window => (
                &["The Picture", "The Best Painting", "The Open Window"],
                &[
                    "It is different every day.",
                    "Please do not touch the clouds.",
                    "Stand here. A little to the left.",
                ],
            ),
            Self::Table => (
                &["Table for Two", "The Reservation", "Dinner at Eight"],
                &[
                    "Reserved. You are expected.",
                    "The other guest is a little late.",
                    "Bring somebody. Or an appetite.",
                ],
            ),
            Self::Giant => (
                &["The Big Chair", "Somebody's Seat", "Room to Think"],
                &[
                    "Please do not wake them when they are in it.",
                    "The table is in another world.",
                    "Taken. Back in a hundred years.",
                ],
            ),
            Self::Door => (
                &["The Front Door", "Please Knock", "Number Nine"],
                &[
                    "Mind the step.",
                    "Wipe your feet all the same.",
                    "The house is still on its way.",
                ],
            ),
            Self::Stairs => (
                &["The Way Up", "Half a Staircase", "Upstairs"],
                &[
                    "The rest is being delivered.",
                    "The top step has the best of the light.",
                    "They were going somewhere, once.",
                ],
            ),
            Self::Queue => (
                &["The Queue", "Next, Please", "Waiting Their Turn"],
                &[
                    "Please wait to be called.",
                    "It moved, last spring.",
                    "The end of the queue is behind you.",
                ],
            ),
            Self::Cairns => (
                &["The Three Piles", "One Stone Each", "The Walkers' Stones"],
                &[
                    "Everybody who gets here adds one.",
                    "The smallest one was first.",
                    "You are as far as anybody went.",
                ],
            ),
            Self::Bed => (
                &["The Guest Room", "Under the Stars", "The Quiet Room"],
                &[
                    "Freshly made. No checkout.",
                    "Best on a clear night.",
                    "Lie down. Look up.",
                ],
            ),
            Self::Gate => (
                &["The Moon Gate", "The Round Door", "The Eye"],
                &[
                    "Go through. It is the same on the other side, nearly.",
                    "Everything looks better from here.",
                    "Lovers walk through it hand in hand.",
                ],
            ),
            Self::Pool => (
                &["The Light Well", "The Wishing Pool", "The Warm Water"],
                &[
                    "Nobody has found the bottom.",
                    "One wish each. Say it quietly.",
                    "It glows a little more when you smile.",
                ],
            ),
            Self::Crystals => (
                &["The Glass Garden", "The Singing Cave", "The Bright Dark"],
                &[
                    "They grow when nobody looks.",
                    "Hum something. Then listen.",
                    "You could read a letter by them.",
                ],
            ),
            Self::Hoard => (
                &["The Hoard", "The Deep Pocket", "Finders Keepers"],
                &[
                    "Look all you like.",
                    "Hidden so well that I had to write this.",
                    "Half of it is yours. Guess which half.",
                ],
            ),
            Self::Altar => (
                &["The Under-Hall", "The One Below", "The Old Hall"],
                &[
                    "Lower your voice. It carries.",
                    "The lamps were burning when we found it.",
                    "It has been looking at the door for ages.",
                ],
            ),
            Self::Den => (
                &["The Hill House", "Somebody's Den", "Out of the Rain"],
                &[
                    "Wipe your feet. It is a clean cave.",
                    "The kettle is on. The kettle is always on.",
                    "Cool in summer, dry in winter, no rent.",
                ],
            ),
        }
    }
}

/// What a theme has for its places, by its Catalogue's names: what stands
/// alone, what is left of something, where one sleeps, what the water
/// brought, and what one keeps in a cave.
struct Heroes {
    lone: &'static [&'static str],
    ruin: &'static [&'static str],
    hut: &'static [&'static str],
    wreck: &'static [&'static str],
    kept: &'static [&'static str],
}

fn heroes(theme: ThemeArchetype) -> Heroes {
    use ThemeArchetype as T;
    type Some5 = [&'static [&'static str]; 5];
    let [lone, ruin, hut, wreck, kept]: Some5 = match theme {
        T::AncientClassical => [
            &["statue_plinth", "urn", "statue"],
            &["ruined_wall", "column_drum"],
            &["lean_to", "well_house"],
            &["longboat", "column_drum"],
            &["statue_plinth", "urn"],
        ],
        T::Medieval => [
            &["stone_cross", "banner_pole"],
            &["ruined_wall", "wreckage"],
            &["lean_to", "watch_post"],
            &["dinghy", "longboat"],
            &["barrel_stack", "stone_cross"],
        ],
        T::Nordic => [
            &["runestone", "banner_pole"],
            &["wreckage", "tideline_bones"],
            &["lean_to", "sod_shelter"],
            &["longboat", "tideline_bones"],
            &["runestone", "drying_rack"],
        ],
        T::FeudalJapan => [
            &["bonsai", "stone_lantern", "torii_gate"],
            &["torii_gate", "bamboo_fence"],
            &["rice_shed", "lean_to"],
            &["torii_gate", "dinghy"],
            &["bonsai", "stone_lantern"],
        ],
        T::Mesoamerican => [
            &["idol", "stela"],
            &["stela", "wreckage"],
            &["maize_granary", "lean_to"],
            &["idol", "longboat"],
            &["idol", "fire_bowl"],
        ],
        T::ModernCity => [
            &["traffic_light", "street_lamp", "statue"],
            &["wreckage", "transit_stop"],
            &["tarp_shelter", "transit_stop"],
            &["dinghy", "wreckage"],
            &["vending_machine", "statue"],
        ],
        T::Suburban => [
            &["swing_set", "mailbox"],
            &["minivan", "wreckage"],
            &["carport", "tarp_shelter"],
            &["dinghy", "beach_umbrella"],
            &["yard_junk", "vending_machine"],
        ],
        T::RuralFarmland => [
            &["scarecrow", "wind_pump"],
            &["farm_junk", "wreckage"],
            &["lean_to", "shanty"],
            &["dinghy", "farm_junk"],
            &["scarecrow", "barrel_stack"],
        ],
        T::IndustrialPark => [
            &["floodlight", "scrap_heap"],
            &["rusted_tank", "scrap_heap"],
            &["container_stack", "shanty"],
            &["shipping_containers", "rusted_tank"],
            &["crate_conveyor", "gear_pile"],
        ],
        T::CoastalResort => [
            &["beach_umbrella", "signal_mast"],
            &["boarded_shack", "tideline_bones"],
            &["bait_stand", "lifeguard_tower"],
            &["tideline_bones", "dinghy"],
            &["crab_traps", "buoy"],
        ],
        T::Roadside => [
            &["vending_machine", "fuel_pump"],
            &["boarded_shack", "wreckage"],
            &["wagon", "boarded_shack"],
            &["dinghy", "parked_car"],
            &["vending_machine", "fuel_pump"],
        ],
        T::CivicCampus => [
            &["flagpole", "statue"],
            &["wreckage", "colonnade"],
            &["bus_shelter", "tarp_shelter"],
            &["dinghy", "wreckage"],
            &["statue", "notice_board"],
        ],
        T::SportsRec => [
            &["goalpost", "pelican_bicycle", "scoreboard"],
            &["backstop", "wreckage"],
            &["players_bench", "ticket_booth"],
            &["dinghy", "goalpost"],
            &["pelican_bicycle", "scoreboard"],
        ],
        T::Cyberpunk => [
            &["busted_terminal", "vending_machine"],
            &["ewaste_pile", "wreckage"],
            &["tarp_shelter", "container_stack"],
            &["ewaste_pile", "container_stack"],
            &["busted_terminal", "neon_kiosk"],
        ],
        T::Steampunk => [
            &["gear_pile", "pressure_tank"],
            &["cog_scrap", "scrap_boiler"],
            &["wagon", "scrap_boiler"],
            &["quay_capstan", "signal_mast"],
            &["gear_pile", "pipework"],
        ],
        T::Solarpunk => [
            &["solar_panel", "beehive"],
            &["poly_tunnel", "wreckage"],
            &["poly_tunnel", "tarp_shelter"],
            &["dinghy", "water_channel"],
            &["water_channel", "beehive"],
        ],
        T::SpaceOutpost => [
            &["beacon", "airlock"],
            &["solar_wreck", "scrap_canister"],
            &["solar_wreck", "airlock"],
            &["solar_wreck", "scrap_canister"],
            &["cargo_crate", "beacon"],
        ],
        T::Fantasy => [
            &["runestone", "crystal_cluster", "mana_font"],
            &["ruined_wall", "standing_stone"],
            &["watch_post", "lean_to"],
            &["mana_font", "longboat"],
            &["spell_circle", "mana_font"],
        ],
        T::GothicHorror => [
            &["dead_tree", "stone_cross", "gargoyle"],
            &["ruined_wall", "iron_fence"],
            &["lean_to", "wagon"],
            &["gibbet_cage", "dinghy"],
            &["gargoyle", "gravestone"],
        ],
        T::AlienOrganic => [
            &["biolume_stalk", "tendril"],
            &["rot_patch", "tendril"],
            &["biolume_stalk", "egg_sac"],
            &["tendril", "rot_patch"],
            &["egg_sac", "biolume_stalk"],
        ],
        T::AlienMonolithic => [
            &["light_pylon", "monolith_shard", "glyph_arch"],
            &["dead_pylon", "glyph_rubble"],
            &["levitating_platform", "light_disc"],
            &["monolith_shard", "levitating_platform"],
            &["floating_cube", "energy_node"],
        ],
        T::PostApoc => [
            &["signal_fire", "scrap_pile"],
            &["wreckage", "burning_wreck"],
            &["shanty", "tarp_shelter"],
            &["burning_wreck", "scrap_wall"],
            &["garden_bed", "fuel_barrels"],
        ],
        T::WildWest => [
            &["wind_pump", "gibbet_cage"],
            &["wagon", "wreckage"],
            &["wagon", "lean_to"],
            &["wagon", "dinghy"],
            &["barrel_stack", "tumbleweed"],
        ],
        T::Pirate => [
            &["signal_mast", "gibbet_cage"],
            &["tideline_bones", "gibbet_cage"],
            &["shanty", "lean_to"],
            &["tideline_bones", "longboat"],
            &["quay_capstan", "rum_tuns"],
        ],
    };
    Heroes {
        lone,
        ruin,
        hut,
        wreck,
        kept,
    }
}

/// What nobody expects out here, for a strange world: any theme's.
const ODD: [&str; 8] = [
    "vending_machine",
    "traffic_light",
    "pelican_bicycle",
    "mailbox",
    "goalpost",
    "swing_set",
    "busted_terminal",
    "fuel_pump",
];

/// What a scene is made of, and what it has cost.
pub struct Stock<'a> {
    pub did: &'a str,
    pub theme: ThemeArchetype,
    pub prosperity: f32,
    pub strange: f32,
    pub coats: Coats,
    /// The things the town has already, by the Catalogue's names.
    pub has: Vec<&'static str>,
    pub generators: Vec<(String, Generator)>,
    pub placements: Vec<Placement>,
    /// Which of the town's small things stand at a place already.
    odds: Vec<&'static str>,
    left: usize,
}

/// A name ready to be placed, and how much ground it takes (m).
#[derive(Clone, Debug)]
pub struct Thing {
    pub name: String,
    pub room: f32,
}

impl<'a> Stock<'a> {
    pub fn new(
        did: &'a str,
        theme: ThemeArchetype,
        prosperity: f32,
        strange: f32,
        coats: Coats,
        has: Vec<&'static str>,
    ) -> Self {
        Self {
            did,
            theme,
            prosperity,
            strange,
            coats,
            has,
            generators: Vec::new(),
            placements: Vec::new(),
            odds: Vec::new(),
            left: BUDGET,
        }
    }

    /// The Catalogue's `slug`: the town's own, or a new one while there is
    /// room for its weight.
    fn piece(&mut self, slug: &str) -> Option<Thing> {
        let entry = crate::catalogue::by_slug(slug)?;
        let room = entry.footprint().clearance;
        if self.has.contains(&slug) {
            let name = format!("{SETTLEMENT_PROP}{slug}");
            return Some(Thing { name, room });
        }
        let name = format!("{FIND}{slug}");
        if self.generators.iter().any(|(there, _)| *there == name) {
            return Some(Thing { name, room });
        }
        let mut built = entry.build(self.did);
        let weight = serde_json::to_string(&built).map_or(usize::MAX, |text| text.len());
        if weight > self.left {
            return None;
        }
        self.left -= weight;
        crate::pds::material_finish::apply_socio_finish(&mut built, self.prosperity, 0.0);
        self.generators.push((name.clone(), built));
        Some(Thing { name, room })
    }

    /// The first of `slugs` there is room for, from a random one on.
    fn one_of(&mut self, slugs: &[&str], roll: &mut Roll) -> Option<Thing> {
        let from = roll.count(0, slugs.len().max(1) - 1);
        (0..slugs.len()).find_map(|k| self.piece(slugs[(from + k) % slugs.len()]))
    }

    /// A plain thing called `word`, built where there is none yet.
    pub fn plain(
        &mut self,
        word: &str,
        room: f32,
        build: impl FnOnce(&Coats) -> Generator,
    ) -> Thing {
        let name = format!("{FIND}{word}");
        if !self.generators.iter().any(|(there, _)| *there == name) {
            let built = build(&self.coats);
            self.generators.push((name.clone(), built));
        }
        Thing { name, room }
    }

    pub fn torch(&mut self) -> Thing {
        self.plain("light", 0.5, |coats| made::torch(2.3, coats))
    }

    fn seat(&mut self, roll: &mut Roll) -> Thing {
        self.plain("seat", 1.1, |coats| made::seat(coats, roll))
    }

    fn hearth(&mut self, roll: &mut Roll) -> Thing {
        self.plain("fire", 1.0, |coats| made::hearth(coats, roll))
    }

    /// Something small the town has in its yards, each at one place only, or
    /// stones.
    fn odd(&mut self, roll: &mut Roll) -> Thing {
        let small: Vec<&'static str> = self
            .has
            .iter()
            .copied()
            .filter(|slug| !self.odds.contains(slug))
            .filter(|slug| {
                crate::catalogue::by_slug(slug).is_some_and(|entry| {
                    (0.7..=2.2).contains(&entry.footprint().clearance)
                        && !slug.contains("stall")
                        && !slug.contains("lamp")
                })
            })
            .collect();
        if small.is_empty() || roll.chance(0.15) {
            return self.plain("cairn", 0.8, |coats| made::cairn(1.3, coats, roll));
        }
        let slug = roll.pick(&small);
        self.odds.push(slug);
        let room = crate::catalogue::by_slug(slug).map_or(1.0, |entry| entry.footprint().clearance);
        Thing {
            name: format!("{SETTLEMENT_PROP}{slug}"),
            room,
        }
    }

    fn stone(&mut self, roll: &mut Roll) -> Thing {
        self.plain("stone", 1.0, |coats| made::menhir(3.3, coats, roll))
    }
}

/// How one thing is put down.
#[derive(Clone, Copy, Debug)]
pub struct Put {
    pub at: [f32; 2],
    pub yaw: f32,
    pub scale: f32,
    /// Its height in the world, where it does not stand on the land.
    pub y: Option<f32>,
}

impl Put {
    pub fn placed(self, thing: &Thing) -> Placement {
        // libm's (#1132): a yaw is derived, and every peer writes it.
        let half = self.yaw * 0.5;
        // The town's things are as large here as they are there (#1463).
        let own = thing.name.starts_with(FIND);
        let scale = if own { self.scale } else { 1.0 };
        Placement::Absolute {
            generator_ref: thing.name.clone(),
            transform: TransformData {
                translation: Fp3([self.at[0], self.y.unwrap_or(-LET_IN), self.at[1]]),
                rotation: Fp4([0.0, libm::sinf(half), 0.0, libm::cosf(half)]),
                scale: Fp3([scale; 3]),
            },
            snap_to_terrain: self.y.is_none(),
            // It was sited for good: what avoids water is walked about.
            avoid_water: false,
            avoid_water_clearance: Fp(thing.room),
            seed: None,
            params: Default::default(),
            size: Default::default(),
        }
    }
}

/// The stones one walks on to a place, and the room kept round each (m): no
/// tree grows so near the last of the way that its leaves hang before one's
/// eyes, nor before what one looks at there.
const STEP: &str = "step";
const STEP_ROOM: f32 = 7.5;

/// Whether `name` is of those stones: nothing one walks round.
pub fn is_step(name: &str) -> bool {
    name.strip_prefix(FIND) == Some(STEP)
}

/// Lays a stone at each of `spots`.
fn steps(spots: &[[f32; 2]], stock: &mut Stock, roll: &mut Roll) {
    let step = stock.plain(STEP, STEP_ROOM, |coats| made::step(coats, roll));
    for &at in spots {
        let put = Put {
            at,
            yaw: roll.between(0.0, 6.0),
            scale: 1.0,
            y: None,
        };
        stock.placements.push(put.placed(&step));
    }
}

/// The stones of the way to `find`, and of the view from it.
fn way_in(find: &Find) -> Vec<[f32; 2]> {
    let long = length(&find.way);
    // In a cave one's way ends at its mouth.
    let (from, ahead) = match &find.cave {
        Some(cave) => (3.0, Some((cave.mouth, find.back))),
        None => (ROOM + 1.0, None),
    };
    let mut spots: Vec<[f32; 2]> = [0.0, 8.0, 16.0]
        .into_iter()
        .map(|off| long - from - off)
        .filter(|&down| down > 20.0)
        .map(|down| along(&find.way, down).0)
        // A tunnel is one long step of the way.
        .filter(|&p| find.way.iter().any(|&q| apart(p, q) < 4.0))
        .collect();
    let view = ahead.unwrap_or((find.at, find.view));
    for off in [11.0, 19.0] {
        spots.push([view.0[0] + view.1[0] * off, view.0[1] + view.1[1] * off]);
    }
    spots
}

/// A light low enough for a tunnel's wall.
fn low_light(stock: &mut Stock) -> Thing {
    stock.plain("lamp", 0.5, |coats| made::torch(1.75, coats))
}

/// A place while it is furnished.
struct Set<'s, 'a> {
    stock: &'s mut Stock<'a>,
    frame: Frame,
    /// The height of its floor, in a cave.
    floor: Option<f32>,
}

impl Set<'_, '_> {
    /// `thing` at `at` of its frame, its front turned `turn` from what one
    /// looks at there.
    fn put(&mut self, thing: &Thing, at: [f32; 2], turn: f32, scale: f32) {
        let put = Put {
            at: self.frame.out(at),
            yaw: self.frame.yaw() + turn,
            scale,
            y: self.floor,
        };
        self.stock.placements.push(put.placed(thing));
    }

    /// `thing` on steps of stone at `at` of its frame.
    fn raised(&mut self, thing: &Thing, at: [f32; 2], turn: f32) {
        let steps = self
            .stock
            .plain("steps", 3.0, |coats| made::dais(3.0, coats));
        self.put(&steps, at, 0.0, 1.0);
        self.put(thing, at, turn, 1.0);
        let up = self.floor.map_or(made::DAIS, |floor| floor + made::DAIS);
        if let Some(Placement::Absolute { transform, .. }) = self.stock.placements.last_mut() {
            transform.translation.0[1] = up - 0.02;
        }
    }

    /// `thing` at `at` of its frame, its front to the place's middle.
    fn inward(&mut self, thing: &Thing, at: [f32; 2]) {
        let world = self.frame.out(at);
        let middle = self.frame.at;
        let yaw = facing(unit([middle[0] - world[0], middle[1] - world[1]]));
        let y = self.floor;
        self.stock.placements.push(
            Put {
                at: world,
                yaw,
                scale: 1.0,
                y,
            }
            .placed(thing),
        );
    }
}

/// A point `r` metres out at `share` of the round, from ahead on.
fn round(share: f32, r: f32) -> [f32; 2] {
    let turn = share * std::f32::consts::TAU;
    [r * libm::sinf(turn), -r * libm::cosf(turn)]
}

/// A place as it is known.
#[derive(Clone, Copy, Debug)]
pub struct Known {
    pub name: &'static str,
    pub scene: Scene,
}

/// Furnishes all of `finds`: what each is called, in their order.
pub fn furnish(
    finds: &Finds,
    probe: &TerrainProbe,
    stock: &mut Stock,
    roll: &mut Roll,
) -> Vec<Known> {
    let mut known: Vec<Known> = Vec::new();
    let mut smalls = Small::ALL;
    for k in (1..smalls.len()).rev() {
        smalls.swap(k, roll.count(0, k));
    }
    for find in &finds.finds {
        let left: Vec<Scene> = Scene::ALL
            .into_iter()
            .filter(|scene| known.iter().all(|k| k.scene != *scene))
            .collect();
        let strange = stock.strange;
        let scene = roll
            .weighted(&left, |scene| scene.suits(find.spot, strange))
            .unwrap_or(Scene::Cairns);
        let (names, lines) = scene.words(find.spot);
        let name = roll.pick(names);
        let line = roll.pick(lines);
        let from = stock.placements.len();
        place(find, scene, stock, roll);
        note(find, name, line, known.len(), stock);
        if find.cave.is_none() {
            // As tall as it needs to be to find the way to it.
            if !matches!(scene, Scene::Giant | Scene::Stairs) {
                let mast = stock.plain("mast", 1.1, made::mast);
                aside(find, from, &mast, [0.14, 0.86, 0.2, 0.8], stock, roll);
            }
        }
        let small = smalls[known.len() % smalls.len()];
        let thing = stock.plain(small.word(), 0.7, |coats| small.build(coats, roll));
        aside(find, from, &thing, [0.3, 0.7, 0.36, 0.64], stock, roll);
        let spots: Vec<[f32; 2]> = way_in(find)
            .into_iter()
            .filter(|&p| probe.height_between(p) > probe.water_y() + 0.3)
            .collect();
        steps(&spots, stock, roll);
        known.push(Known { name, scene });
    }
    if let Some(through) = &finds.through {
        lights(through, stock);
        let mouths = through.ends.iter().zip([-1.0, 1.0]);
        let spots: Vec<[f32; 2]> = mouths
            .flat_map(|(end, way)| {
                let [rx, rz] = through.run().map(|v| v * way);
                [6.0, 14.0].map(|off| [end.at[0] + rx * off, end.at[1] + rz * off])
            })
            .collect();
        steps(&spots, stock, roll);
    }
    posts(finds, &known, probe, stock);
    known
}

/// Stands `thing` at the edge of the place at `find`, at that of `shares` of
/// the round, from what one looks at on, where there is most room between
/// what was put there since `from`.
fn aside(
    find: &Find,
    from: usize,
    thing: &Thing,
    shares: [f32; 4],
    stock: &mut Stock,
    roll: &mut Roll,
) {
    let frame = Frame::new(find.at, find.view);
    let r = find.cave.as_ref().map_or(5.7, |cave| cave.hall - 1.3);
    let room = |at: [f32; 2]| {
        let there = stock.placements[from..].iter().filter_map(|placement| {
            let Placement::Absolute {
                transform,
                avoid_water_clearance,
                ..
            } = placement
            else {
                return None;
            };
            let [x, _, z] = transform.translation.0;
            let wide = avoid_water_clearance.0 * transform.scale.0[0];
            Some(apart([x, z], at) - wide)
        });
        // Nor on the way in.
        let way = [find.at[0] + find.back[0] * r, find.at[1] + find.back[1] * r];
        there.fold(apart(way, at) - 2.4, f32::min)
    };
    let best = shares
        .into_iter()
        .map(|share| frame.out(round(share + roll.near(0.0, 0.03), r)))
        .map(|at| (room(at), at))
        .max_by(|a, b| a.0.total_cmp(&b.0));
    let Some((_, at)) = best else {
        return;
    };
    let put = Put {
        at,
        yaw: facing(unit([find.at[0] - at[0], find.at[1] - at[1]])),
        scale: 1.0,
        y: find.cave.as_ref().map(|cave| cave.floor),
    };
    stock.placements.push(put.placed(thing));
}

/// The board of a place: beside where the trail ends, its words to whoever
/// comes.
fn note(find: &Find, name: &str, line: &str, k: usize, stock: &mut Stock) {
    let words = format!("{name}\n\n{line}");
    let board = stock.plain(&format!("note_{k}"), 0.8, |coats| {
        made::board(&words, [1.05, 0.66], coats)
    });
    let out = find.cave.as_ref().map_or(4.4, |cave| cave.hall - 1.4);
    let side = if find.cave.is_some() { 2.6 } else { 3.2 };
    let [bx, bz] = find.back;
    let at = [
        find.at[0] + bx * out - bz * side,
        find.at[1] + bz * out + bx * side,
    ];
    // To be read from the last steps of the way.
    let reader = [find.at[0] + bx * 11.0, find.at[1] + bz * 11.0];
    let to = match find.cave {
        Some(_) => find.back,
        None => unit([reader[0] - at[0], reader[1] - at[1]]),
    };
    let put = Put {
        at,
        yaw: facing(to),
        scale: 1.0,
        y: find.cave.as_ref().map(|cave| cave.floor),
    };
    stock.placements.push(put.placed(&board));
}

/// A light every few steps through a tunnel, now left, now right, and one
/// outside each mouth.
fn lights(through: &Through, stock: &mut Stock) {
    let torch = low_light(stock);
    let long = through.long();
    let count = (long / 9.0) as usize;
    let yaw = facing(through.run());
    for k in 1..count {
        let side = if k % 2 == 0 { 1.0 } else { -1.0 };
        let [x, y, z] = through.point(long * k as f32 / count as f32 - 2.0, side * 1.85);
        let put = Put {
            at: [x, z],
            yaw,
            scale: 0.9,
            y: Some(y),
        };
        stock.placements.push(put.placed(&torch));
    }
    for (end, way) in through.ends.iter().zip([-1.0, 1.0]) {
        let [rx, rz] = through.run().map(|v| v * way);
        for side in [-1.0, 1.0] {
            let at = [
                end.at[0] - rx * 0.6 - rz * 3.6 * side,
                end.at[1] - rz * 0.6 + rx * 3.6 * side,
            ];
            let put = Put {
                at,
                yaw,
                scale: 1.0,
                y: None,
            };
            stock.placements.push(put.placed(&torch));
        }
    }
}

/// A finger post where the way to a place leaves the town's own, or the way
/// to the one before.
fn posts(finds: &Finds, known: &[Known], probe: &TerrainProbe, stock: &mut Stock) {
    for (k, known) in known.iter().enumerate() {
        // A few steps down its trail, beside it.
        let Some((a, b)) = leaves(finds, k) else {
            continue;
        };
        if probe.height_between(a) < probe.water_y() + 0.3 {
            continue;
        }
        let run = unit([b[0] - a[0], b[1] - a[1]]);
        let post = stock.plain(&format!("post_{k}"), 0.5, |coats| {
            made::finger_post(known.name, coats)
        });
        let at = [a[0] - run[1] * 2.1, a[1] + run[0] * 2.1];
        // Its board points along +X: a yaw takes +X to (cos, -sin).
        let yaw = libm::atan2f(-run[1], run[0]);
        let put = Put {
            at,
            yaw,
            scale: 1.0,
            y: None,
        };
        stock.placements.push(put.placed(&post));
    }
}

/// Where the way to place `k` leaves every way before it, and a point
/// further on.
fn leaves(finds: &Finds, k: usize) -> Option<([f32; 2], [f32; 2])> {
    let way = &finds.finds[k].way;
    let off = |p: [f32; 2]| {
        finds.finds[..k]
            .iter()
            .flat_map(|find| &find.way)
            .map(|&q| apart(p, q))
            .fold(f32::MAX, f32::min)
    };
    // Nor in the first view of whoever arrives.
    let clear = |p: [f32; 2]| off(p) > 6.0 && apart(p, finds.arrival) > 20.0;
    let from = (0..way.len()).find(|&n| clear(way[n]))?;
    let from = if from == 0 { 1 } else { from };
    let (a, b) = (*way.get(from)?, *way.get(from + 3)?);
    (apart(a, b) < 30.0).then_some((a, b))
}

/// Puts `scene` at `find`.
fn place(find: &Find, scene: Scene, stock: &mut Stock, roll: &mut Roll) {
    let theme = heroes(stock.theme);
    let odd = find.spot != Spot::Cave && roll.chance(stock.strange * 0.35);
    let lone = |stock: &mut Stock, roll: &mut Roll| {
        let slugs: &[&str] = if odd { &ODD } else { theme.lone };
        stock
            .one_of(slugs, roll)
            .unwrap_or_else(|| stock.stone(roll))
    };
    let mut set = Set {
        frame: Frame::new(find.at, find.view),
        floor: find.cave.as_ref().map(|cave| cave.floor),
        stock,
    };
    let half_turn = std::f32::consts::PI;
    let torch = set.stock.torch();
    // What is somebody's looks at whoever comes.
    let receives = matches!(scene, Scene::Camp | Scene::Ruin | Scene::Wreck)
        || scene == Scene::Giant && !matches!(find.spot, Spot::Summit | Spot::Ledge);
    if receives {
        set.frame = Frame::new(find.at, find.back);
    }
    match scene {
        Scene::Lone => {
            let hero = lone(set.stock, roll);
            let seat = set.stock.seat(roll);
            if hero.room < 2.0 {
                set.raised(&hero, [0.0, -1.6], half_turn);
            } else {
                set.put(&hero, [0.0, -1.6], half_turn, 1.0);
            }
            set.put(&seat, [-1.7, 3.0], 0.0, 1.0);
            for side in [-3.7, 3.7] {
                set.put(&torch, [side, -1.6], 0.0, 1.0);
            }
        }
        Scene::Ring => {
            let stone = set.stock.stone(roll);
            let middle = if roll.chance(0.5) {
                set.stock.hearth(roll)
            } else {
                lone(set.stock, roll)
            };
            set.put(&middle, [0.0, 0.0], 0.0, 1.0);
            let count = roll.count(6, 8);
            for k in 0..count {
                let share = (k as f32 + 0.5) / count as f32;
                let at = round(share, 6.2);
                let world = set.frame.out(at);
                // The way in stays open.
                let to = unit([world[0] - find.at[0], world[1] - find.at[1]]);
                if to[0] * find.back[0] + to[1] * find.back[1] > 0.93 {
                    continue;
                }
                let turn = share * std::f32::consts::TAU + roll.near(0.0, 0.15);
                set.put(&stone, at, -turn, roll.between(0.75, 1.25));
            }
            set.inward(&torch, round(0.25, 3.6));
            set.inward(&torch, round(0.75, 3.6));
        }
        Scene::Avenue => {
            // It runs back towards whoever comes.
            set.frame = Frame::new(find.at, find.back);
            let hero = lone(set.stock, roll);
            if hero.room < 2.0 {
                set.raised(&hero, [0.0, 2.6], 0.0);
            } else {
                set.put(&hero, [0.0, hero.room.min(3.5)], 0.0, 1.0);
            }
            for k in 0..4 {
                for side in [-1.9, 1.9] {
                    set.put(&torch, [side, -1.4 - 2.7 * k as f32], 0.0, 1.0);
                }
            }
        }
        Scene::Camp => {
            let hut = set.stock.one_of(theme.hut, roll);
            let fire = set.stock.hearth(roll);
            let seat = set.stock.seat(roll);
            let small = set.stock.odd(roll);
            if let Some(hut) = hut {
                let off = (hut.room + 1.2).min(5.0);
                set.inward(&hut, [0.0, off]);
                set.inward(&small, [-hut.room.min(3.5) - 1.0, 2.0]);
            } else {
                // Room for one, open to the fire.
                let arbour = set
                    .stock
                    .plain("arbour", 2.6, |coats| made::arbour(2.5, coats));
                let bed = set.stock.plain("bed", 1.6, made::bed);
                set.put(&arbour, [0.0, 3.6], 0.0, 1.0);
                set.put(&bed, [0.0, 3.6], half_turn, 1.0);
            }
            set.put(&fire, [0.0, -0.6], 0.0, 1.0);
            set.inward(&seat, [-2.2, -1.2]);
            set.inward(&seat, [2.2, -1.2]);
            set.put(&torch, [3.6, 1.6], 0.0, 1.0);
        }
        Scene::Ruin => {
            let gone = set.stock.one_of(theme.ruin, roll);
            let gate = set
                .stock
                .plain("gate", 3.0, |coats| made::trilithon(coats, roll));
            set.inward(&gate, [0.0, -3.4]);
            if let Some(gone) = gone {
                set.inward(&gone, [-gone.room.min(4.0) - 0.4, 2.0]);
                if gone.room < 2.0 {
                    set.inward(&gone, [3.4, 2.6]);
                }
            } else {
                let stone = set.stock.stone(roll);
                set.put(&stone, [-3.0, 2.0], 0.4, 0.8);
                set.put(&stone, [2.6, 3.2], -0.5, 0.55);
            }
            let fire = set.stock.hearth(roll);
            set.put(&fire, [0.6, 0.4], 0.0, 1.0);
            set.put(&torch, [2.4, -3.2], 0.0, 1.0);
        }
        Scene::Wreck => {
            let hull = set
                .stock
                .one_of(theme.wreck, roll)
                .unwrap_or_else(|| set.stock.plain("raft", 2.0, made::raft));
            let small = set.stock.odd(roll);
            let chest = set.stock.plain("chest", 0.9, made::chest);
            let tilt = roll.between(0.4, 1.1);
            set.put(&hull, [1.2, 0.4], tilt, 1.0);
            let off = hull.room.min(4.4) + 0.9;
            set.inward(&small, [-off * 0.7, 2.4]);
            set.inward(&chest, [-off * 0.8, -1.0]);
            set.put(&torch, [-off * 0.8 - 1.2, 0.6], 0.0, 1.0);
        }
        Scene::Window => {
            let frame = set.stock.plain("frame", 2.4, made::frame);
            let seat = set.stock.seat(roll);
            // Large enough to be seen through from the way.
            set.put(&frame, [0.0, -3.0], 0.0, 1.5);
            set.put(&seat, [0.0, 2.4], 0.0, 1.0);
            set.put(&torch, [2.1, 1.6], 0.0, 1.0);
        }
        Scene::Table => {
            let table = set.stock.plain("table", 1.6, made::table);
            set.put(&table, [0.0, 0.0], 0.0, 1.0);
            let arbour = set
                .stock
                .plain("arbour", 2.6, |coats| made::arbour(2.5, coats));
            set.put(&arbour, [0.0, 0.0], 0.0, 1.0);
            let small = set.stock.odd(roll);
            set.inward(&small, [2.9, 3.6]);
        }
        Scene::Giant => {
            let chair = set.stock.plain("chair", 2.4, made::great_chair);
            set.put(&chair, [0.0, 0.8], 0.0, 1.0);
            // Something of the town's, as large, for company.
            let small = set.stock.odd(roll);
            if small.room < 1.3 {
                set.put(&small, [4.4, 0.6], 0.3, 2.6);
            }
            set.put(&torch, [-3.2, -1.6], 0.0, 1.0);
        }
        Scene::Door => {
            // It opens to whoever comes.
            set.frame = Frame::new(find.at, find.back);
            let door = set.stock.plain("door", 1.0, made::door);
            let small = set.stock.odd(roll);
            set.raised(&door, [0.0, 0.0], 0.0);
            if let Some(Placement::Absolute { transform, .. }) = set.stock.placements.last_mut() {
                // A door one sees from the last hill.
                transform.scale = Fp3([1.5; 3]);
            }
            set.put(&small, [small.room + 3.2, 0.3], 0.0, 1.0);
            set.put(&torch, [-3.5, -0.4], 0.0, 1.0);
        }
        Scene::Stairs => {
            // Up towards the view.
            let stairs = set.stock.plain("stairs", 3.4, made::stairs);
            set.put(&stairs, [0.0, 0.0], 0.0, 1.35);
            set.put(&torch, [2.2, 4.4], 0.0, 1.0);
        }
        Scene::Queue => {
            let hero = lone(set.stock, roll);
            let small = set.stock.odd(roll);
            set.put(&hero, [0.0, -hero.room.min(3.0) - 2.0], half_turn, 1.0);
            let gap = (small.room * 1.7).clamp(1.5, 2.6);
            for k in 0..5 {
                let size = 1.0 - 0.1 * k as f32;
                set.put(&small, [0.0, gap * k as f32], 0.0, size);
            }
            set.put(&torch, [2.2, -2.4], 0.0, 1.0);
        }
        Scene::Cairns => {
            let cairn = set
                .stock
                .plain("cairn", 0.8, |coats| made::cairn(1.3, coats, roll));
            let flag = set.stock.plain("flag", 0.8, made::flag);
            set.put(&cairn, [-1.8, -1.0], 0.3, 3.4);
            set.put(&cairn, [2.0, -1.6], 1.9, 2.2);
            set.put(&cairn, [0.5, 1.6], 3.0, 1.2);
            set.put(&flag, [3.2, 0.8], 0.0, 1.0);
            set.put(&torch, [-3.0, 1.6], 0.0, 1.0);
        }
        Scene::Bed => {
            let bed = set.stock.plain("bed", 1.6, made::bed);
            let small = set.stock.odd(roll);
            set.put(&bed, [0.0, 0.0], 0.0, 1.0);
            let arbour = set
                .stock
                .plain("arbour", 2.6, |coats| made::arbour(2.5, coats));
            set.put(&arbour, [0.0, 0.0], 0.0, 1.0);
            set.inward(&small, [-4.0, 1.8]);
        }
        Scene::Gate => {
            let gate = set.stock.plain("ring", 2.4, made::moon_gate);
            let seat = set.stock.seat(roll);
            set.put(&gate, [0.0, -2.4], 0.0, 1.45);
            set.put(&seat, [1.4, 2.8], 0.0, 1.0);
            set.put(&torch, [3.9, -2.0], 0.0, 1.0);
            set.put(&torch, [-3.9, -2.0], 0.0, 1.0);
        }
        Scene::Pool => {
            let pool = set
                .stock
                .plain("pool", 2.0, |coats| made::pool(coats, roll));
            let stone = set.stock.stone(roll);
            set.put(&pool, [0.0, 0.0], 0.0, 1.0);
            for share in [0.12, 0.3, 0.7, 0.88] {
                set.put(&stone, round(share, 3.9), 0.4 + share, 0.7 + share * 0.5);
            }
            if set.floor.is_none() {
                let seat = set.stock.seat(roll);
                set.inward(&seat, round(0.5, 3.4));
            }
        }
        Scene::Crystals => {
            let glass = set
                .stock
                .plain("crystals", 1.2, |coats| made::crystals(2.3, coats, roll));
            let hall = find.cave.as_ref().map_or(6.0, |cave| cave.hall);
            set.put(&glass, [0.0, hall * 0.25], 0.0, 1.35);
            for k in 0..6 {
                let share = 0.16 + 0.68 * k as f32 / 5.0;
                let size = roll.between(0.45, 0.85);
                // The way in is ahead: `view` is `back` in a cave.
                set.put(&glass, round(share, hall - 1.6), k as f32, size);
            }
        }
        Scene::Hoard => {
            let hero = set.stock.one_of(theme.kept, roll);
            let chest = set.stock.plain("chest", 0.9, made::chest);
            let hall = find.cave.as_ref().map_or(6.0, |cave| cave.hall);
            if let Some(hero) = hero {
                set.put(&hero, [0.0, hall * 0.3], 0.0, 1.0);
            }
            set.inward(&chest, [-hall * 0.42, 0.4]);
            set.inward(&chest, [hall * 0.42, 1.2]);
            let small = set.stock.odd(roll);
            set.inward(&small, round(0.36, hall - 1.9));
            set.inward(&torch, round(0.24, hall - 1.4));
            set.inward(&torch, round(0.76, hall - 1.4));
        }
        Scene::Altar => {
            let hero = set
                .stock
                .one_of(theme.kept, roll)
                .unwrap_or_else(|| set.stock.stone(roll));
            let hall = find.cave.as_ref().map_or(6.0, |cave| cave.hall);
            if hero.room < 2.0 {
                set.raised(&hero, [0.0, hall * 0.25], 0.0);
            } else {
                set.put(&hero, [0.0, hall * 0.3], 0.0, 1.0);
            }
            for share in [0.14, 0.28, 0.42, 0.58, 0.72, 0.86] {
                set.inward(&torch, round(share, hall - 1.5));
            }
        }
        Scene::Den => {
            let bed = set.stock.plain("bed", 1.6, made::bed);
            let table = set.stock.plain("table", 1.6, made::table);
            let hall = find.cave.as_ref().map_or(6.0, |cave| cave.hall);
            let small = set.stock.odd(roll);
            set.inward(&bed, round(0.36, hall - 2.6));
            set.put(&table, [hall * 0.32, 0.2], 0.4, 1.0);
            set.inward(&small, round(0.68, hall - 1.9));
            set.inward(&torch, round(0.82, hall - 1.4));
        }
    }
    // Its lights in the dark of the way in.
    if let Some(cave) = &find.cave {
        let torch = low_light(set.stock);
        let way = apart(cave.mouth, cave.middle);
        for (k, along) in [5.5, 14.0, 22.5].into_iter().enumerate() {
            if along > way - cave.hall {
                break;
            }
            let side = if k % 2 == 0 { 1.85 } else { -1.85 };
            let [ix, iz] = find.back.map(|v| -v);
            let at = [
                cave.mouth[0] + ix * along - iz * side,
                cave.mouth[1] + iz * along + ix * side,
            ];
            let put = Put {
                at,
                yaw: facing(find.back),
                scale: 0.9,
                y: Some(cave.floor),
            };
            set.stock.placements.push(put.placed(&torch));
        }
        for side in [-1.0, 1.0] {
            let [bx, bz] = find.back;
            let at = [
                cave.mouth[0] + bx - bz * 3.6 * side,
                cave.mouth[1] + bz + bx * 3.6 * side,
            ];
            let put = Put {
                at,
                yaw: facing(find.back),
                scale: 1.0,
                y: None,
            };
            set.stock.placements.push(put.placed(&torch));
        }
    }
}
