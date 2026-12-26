//! The play kit's sanitiser (#1987): a [`ZoneParams`] and a
//! [`CollectibleParams`] held to their bounds and rounded onto the wire's
//! grid, so a sanitised piece equals itself saved and reloaded.
//!
//! - A zone's size is held to [`limits::MIN_ZONE_SIDE_M`] -
//!   [`limits::MAX_ZONE_SIDE_M`] on each axis (a non-finite axis takes its
//!   default); a cylinder's depth is set to its diameter, so a cylinder has
//!   one spelling.
//! - A gate order is held to 1 - [`limits::MAX_GATE_ORDER`] whatever the
//!   role.
//! - A course or hunt name is cleaned as a generator name is
//!   ([`names::clean_name`]: invisible and control characters out, trimmed)
//!   and cut to [`limits::MAX_PLAY_NAME_CHARS`]; nothing left is the empty
//!   name, which means no course or hunt.
//! - A tint's channels are held to 0 - 1, a non-finite one white.
//!
//! Unknown enum values are kept, and so are the names of unknown fields
//! ([`UnknownFields`](crate::pds::play::UnknownFields)): either refuses
//! this build's save (#1111) rather than vanishing from the owner's
//! record. The per-world caps ([`limits::MAX_COURSES_PER_WORLD`],
//! [`limits::MAX_COLLECTIBLES_PER_WORLD`]) are not counted here: they
//! depend on placements, and the runtime (slice B) honours them.

use super::Sanitize;
use super::common::clamp_finite;
use super::{limits, names};
use crate::pds::play::{
    CollectibleParams, DEFAULT_COLLECTIBLE_TINT, DEFAULT_ZONE_SIZE, ZoneParams, ZoneShape,
};
use crate::pds::types::Fp3;

/// `raw` as a course or hunt name: cleaned, trimmed and cut, or empty. A
/// game's hunt, course and timer names too (#2019).
pub(super) fn play_name(raw: &mut String) {
    *raw = names::clean_name(raw, limits::MAX_PLAY_NAME_CHARS).unwrap_or_default();
}

/// One half of a crossing (#2101): its two names cleaned and cut as every
/// name a visitor reads is, its opening within a zone's bounds - and as deep
/// as nought. The colour of its curtain is one (#2102).
impl Sanitize for crate::pds::Half {
    fn sanitize(&mut self) {
        play_name(&mut self.name);
        play_name(&mut self.to);
        if let Some(seam) = &mut self.seam {
            let [width, height, depth] = seam.0;
            let [usual_width, usual_height, _] = crate::pds::half::DEFAULT_SEAM;
            let side = |given: f32, usual: f32| {
                clamp_finite(
                    given,
                    limits::MIN_ZONE_SIDE_M,
                    limits::MAX_ZONE_SIDE_M,
                    usual,
                )
            };
            *seam = Fp3([
                side(width, usual_width),
                side(height, usual_height),
                clamp_finite(depth, 0.0, limits::MAX_SEAM_DEPTH_M, 0.0),
            ])
            .on_wire();
        }
        if let Some(curtain) = &mut self.curtain {
            *curtain = Fp3(curtain.0.map(|part| clamp_finite(part, 0.0, 1.0, 0.0))).on_wire();
        }
    }
}

impl Sanitize for ZoneParams {
    fn sanitize(&mut self) {
        let mut size = self.size.0;
        for (axis, default) in size.iter_mut().zip(DEFAULT_ZONE_SIZE) {
            *axis = clamp_finite(
                *axis,
                limits::MIN_ZONE_SIDE_M,
                limits::MAX_ZONE_SIDE_M,
                default,
            );
        }
        let mut size = Fp3(size).on_wire();
        if self.shape == ZoneShape::Cylinder {
            size.0[2] = size.0[0];
        }
        self.size = size;
        self.order = self.order.clamp(1, limits::MAX_GATE_ORDER);
        play_name(&mut self.course);
    }
}

