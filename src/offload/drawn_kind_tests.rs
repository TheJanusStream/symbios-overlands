//! What kind of body a record names and what is drawn of it, across the worker that builds it.

use crate::pds::avatar::kind::{RiggedKind, rolled_bodies};

/// **What is stored and what is drawn agree** (#1875): over rolled bodies
/// of all three plans, the kind read off the record is the kind read off
/// the rig the body builds - here, across the web's worker boundary over
/// a self-describing codec (whose `serde(skip)`s the worker's share), and
/// over the worker's own msgpack. Every winged family is among the rolls,
/// so a rig read by its anatomy or its leg count - a bird as a person, a
/// bat or a glider as a beast - fails here.
#[test]
fn the_record_and_the_rig_give_the_same_kind() {
    let mut families = std::collections::BTreeSet::new();
    for body in rolled_bodies(0..8) {
        let stored = RiggedKind::of_record(&body);
        if let RiggedKind::Winged(family) = stored {
            families.insert(format!("{family:?}"));
        }
        let built = crate::offload::GenJob::AvatarBuild {
            record: Box::new(body.clone()),
            atlas: 16,
            far_hair: false,
            far_body: None,
            measure_head: false,
            hat: None,
        }
        .run();
        let crate::offload::GenResult::Avatar(Some(here)) = &built else {
            panic!("{stored:?} does not build");
        };
        let json = serde_json::to_vec(&built).expect("a result encodes");
        let crate::offload::GenResult::Avatar(Some(json)) =
            serde_json::from_slice(&json).expect("a result decodes")
        else {
            panic!("no body came back over JSON");
        };
        let packed = rmp_serde::to_vec_named(&built).expect("a result packs");
        let crate::offload::GenResult::Avatar(Some(packed)) =
            rmp_serde::from_slice(&packed).expect("a result unpacks")
        else {
            panic!("no body came back over msgpack");
        };
        for (how, avatar) in [("here", &**here), ("json", &*json), ("msgpack", &*packed)] {
            assert_eq!(
                RiggedKind::of_rig(&avatar.rig),
                stored,
                "seed {} drawn {how}",
                body.seed
            );
            // The web's worker measures a person's head for the dressing
            // (#1815) by its own copy of this answer, which it cannot
            // import: it must be this one, or a browser's person goes
            // unfitted or its beast is measured as one.
            assert_eq!(
                gen_jobs::reads_a_persons_head(&avatar.rig),
                stored == RiggedKind::Person,
                "seed {} drawn {how}: the worker measures another set of heads",
                body.seed
            );
        }
    }
    assert_eq!(
        families.len(),
        3,
        "the premise: every family rolled, {families:?}"
    );
}
