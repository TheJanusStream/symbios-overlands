//! Codex Pillar - the Mesoamerican bespoke owner monument (#761). The room
//! owner's likeness set in gold and jade on a painted pillar, two feathered
//! serpents climbing its sides and bowing their heads to whoever comes, a
//! brazier before each, and a fan of quetzal feathers over it all.

use crate::catalogue::items::fx::light::Lamp;
use crate::catalogue::items::util::{
    attach, battered, boss, cushion, firm, footing, hoop, id_quat, limb, nest, pfp_panel, slab,
    worn,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::ThemeArchetype;

use super::coats::Coat;
use super::figures::{Crest, SERPENT};
use super::masonry::brazier;

/// The likeness: its side, and its middle.
const PANEL: f32 = 1.7;
const PANEL_AT: [f32; 3] = [0.0, 2.60, -0.415];

pub struct MesoamericanMonument;

impl CatalogueEntry for MesoamericanMonument {
    fn slug(&self) -> &'static str {
        "mesoamerican_monument"
    }
    fn name(&self) -> &'static str {
        "Owner Stela"
    }
    fn description(&self) -> &'static str {
        "Painted pillar bearing the room owner's likeness in gold and jade, two feathered serpents bowing beside it."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Monument
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::Mesoamerican]
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 2.8,
            min_spawn_dist: 8.0,
        }
    }
    fn build(&self, local_did: &str) -> Generator {
        build_tree(local_did)
    }
}

/// The two steps, the pillar, and the mouldings on its head.
fn pillar() -> Vec<Generator> {
    vec![
        firm(battered(
            [3.6, 0.42, 2.3],
            [0.0, 0.38, 0.05],
            [0.03; 2],
            0.05,
            Coat::CarvedRed,
        )),
        firm(worn([3.8, 0.16, 2.5], 0.04, [0.0, 0.84, 0.05], Coat::Lime)),
        firm(battered(
            [2.75, 3.55, 0.85],
            [0.0, 0.88, 0.10],
            [0.04, 0.10],
            0.08,
            Coat::Lime,
        )),
        firm(worn([3.05, 0.30, 1.05], 0.05, [0.0, 4.45, 0.08], Coat::Red)),
        firm(worn([2.5, 0.26, 0.90], 0.05, [0.0, 4.70, 0.08], Coat::Lime)),
    ]
}

/// The likeness in its frame: gold, a red mat, a boss of jade at each
/// corner, and a row of glyphs under it.
fn likeness(did: &str) -> Vec<Generator> {
    let [_, y, front] = PANEL_AT;
    let mut parts = vec![
        worn(
            [PANEL + 0.42, PANEL + 0.42, 0.20],
            0.04,
            [0.0, y, front + 0.155],
            Coat::Gold,
        ),
        slab(
            [PANEL + 0.16, PANEL + 0.16, 0.12],
            [0.0, y, front + 0.075],
            Coat::Red,
        ),
        pfp_panel(did, PANEL, PANEL_AT),
        slab(
            [2.1, 0.26, 0.12],
            [0.0, 1.22, front + 0.055],
            Coat::CarvedBlue,
        ),
    ];
    for x in [-1.0, 1.0] {
        for up in [-1.0, 1.0] {
            let out = PANEL / 2.0 + 0.12;
            parts.push(boss(
                [0.13, 0.13, 0.07],
                [8, 12],
                [x * out, y + up * out, front + 0.025],
                Coat::Jade,
            ));
        }
    }
    const GLYPHS: [Coat; 5] = [
        Coat::OchrePaint,
        Coat::LimePaint,
        Coat::RedPaint,
        Coat::LimePaint,
        Coat::OchrePaint,
    ];
    for (i, coat) in GLYPHS.into_iter().enumerate() {
        parts.push(cushion(
            [0.095, 0.085, 0.05],
            [0.35; 2],
            [6, 10],
            [-0.76 + 0.38 * i as f32, 1.22, front - 0.005],
            coat,
        ));
    }
    parts
}

/// The serpent on the side `e`, its tail curled over the pillar's head, and
/// the brazier before it.
fn guardian(e: f32) -> Vec<Generator> {
    let x = e * 1.62;
    let body = [
        [-0.75, 4.92, 0.05, 0.03],
        [-0.35, 4.98, 0.02, 0.08],
        [0.0, 4.80, -0.02, 0.13],
        [0.12, 4.2, -0.05, 0.17],
        [0.02, 3.4, -0.08, 0.20],
        [0.12, 2.6, -0.10, 0.22],
        [0.02, 1.8, -0.14, 0.235],
        [0.08, 1.30, -0.36, 0.24],
        [0.06, 1.17, -0.66, 0.21],
    ]
    .map(|[out, y, z, thick]| [x + e * out, y, z, thick]);
    let mut parts = vec![limb(&body, [12, 4], Coat::Green)];
    for ([out, y, z], radius, coat) in [
        ([0.085, 3.9, -0.06], 0.188, Coat::OchrePaint),
        ([0.075, 3.0, -0.09], 0.215, Coat::RedPaint),
        ([0.06, 2.1, -0.125], 0.235, Coat::OchrePaint),
    ] {
        parts.push(hoop([radius, 0.035], [6, 16], [x + e * out, y, z], coat));
    }
    parts.extend(SERPENT.at([x + e * 0.06, 1.10, -0.72], id_quat(), 0.85));
    parts.extend(brazier(
        [e * 0.95, 0.90, -0.86],
        0.55,
        Some(Lamp::Flame { over: 1.3 }),
    ));
    parts
}

/// The fan of feathers over the pillar, a boss of gold and jade at its foot.
fn crown() -> Vec<Generator> {
    let tall = Crest {
        at: [0.0, 4.62, 0.05],
        hub: 0.30,
        feathers: 11,
        long: 1.45,
        half: 0.17,
        spread: 1.22,
        bend: 0.08,
    };
    let mut parts = tall.of(&[Coat::Green, Coat::Green, Coat::Teal]);
    let short = Crest {
        at: [0.0, 4.62, -0.06],
        hub: 0.28,
        feathers: 8,
        long: 0.85,
        half: 0.135,
        spread: 1.05,
        bend: 0.05,
    };
    parts.extend(short.of(&[Coat::Scarlet, Coat::OchrePaint]));
    parts.push(boss(
        [0.26, 0.26, 0.16],
        [10, 16],
        [0.0, 4.72, -0.40],
        Coat::Gold,
    ));
    parts.push(boss(
        [0.12, 0.12, 0.10],
        [8, 12],
        [0.0, 4.72, -0.54],
        Coat::Jade,
    ));
    parts
}

fn build_tree(did: &str) -> Generator {
    let step = firm(battered(
        [4.4, 0.45, 3.0],
        [0.0, -0.05, -0.05],
        [0.03; 2],
        0.07,
        Coat::Stone,
    ));
    let mut parts = pillar();
    parts.extend(likeness(did));
    for e in [-1.0, 1.0] {
        parts.extend(guardian(e));
    }
    parts.extend(crown());
    let mut monument = nest(step, parts);
    attach(&mut monument, footing(4.2, 2.8, [0.0, -0.05], 2.8));
    monument
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalogue::items::util::assert_owner_panel;

    #[test]
    fn carries_exactly_one_square_owner_panel() {
        assert_owner_panel(&MesoamericanMonument, "did:plc:test");
    }
}
