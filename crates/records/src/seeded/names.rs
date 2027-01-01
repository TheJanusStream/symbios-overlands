//! What the parts of a seeded world are called in its record.
//!
//! A record says nothing about who placed a thing; the name its generator goes
//! by does. The seeder places its settlement, its gate, its orchard and its
//! hamlet under these names, and whoever draws the world finds them by the
//! same: the ground the scatters keep off, the landmark a landing looks at.
//! Saved worlds carry them, so a name here is never changed.

/// What the generators a seeded settlement's props are placed by are named
/// after, the prop's slug following: every copy of a prop shares one.
pub const SETTLEMENT_PROP: &str = "settlement_prop_";

/// The generator a seeded settlement's landmark is placed by.
pub const LANDMARK: &str = "landmark";

/// The generator a seeded world's signature feature is placed by (#1781):
/// its water clearance is the ground the scatters keep off whether it
/// avoids water or not.
pub const FEATURE: &str = "signature_feature";

/// The generators a seeded world's places for its crafts are placed by
/// (#1782) that avoid no water, whose water clearance is the ground the
/// scatters keep off all the same: the jetty's bank, the jetty placed
/// unsnapped at the water's edge, and the windsock and the tyres beside the
/// airstrip and the track.
pub const JETTY: &str = "craft_jetty";

pub const WINDSOCK: &str = "craft_windsock";

pub const TYRES: &str = "craft_tyres";

/// The built places for crafts (#1782): a helicopter's pad, an airship's
/// mast - kept clear of as any building is, with their craft's room round
/// them (`craft_room`), and drawn only where the ground the compile draws
/// takes them (`pad::place_stands`).
pub const PAD: &str = "craft_pad";

pub const MAST: &str = "craft_mast";

/// The generator a seeded world's orchard is placed by (#1791): a grid of
/// its fruit tree, whose ground the scatters keep off (`keep_off::orchard_grounds`).
pub const ORCHARD: &str = "seeded_orchard";

/// How far an orchard's trees' crowns reach past them (m, #1791): an
/// apple's is about 7 m across.
pub const ORCHARD_CROWN: f32 = 4.0;

/// The generator a seeded world's hamlet is placed by (#1797): one set of
/// its theme's detached house, a copy a house, whose ground the scatters
/// keep off (`hamlet::hamlet_grounds`).
pub const HAMLET: &str = "seeded_hamlet";

/// What the sets of a seeded town's houses are named from (#2117): one set
/// for each kind of house it stands, the kind's own word after this.
pub const HOUSES: &str = "seeded_houses_";

/// What the sets of a seeded town's waterside are named from (#2117): its
/// quay's wall, its piers, its boats, the piece's own word after this.
pub const WATERSIDE: &str = "seeded_waterside_";

/// The set of its quay's wall, whose stones the scatters keep off
/// (`hamlet::quay_grounds`).
pub const QUAY: &str = "seeded_waterside_quay";

/// Whether `generator_ref` is a seeded world's set of houses: a hamlet's or
/// one of a town's. Each copy of one stands on the ground under its whole
/// lot, and the scatters keep off it.
pub fn is_house_set(generator_ref: &str) -> bool {
    generator_ref == HAMLET || generator_ref.starts_with(HOUSES)
}

/// What everything at a seeded world's places to find is named from (#2120),
/// the thing's own word after this.
pub const FIND: &str = "seeded_find_";

/// What everything of a seeded world's game is named from (#2120), the thing's
/// own word after this: by it a game is found and taken away again.
pub const GAME: &str = "seeded_game_";

/// What those who live in a seeded world are named from (#2160), their kind's own
/// word after this.
pub const LIFE: &str = "seeded_life_";

/// The paving of the square a visitor to Berlin arrives on (#2162): the
/// seeding of a square's own (`geo_source::SEEDED_PREFIX`).
pub const PLATZ: &str = "kiez_square_paving";

/// Every generator whose ground the scatters keep off by its name, snapped
/// or not: the feature, the crafts' places and Berlin's square above.
const KEPT_BY_NAME: [&str; 5] = [FEATURE, JETTY, WINDSOCK, TYRES, PLATZ];

/// Whether the scatters keep off what is placed by `generator_ref` for its
/// name alone: the feature, the crafts' places, and what stands at a place to
/// find or belongs to a game.
pub fn is_kept_by_name(generator_ref: &str) -> bool {
    KEPT_BY_NAME.contains(&generator_ref)
        || generator_ref.starts_with(FIND)
        || generator_ref.starts_with(GAME)
}

/// The generator the seeded room's gate is placed by.
pub const GATEWAY: &str = "social_gateway";

/// The generators the seeded room's monument and banner are placed by.
pub const MONUMENT: &str = "owner_monument";
pub const BANNER: &str = "world_banner";
