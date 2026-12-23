//! What the town's five street buildings are built from (#972): the shapes
//! and openings their rules share, read ahead of each building's own, and
//! one palette, so that a street of them is one town.
//!
//! `street_town.cga` has what all five use: timbers and struts, gilded
//! finials, the lit window (`GLight`), the door up a step (`DoorCol`) and the
//! dormer (`Dormer`). `street_frame.cga` has what the four of oak and daub
//! add:
//!
//! - **The framed wall** (`Framed`): daub between oak posts, windows between
//!   painted shutters, some with a box of flowers, and curved braces or a
//!   cross under each sill.
//! - **The jetty** (`Bress`): a bressumer out over the storey below, on a row
//!   of beam ends in red, gold and blue.
//! - **The gable** (`GableFront`): collars, struts, two lit windows, painted
//!   barge boards and a gilded finial.
//! - **The shop** (`Shops`): a counter with its wares under a striped cloth.
//!
//! One choice of paint holds for a whole building (`Pick("paint")`):
//! shutters, barge boards and hatches are red, blue or green together.

use std::collections::HashMap;

use crate::catalogue::items::street::lit_from_dusk;
use crate::catalogue::items::util::window_card;
use crate::pds::{Fp, Fp3, SovereignMaterialSettings};

use super::coats::{self, Coat};

/// A building's rules: the town's shapes, then its own.
macro_rules! town_rules {
    ($own:literal) => {
        concat!(include_str!("street_town.cga"), "\n", include_str!($own))
    };
}
pub(super) use town_rules;

/// A framed house's rules: the town's shapes, the frame's, then its own.
macro_rules! framed_rules {
    ($own:literal) => {
        concat!(
            include_str!("street_town.cga"),
            "\n",
            include_str!("street_frame.cga"),
            "\n",
            include_str!($own)
        )
    };
}
pub(super) use framed_rules;

/// Leaded panes in an oak frame. The card's colour is its frame's alone, so
/// its base stays white.
fn panes(across: u32, up: u32, bar: f32) -> SovereignMaterialSettings {
    let mut card = window_card([0.115, 0.060, 0.032], across, up, 0.36, bar);
    card.base_color = Fp3([1.0; 3]);
    card
}

/// The wall of a room behind a window, and its light.
fn room(color: [f32; 3], light: f32) -> SovereignMaterialSettings {
    SovereignMaterialSettings {
        base_color: Fp3(color),
        emission_color: Fp3(color),
        emission_strength: Fp(light),
        roughness: Fp(0.9),
        ..Default::default()
    }
}

/// The town's street palette: every slot the shared rules and the five
/// buildings' own name.
pub(crate) fn materials() -> HashMap<String, SovereignMaterialSettings> {
    let coats = [
        ("Lime", Coat::Lime),
        ("Cream", Coat::Cream),
        ("Rose", Coat::Rose),
        ("Ochre", Coat::Ochre),
        ("Field", Coat::FieldStone),
        ("Boards", Coat::Upright(0.24)),
        ("Tile", Coat::Tile),
        ("Slate", Coat::Slate),
        ("Thatch", Coat::Thatch),
        ("Red", Coat::Vermilion),
        ("Blue", Coat::Lapis),
        ("Gold", Coat::Gold),
        ("Leaf", Coat::Leaf),
        ("Lit", Coat::Candlelit),
    ]
    .map(|(slot, coat)| (slot, SovereignMaterialSettings::from(coat)));
    let others = [
        ("Stone", coats::dressed()),
        ("Oak", coats::oak()),
        ("Glass", panes(4, 5, 0.055)),
        ("ShopGlass", panes(5, 4, 0.03)),
        ("RoomLit", lit_from_dusk(room([1.0, 0.54, 0.20], 2.0))),
        ("RoomDark", room([0.050, 0.055, 0.075], 0.0)),
        ("ShopLit", room([1.0, 0.56, 0.22], 1.2)),
    ];
    coats
        .into_iter()
        .chain(others)
        .map(|(slot, material)| (slot.to_string(), material))
        .collect()
}