impl Sanitize for CollectibleParams {
    fn sanitize(&mut self) {
        let mut tint = self.tint.0;
        for (channel, default) in tint.iter_mut().zip(DEFAULT_COLLECTIBLE_TINT) {
            *channel = clamp_finite(*channel, 0.0, 1.0, default);
        }
        self.tint = Fp3(tint).on_wire();
        play_name(&mut self.hunt);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pds::play::{CollectibleToken, ZoneLook, ZoneRole, ZoneVehicles};

    /// A hostile zone is held to its bounds, on the grid, and a second
    /// pass changes nothing.
    #[test]
    fn a_zone_is_held_to_its_bounds_and_is_a_fixed_point() {
        let mut zone = ZoneParams {
            shape: ZoneShape::Box,
            size: Fp3([1_000.0, 0.0, f32::NAN]),
            role: ZoneRole::Finish,
            order: 0,
            course: "  \u{202E}Ridge\u{200B} run\n  ".into(),
            vehicles: ZoneVehicles::Air,
            look: ZoneLook::None,
            ..ZoneParams::default()
        };
        zone.sanitize();
        assert_eq!(zone.size, Fp3([50.0, 0.25, DEFAULT_ZONE_SIZE[2]]));
        assert_eq!(zone.order, 1);
        assert_eq!(zone.course, "Ridge run");
        let once = zone.clone();
        zone.sanitize();
        assert_eq!(zone, once);

        zone.order = u32::MAX;
        zone.sanitize();
        assert_eq!(zone.order, limits::MAX_GATE_ORDER);
    }

    /// A cylinder's depth follows its diameter, so it has one spelling; a
    /// box keeps its three sides.
    #[test]
    fn a_cylinder_has_one_spelling() {
        let mut zone = ZoneParams {
            shape: ZoneShape::Cylinder,
            size: Fp3([8.123_44, 3.0, 2.0]),
            ..ZoneParams::default()
        };
        zone.sanitize();
        assert_eq!(zone.size, Fp3([8.1234, 3.0, 8.1234]));
        let mut boxed = ZoneParams {
            size: Fp3([8.0, 3.0, 2.0]),
            ..ZoneParams::default()
        };
        boxed.sanitize();
        assert_eq!(boxed.size, Fp3([8.0, 3.0, 2.0]));
    }

    /// A name is cut to the cap in characters; one with nothing visible is
    /// the empty name, kept, and the piece is inert.
    #[test]
    fn names_are_cut_and_an_empty_one_is_inert() {
        let mut piece = CollectibleParams {
            hunt: "\u{f6}".repeat(limits::MAX_PLAY_NAME_CHARS + 5),
            ..CollectibleParams::default()
        };
        piece.sanitize();
        assert_eq!(piece.hunt.chars().count(), limits::MAX_PLAY_NAME_CHARS);
        assert!(!piece.is_inert());

        piece.hunt = "\u{200B}\u{2066} \t".into();
        piece.sanitize();
        assert_eq!(piece.hunt, "");
        assert!(piece.is_inert());
    }

    /// A tint is held to 0 - 1 and onto the grid; an unknown token is kept
    /// (so the record refuses to save, #1111) and the piece is inert.
    #[test]
    fn a_tint_is_held_and_an_unknown_token_is_kept() {
        let mut piece = CollectibleParams {
            hunt: "Seeds".into(),
            token: CollectibleToken::Unknown,
            tint: Fp3([1.5, -0.2, f32::INFINITY]),
            ..CollectibleParams::default()
        };
        piece.sanitize();
        assert_eq!(piece.tint, Fp3([1.0, 0.0, 1.0]));
        assert_eq!(piece.token, CollectibleToken::Unknown);
        assert!(piece.is_inert());

        piece.tint = Fp3([0.123_44, 0.5, 0.987_66]);
        piece.sanitize();
        assert_eq!(piece.tint, Fp3([0.1234, 0.5, 0.9877]));
    }

    /// Unknown shape, role and body class are kept and make the zone inert;
    /// an unknown look leaves it working, drawing no frame.
    #[test]
    fn unknown_values_are_kept_and_inert() {
        let live = ZoneParams {
            course: "Loop".into(),
            ..ZoneParams::default()
        };
        assert!(!live.is_inert());
        for zone in [
            ZoneParams {
                shape: ZoneShape::Unknown,
                ..live.clone()
            },
            ZoneParams {
                role: ZoneRole::Unknown,
                ..live.clone()
            },
            ZoneParams {
                vehicles: ZoneVehicles::Unknown,
                ..live.clone()
            },
        ] {
            let mut held = zone.clone();
            held.sanitize();
            assert_eq!(held, zone, "an unknown value is kept");
            assert!(held.is_inert());
        }
        let unknown_look = ZoneParams {
            look: ZoneLook::Unknown,
            ..live
        };
        assert!(!unknown_look.is_inert());
        assert!(!unknown_look.look.draws_look());
    }

    /// A room holding hostile play pieces, sanitised, is what every peer
    /// holds (#1707): written, read back and sanitised again, it is itself -
    /// a cylinder's depth, a cut name and an off-grid tint included.
    #[test]
    fn a_sanitised_room_of_play_pieces_is_what_peers_hold() {
        use crate::pds::generator::{Generator, GeneratorKind};
        use crate::pds::room::RoomRecord;

        let mut room = RoomRecord::default_for_did("did:plc:play-kit");
        let mut start = Generator::from_kind(GeneratorKind::Zone(ZoneParams {
            shape: ZoneShape::Cylinder,
            size: Fp3([12.345_67, 70.0, -3.0]),
            role: ZoneRole::Start,
            order: 99,
            course: " \u{202E}Loop\u{200B} ".into(),
            vehicles: ZoneVehicles::Boat,
            look: ZoneLook::None,
            ..ZoneParams::default()
        }));
        start
            .children
            .push(Generator::from_kind(GeneratorKind::default_cuboid()));
        room.generators.insert("start".into(), start);
        room.generators.insert(
            "gate".into(),
            Generator::from_kind(GeneratorKind::Zone(ZoneParams::default())),
        );
        room.generators.insert(
            "coin".into(),
            Generator::from_kind(GeneratorKind::Collectible(CollectibleParams {
                hunt: "x".repeat(40),
                token: CollectibleToken::Gem,
                tint: Fp3([0.333_33, 2.0, f32::NAN]),
                ..CollectibleParams::default()
            })),
        );
        room.sanitize();
        for key in ["start", "gate", "coin"] {
            assert!(room.generators.contains_key(key), "{key} is kept");
        }
        let Some(GeneratorKind::Zone(start)) = room.generators.get("start").map(|g| &g.kind) else {
            panic!("the start stays a zone");
        };
        assert_eq!(start.size, Fp3([12.3457, 50.0, 12.3457]));
        assert_eq!(start.order, limits::MAX_GATE_ORDER);
        assert_eq!(start.course, "Loop");
        let held = room.as_peers_hold().expect("the room can be written");
        let wire = |room: &RoomRecord| serde_json::to_value(room).expect("writes");
        assert_eq!(wire(&held), wire(&room));
        assert_eq!(held.generators, room.generators);
    }
}
