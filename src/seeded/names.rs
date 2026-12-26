//! What the parts of a seeded world are called in its record.
//!
//! A record says nothing about who placed a thing; the name its generator goes
//! by does. The seeder places its settlement, its gate, its orchard and its
//! hamlet under these names, and whoever draws the world finds them by the
//! same: the ground the scatters keep off, the landmark a landing looks at.
//! Saved worlds carry them, so a name here is never changed.

/// What the generators a seeded settlement's props are placed by are named
/// after, the prop's slug following: every copy of a prop shares one.
pub(crate) const SETTLEMENT_PROP: &str = "settlement_prop_";

/// The generator a seeded settlement's landmark is placed by.
pub(crate) const LANDMARK: &str = "landmark";

/// The generator a seeded world's signature feature is placed by (#1781):
/// its water clearance is the ground the scatters keep off whether it
/// avoids water or not.
pub(crate) const FEATURE: &str = "signature_feature";

/// The generators a seeded world's places for its crafts are placed by
/// (#1782) that avoid no water, whose water clearance is the ground the
/// scatters keep off all the same: the jetty's bank, the jetty placed
/// unsnapped at the water's edge, and the windsock and the tyres beside the
/// airstrip and the track.
pub(crate) const JETTY: &str = "craft_jetty";

pub(crate) const WINDSOCK: &str = "craft_windsock";

pub(crate) const TYRES: &str = "craft_tyres";

/// The built places for crafts (#1782): a helicopter's pad, an airship's
/// mast - kept clear of as any building is, with their craft's room round
/// them (`craft_room`), and drawn only where the ground the compile draws
/// takes them (`pad::place_stands`).
pub(crate) const PAD: &str = "craft_pad";

pub(crate) const MAST: &str = "craft_mast";

/// The generator a seeded world's orchard is placed by (#1791): a grid of
/// its fruit tree, whose ground the scatters keep off (`keep_off::orchard_grounds`).
pub(crate) const ORCHARD: &str = "seeded_orchard";

/// How far an orchard's trees' crowns reach past them (m, #1791): an
/// apple's is about 7 m across.
pub(crate) const ORCHARD_CROWN: f32 = 4.0;

/// The generator a seeded world's hamlet is placed by (#1797): one set of
/// its theme's detached house, a copy a house, whose ground the scatters
/// keep off (`hamlet::hamlet_grounds`).
pub(crate) const HAMLET: &str = "seeded_hamlet";

/// Every generator whose ground the scatters keep off by its name, snapped
/// or not: the feature and the crafts' places above.
pub(crate) const KEPT_BY_NAME: [&str; 4] = [FEATURE, JETTY, WINDSOCK, TYRES];

/// The generator the seeded room's gate is placed by.
pub(crate) const GATEWAY: &str = "social_gateway";
