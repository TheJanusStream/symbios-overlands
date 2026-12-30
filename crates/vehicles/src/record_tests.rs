//! What the seeded bodies write into a record, against the record's own rules. They stand here because the records do
//! not know who fills them.

use crate::pds::avatar::locomotion::LocomotionConfig;
use crate::pds::sanitize::changed_by_the_avatar_caps;
use crate::seeded::ChassisFamily;

/// #1221 f327. The caps are chosen from MEASUREMENT, and this is the
/// measurement: no body this build ships is changed by them.
///
/// A silent deformation of every existing avatar would be a stranger
/// defect than the one being fixed, and nothing at build time can see
/// it. If this fails, content has grown past the cap - raise the cap
/// deliberately, do not lower the content.
#[test]
fn shipped_avatars_are_unchanged_by_the_avatar_caps() {
    let mut trees = 0;
    for seed in 0..400u64 {
        let (body, _) = crate::build_for_seed(seed);
        if let Some(visuals) = body.visuals() {
            assert_eq!(changed_by_the_avatar_caps(visuals), None, "seed {seed}");
            trees += 1;
        }
    }
    assert!(trees > 100, "the corpus is the point of this test");
}

/// No seeded person's record names a shape at all, where a seeded beast's does
/// (#1808), a dinosaur's and an insect's too, and a seeded winged body's exactly when it lies, under a bat or a
/// glider (#1882).
#[test]
fn an_upright_seeded_body_writes_no_shape() {
    let (mut people, mut beasts, mut winged) = (0, 0, 0);
    for seed in 0u64..600 {
        if let LocomotionConfig::Humanoid(p) = crate::avatar_for_seed(seed).locomotion {
            let wire = serde_json::to_string(&p).expect("writes");
            let lies = match ChassisFamily::for_seed(seed) {
                ChassisFamily::Dinosaur | ChassisFamily::Bug => true,
                ChassisFamily::Beast => {
                    beasts += 1;
                    true
                }
                ChassisFamily::Winged => {
                    winged += 1;
                    p.is_lying()
                }
                _ => {
                    people += 1;
                    false
                }
            };
            assert_eq!(wire.contains("shape"), lies, "seed {seed}: {wire}");
        }
    }
    assert!(people > 50, "the fixture: only {people} people under 600");
    assert!(beasts > 3, "the fixture: only {beasts} beasts under 600");
    assert!(winged > 3, "the fixture: only {winged} winged under 600");
}
