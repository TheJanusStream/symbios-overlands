//! The observatory on its hill (#972), which looks for its own height: it
//! asks for a crest (`site`) and leads a settlement up to it (`leads`).
//!
//! `hilltop_observatory.cga` raises the brick rotunda under its copper dome,
//! the dome's slit open between white shutters, and to each side a pavilion
//! with a small dome of its own. Out of the slit looks a real telescope in
//! white and brass, and on the terrace stand a brass sphere of rings on a
//! stone foot, a lantern and two benches for those who wait for the dark.

use std::f32::consts::FRAC_PI_4;

use crate::catalogue::items::util::{
    boss, disc, firm, hoop, limb, planted, quat_mul, quat_x, quat_y, quat_z, thrown, tipped,
};
use crate::catalogue::{CatalogueEntry, Footprint, SitePreference, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::ThemeArchetype;

use super::coats::Coat;
use super::emblems::fallen;
use super::halls::{FLOOR, bench, lamp_post, on_flags, raised, tub};
use super::street_college::college_rules;

/// How far it keeps from its neighbours (m).
const CLEARANCE: f32 = 11.0;

pub struct HilltopObservatory;

impl CatalogueEntry for HilltopObservatory {
    fn slug(&self) -> &'static str {
        "hilltop_observatory"
    }
    fn name(&self) -> &'static str {
        "Hilltop Observatory"
    }
    fn description(&self) -> &'static str {
        "Brick observatory under three copper domes, a brass telescope in the open slit of the largest."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Secondary
    }
    /// Leads a settlement of its theme as its landmark (#1783).
    fn leads(&self) -> bool {
        true
    }
    /// High ground, clear of the town's lights.
    fn site(&self) -> SitePreference {
        SitePreference::Crest
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::CivicCampus]
    }
    fn prosperity_band(&self) -> crate::seeded_defaults::ProsperityBand {
        super::CAMPUS_BAND
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: CLEARANCE,
            min_spawn_dist: 40.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// The observatory's lot (m).
const LOT: [f32; 2] = [17.0, 9.0];

const RULES: &str = college_rules!(
    "street_signs.cga",
    "hall_turned.cga",
    "hall_entry.cga",
    "hilltop_observatory.cga"
);

/// The telescope, looking up out of the slit at `up` radians over the
/// horizon from the dome's middle, 6.6 m over the floor.
fn telescope(up: f32) -> Vec<Generator> {
    let at = |out: f32, thick: f32| [0.0, 6.6 + out * up.sin(), -out * up.cos(), thick];
    let tube = |from: [f32; 2], to: [f32; 2], coat: Coat| {
        limb(&[at(from[0], from[1]), at(to[0], to[1])], [18, 2], coat)
    };
    let mut parts = vec![
        tube([2.6, 0.36], [5.15, 0.36], Coat::White),
        tube([4.95, 0.43], [5.75, 0.45], Coat::Brass),
        tube([4.25, 0.39], [4.40, 0.39], Coat::Brass),
        tube([4.62, 0.39], [4.70, 0.39], Coat::Brass),
    ];
    // Its glass, and the small finder on its back.
    let [_, y, z, _] = at(5.76, 0.0);
    parts.push(tipped(
        disc(0.38, 0.02, 20, [0.0, y, z], Coat::Sky),
        quat_x(up),
    ));
    let beside = |out: f32| {
        let [x, y, z, _] = at(out, 0.0);
        [x, y + 0.50 * up.cos(), z + 0.50 * up.sin(), 0.075]
    };
    parts.push(limb(&[beside(4.2), beside(5.4)], [10, 2], Coat::Brass));
    parts
}

/// The rings by which the sky was drawn before there were glasses: brass
/// round a gilt ball, an arrow through them, on a stone foot.
fn armillary([x, y, z]: [f32; 3]) -> Vec<Generator> {
    let c = [x, y + 1.72, z];
    let mut parts = vec![
        firm(thrown(
            &[
                (0.0, 0.0),
                (0.42, 0.0),
                (0.42, 0.10),
                (0.26, 0.18),
                (0.17, 0.32),
                (0.15, 0.82),
                (0.27, 0.96),
                (0.30, 1.02),
                (0.0, 1.02),
            ],
            18,
            [x, y, z],
            Coat::Stone,
        )),
        limb(
            &[[x, y + 1.0, z, 0.05], [x, y + 1.16, z, 0.03]],
            [8, 2],
            Coat::Brass,
        ),
        boss([0.13; 3], [10, 14], c, Coat::Gilt),
    ];
    let rings = [
        (0.58, 0.026, quat_mul(quat_z(1.57), quat_x(0.0))),
        (0.55, 0.020, quat_mul(quat_y(0.5), quat_x(1.57))),
        (0.55, 0.030, quat_z(0.41)),
        (0.52, 0.016, quat_mul(quat_y(1.2), quat_x(1.25))),
    ];
    for (r, thick, turn) in rings {
        parts.push(tipped(hoop([r, thick], [6, 36], c, Coat::Brass), turn));
    }
    parts.push(planted(
        limb(
            &[[0.0, -0.78, 0.0, 0.014], [0.0, 0.78, 0.0, 0.014]],
            [6, 2],
            Coat::Gilt,
        ),
        c,
        quat_z(0.41),
    ));
    parts
}

fn build_tree() -> Generator {
    let mut parts = vec![raised(RULES, LOT, 5)];
    parts.extend(telescope(FRAC_PI_4 * 1.05));
    parts.extend(armillary([4.6, FLOOR, -5.0]));
    parts.extend(lamp_post([-3.1, FLOOR, -5.95], 2.9, 2.9));
    parts.extend(bench([-6.3, FLOOR, -3.4], 0.0));
    parts.extend(bench([7.0, FLOOR, -3.4], 0.0));
    parts.extend(tub([-8.1, FLOOR, -3.3], Coat::Russet));
    parts.extend(tub([2.9, FLOOR, -5.85], Coat::Hedge));
    parts.extend(fallen(
        &[
            [-4.9, FLOOR, -5.2],
            [1.4, FLOOR, -6.6],
            [5.9, FLOOR, -4.6],
            [-7.2, FLOOR, -4.5],
            [8.3, FLOOR, -2.7],
            [-1.6, FLOOR, -6.7],
        ],
        8,
    ));
    on_flags([17.8, 12.1], [0.0, -0.9], CLEARANCE, parts)
}
