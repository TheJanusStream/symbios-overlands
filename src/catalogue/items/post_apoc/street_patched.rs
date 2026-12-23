//! What the five street buildings of the years after are built from (#972):
//! the shapes and openings their rules share, read ahead of each building's
//! own, and one palette, so that a street of them is one town with the camp.
//!
//! - **`street_patched.cga`**, read by all: boxes, drums, rods, plates and
//!   sheets in ten paints (`K`), rows of windows under one sill with car
//!   doors for shutters, flower boxes and awnings (`Row`), a door with a
//!   washing machine's porthole (`Door`), a quilt of sheet metal (`Quilt`),
//!   an end wall with its picture (`Party`).
//! - **`_life`**: what grows and hangs - sunflowers, umbrellas, washing,
//!   strings of lamps. **`_sun`**: the sunflower painted up a whole front.
//!   **`_balcony`** and **`_stair`**: odd breastworks, a stair up the back.
//! - **`_deck`**: a flat roof, its glasshouse and windmill. **`_hut`**: a hut
//!   on it. **`_tins`**: a slope that is a quilt of ribbed sheets.
//! - **`_shops`**: counters under striped awnings. **`_tin`**: freight
//!   containers with windows cut in them.
//!
//! A building reads only what it draws, for a record's grammar has room for
//! 16 KiB. A world draws every copy of a building from two seeds, so what
//! tells neighbours apart is taken from the fit: its frontage, its depth and
//! its storeys.

use std::collections::HashMap;

use crate::catalogue::items::street::{self, Glazing};
use crate::pds::SovereignMaterialSettings;

use super::coats::{Coat, Hue, climber, hedge, plaster};

/// A building's rules: the shared ones, the parts of the kit it names, then
/// its own.
macro_rules! patched_rules {
    ($($part:literal),*; $own:literal) => {
        concat!(
            include_str!("street_patched.cga"),
            "\n",
            $(include_str!($part), "\n",)*
            include_str!($own)
        )
    };
}
pub(super) use patched_rules;

/// The meshes one can walk into; the rest is trim.
pub(super) const SOLID: &[&str] = &["Door", "Pane", "Roof", "Slab", "Wall"];
/// The meshes drawn round.
pub(super) const ROUND: &[&str] = &["Disc", "Tube"];

/// The streets' palette: every slot the shared rules and the five
/// buildings' own name.
pub(crate) fn materials() -> HashMap<String, SovereignMaterialSettings> {
    let mut m = street::opening_materials(Glazing {
        frame: Hue::Bone.rgb(),
        panes: (2, 2),
        room: [1.0, 0.50, 0.16],
        shop: [1.0, 0.56, 0.22],
    });
    m.extend(
        [
            ("Bone", plaster([0.880, 0.790, 0.630])),
            ("Aqua", plaster([0.300, 0.640, 0.590])),
            ("Honey", plaster([0.950, 0.620, 0.200])),
            ("Blush", plaster([0.840, 0.400, 0.270])),
            ("Conc", Coat::Concrete.into()),
            ("Turq", Coat::Paint(Hue::Turquoise).into()),
            ("Sun", Coat::Paint(Hue::Sun).into()),
            ("Coral", Coat::Paint(Hue::Coral).into()),
            ("White", Coat::Paint(Hue::Bone).into()),
            ("Denim", Coat::Paint(Hue::Denim).into()),
            ("Way", Coat::Paint(Hue::Way).into()),
            ("Seeds", Coat::Seeds.into()),
            ("Wood", Coat::Wood.into()),
            ("Bulb", Coat::Bulb.into()),
            ("Leaf", hedge()),
            ("Ivy", climber()),
            ("Deck", Coat::Boards(0.22).into()),
            ("Rust", Coat::Worn(Hue::Rust).into()),
            ("TinT", Coat::Ribbed(Hue::Turquoise).into()),
            ("TinS", Coat::Ribbed(Hue::Sun).into()),
            ("TinC", Coat::Ribbed(Hue::Coral).into()),
            ("TinB", Coat::Ribbed(Hue::Bone).into()),
        ]
        .map(|(slot, material): (&str, SovereignMaterialSettings)| (slot.to_string(), material)),
    );
    m
}
