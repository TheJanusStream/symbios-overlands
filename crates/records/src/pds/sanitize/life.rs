//! Inhabitants and seats (#2160) held to their bounds and rounded onto the wire's
//! grid. Unknown values and the names of unknown fields are kept, as the play
//! kit's are, and refuse this build's save.

use super::Sanitize;
use super::common::clamp_finite;
use super::limits;
use super::play::play_name;
use crate::pds::life::{DEFAULT_ROAM, InhabitantsParams, SeatParams};
use crate::pds::types::Fp;

impl Sanitize for InhabitantsParams {
    fn sanitize(&mut self) {
        play_name(&mut self.who);
        play_name(&mut self.dress);
        self.count = self.count.clamp(1, limits::MAX_INHABITANTS);
        self.roam = Fp(clamp_finite(
            self.roam.0,
            limits::MIN_ROAM_M,
            limits::MAX_ROAM_M,
            DEFAULT_ROAM,
        ))
        .on_wire();
    }
}

impl Sanitize for SeatParams {
    fn sanitize(&mut self) {
        self.places = self.places.clamp(1, limits::MAX_SEAT_PLACES);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pds::{Generator, GeneratorKind, SeatPose, Temper};

    /// A hostile piece is brought within its bounds, and what comes out is its own
    /// read-back.
    #[test]
    fn inhabitants_and_seats_are_held_to_their_bounds() {
        let mut herd = InhabitantsParams {
            count: 90_000,
            roam: Fp(f32::NAN),
            who: "  she\u{200b}ep ".to_owned() + &"p".repeat(200),
            ..InhabitantsParams::default()
        };
        herd.sanitize();
        assert_eq!(herd.count, limits::MAX_INHABITANTS);
        assert_eq!(herd.roam, Fp(DEFAULT_ROAM));
        assert_eq!(herd.who.chars().count(), limits::MAX_PLAY_NAME_CHARS);
        let mut bench = SeatParams::sit(0);
        bench.sanitize();
        assert_eq!(bench.places, 1);

        let kinds = [
            GeneratorKind::Inhabitants(InhabitantsParams {
                temper: Temper::Shy,
                roam: Fp(33.3).on_wire(),
                dress: "medieval".into(),
                ..InhabitantsParams::of("people", 5, u64::MAX)
            }),
            GeneratorKind::Inhabitants(InhabitantsParams::of("red deer", 1, 0)),
            GeneratorKind::Seat(SeatParams::sit(3)),
            GeneratorKind::Seat(SeatParams::lie()),
        ];
        for kind in kinds {
            let mut piece = Generator::from_kind(kind);
            crate::pds::sanitize_generator(&mut piece);
            let wire = serde_json::to_string(&piece).expect("writes");
            let back: Generator = serde_json::from_str(&wire).expect("reads");
            assert_eq!(piece, back, "{wire}");
        }
    }

    /// What a newer build says is kept from being written over: a temper and a pose
    /// this one does not know, and a field.
    #[test]
    fn a_newer_builds_words_refuse_the_save() {
        for wire in [
            r#"{"$type":"network.symbios.gen.inhabitants","who":"cow","temper":"grumpy"}"#,
            r#"{"$type":"network.symbios.gen.inhabitants","who":"cow","sings":true}"#,
            r#"{"$type":"network.symbios.gen.seat","pose":"hang"}"#,
        ] {
            let piece: Generator = serde_json::from_str(wire).expect("reads");
            assert!(serde_json::to_string(&piece).is_err(), "{wire}");
        }
        let seat: Generator =
            serde_json::from_str(r#"{"$type":"network.symbios.gen.seat"}"#).expect("reads");
        assert!(matches!(&seat.kind, GeneratorKind::Seat(seat) if seat.pose == SeatPose::Sit));
    }
}
