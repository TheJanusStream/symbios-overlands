//! A made-up vehicle for the tests of how an avatar is written, kept and
//! worn: a box on two boxes, driving as a car. What a test wants to know of
//! seeded vehicles themselves it asks where they are built.

use super::locomotion::{CarParams, LocomotionPreset};
use super::{AvatarBody, AvatarRecord, GeneratorBody};
use crate::pds::{Fp3, Generator};

pub(crate) fn small_vehicle() -> AvatarRecord {
    let part = |at: [f32; 3]| {
        let mut part = Generator::default_cuboid();
        part.transform.translation = Fp3(at);
        part
    };
    let mut hull = part([0.0, 0.0, 0.0]);
    hull.children = vec![part([0.0, 0.5, 0.25]), part([0.0, -0.5, 0.0])];
    AvatarRecord {
        lex_type: crate::pds::AVATAR_COLLECTION.into(),
        body: AvatarBody::Generator(Box::new(GeneratorBody { visuals: hull })),
        locomotion: CarParams::default().into_config(),
        gait: Some(super::gait::GaitParams::for_seed(42)),
        saved: Default::default(),
    }
}
