//! What the free port's five street buildings are built from (#972): the
//! shapes and openings their rules share, read ahead of each building's own,
//! and one palette, so that a street of them is one town with the rest of
//! the kit.
//!
//! - **`street_port.cga`**, read by all: a tube from point to point (`Seg`),
//!   a round plate facing the street (`Plate`), the sun with a face, a
//!   stern's crown, a ship's lantern; windows between turquoise louvres
//!   (`Bays`), a door under a fan of gilt rays (`Door`), a band of scrolls
//!   between two gilt lines (`Band`).
//! - **`street_port_stern.cga`**: a galleon's stern hung on a front - rows
//!   of leaded lights between gilt pilasters, a tuck below, the crown and
//!   two lanterns above - with the storeys behind it and the yard side.
//! - **`_hulls`**, **`_shops`**, **`_sign`**, **`_gables`**, **`_fronts`**:
//!   a prize turned keel up for a roof, a counter under a striped sail, the
//!   gilt fish, a scrolled gable and the masts beside it, a gallery on
//!   masts. A building reads only what it draws, for a record's grammar has
//!   room for 16 KiB.

use std::collections::HashMap;

use crate::catalogue::items::street::{self, Glazing, lit_from_dusk};
use crate::pds::{Fp3, SovereignMaterialSettings};

use super::coats::{Coat, Hue, sea_wash};

/// A building's rules: the shared ones, the parts of the kit it names, then
/// its own.
macro_rules! port_rules {
    ($($part:literal),*; $own:literal) => {
        concat!(
            include_str!("street_port.cga"),
            "\n",
            $(include_str!($part), "\n",)*
            include_str!($own)
        )
    };
}
pub(super) use port_rules;

/// The meshes one can walk into; the rest is trim.
pub(super) const SOLID: &[&str] = &["Wall", "Door", "Pane", "Roof", "Plinth"];
pub(super) const SOLID_AND_GALLERY: &[&str] =
    &["Wall", "Door", "Pane", "Roof", "Plinth", "Gallery"];
/// The meshes drawn round.
pub(super) const ROUND: &[&str] = &["Tube", "Disc"];

/// A hull's planks as a street's roof wears them: darker than a small boat's,
/// for a broad slope stands in full sun.
fn roofing(hue: Hue, wide: f32) -> SovereignMaterialSettings {
    SovereignMaterialSettings {
        base_color: Fp3([0.62, 0.66, 0.74]),
        ..Coat::Lying(hue, wide).into()
    }
}

/// The port's street palette: every slot the shared rules and the five
/// buildings' own name.
pub(crate) fn materials() -> HashMap<String, SovereignMaterialSettings> {
    let mut m = street::opening_materials(Glazing {
        frame: Hue::Cream.rgb(),
        panes: (2, 3),
        room: [1.0, 0.50, 0.16],
        shop: [1.0, 0.56, 0.22],
    });
    m.extend(
        [
            ("White", Coat::White.into()),
            ("Rose", Coat::Rose.into()),
            ("Sunny", Coat::Sunny.into()),
            ("Sea", sea_wash()),
            ("Teal", Coat::Plain(Hue::Teal).into()),
            ("Cream", Coat::Plain(Hue::Cream).into()),
            ("Red", Coat::Plain(Hue::Red).into()),
            ("Gold", Coat::Gold.into()),
            ("Sun", Coat::Lying(Hue::Sun, 0.18).into()),
            ("Blue", roofing(Hue::Blue, 0.18)),
            ("Scrolls", Coat::BlueScrolls.into()),
            ("Stone", Coat::Lumps.into()),
            ("Copper", roofing(Hue::Copper, 0.34)),
            ("Tile", Coat::Tile.into()),
            ("Lamp", lit_from_dusk(Coat::Amber.into())),
        ]
        .map(|(slot, material): (&str, SovereignMaterialSettings)| (slot.to_string(), material)),
    );
    m
}
