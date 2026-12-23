//! The ticket kiosk (#972), the first thing a festival's visitor meets: a
//! round white hut under a pointed tent in yellow and white, with a ring of
//! small flags at its eave and a pennant on its tip. Its window glows from
//! dusk. Beside it one goes in by a turnstile, under a string of bunting; a
//! giant ticket with a dancer on it says what is sold.

use std::f32::consts::TAU;

use crate::catalogue::items::util::{
    attach, bind, boss, cut_round, disc, drum, firm, footing, hoop, nest, quat_y, round, slab,
    strut, turning, vane, worn,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::ThemeArchetype;

use super::bands::{ropes, sheet, swell};
use super::cloth::{Tent, mast};
use super::coats::{BANDS, Coat};
use super::figures::Figure;
use super::kit::{bunting, set, tub};

pub struct TicketBooth;

impl CatalogueEntry for TicketBooth {
    fn slug(&self) -> &'static str {
        "ticket_booth"
    }
    fn name(&self) -> &'static str {
        "Ticket Booth"
    }
    fn description(&self) -> &'static str {
        "Round white kiosk under a striped pointed tent, a lit window, a turnstile and a string of flags."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Secondary
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::SportsRec]
    }
    fn prosperity_band(&self) -> crate::seeded_defaults::ProsperityBand {
        super::SPORTS_BAND
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 3.5,
            min_spawn_dist: 30.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

const FLOOR: f32 = 0.50;
/// The kiosk's middle and radius.
const HUT: [f32; 3] = [-0.95, FLOOR, 0.10];
const R: f32 = 1.02;

fn build_tree() -> Generator {
    let sole = firm(worn(
        [5.0, 0.50, 3.1],
        0.08,
        [0.0, FLOOR - 0.25, 0.0],
        Coat::Paving,
    ));
    let [x, _, z] = HUT;
    let mut parts = vec![
        firm(drum(R, 2.45, 32, [x, FLOOR + 1.215, z], Coat::White)),
        cut_round(
            &[
                (0.0, 0.0),
                (R + 0.07, 0.0),
                (R + 0.07, 0.10),
                (R + 0.02, 0.14),
                (0.0, 0.14),
            ],
            32,
            HUT,
            Coat::Deep,
        ),
        // The sill the money crosses, and the head over it, run right round.
        drum(R + 0.05, 0.07, 32, [x, FLOOR + 1.04, z], Coat::Ash),
        drum(R + 0.035, 0.09, 32, [x, FLOOR + 1.98, z], Coat::White),
    ];
    // The Wave runs round the hut below the sill, twice.
    parts.extend(ropes(
        |t| {
            let [px, _, pz] = round(TAU * t, R + 0.012, 0.0);
            [x + px, FLOOR + 0.57 + 0.07 * swell(2.0 * t), z + pz]
        },
        16,
        0.045,
        BANDS,
    ));
    // Three panes look out, the middle one with its hatch and counter.
    for (i, turn) in [-0.82_f32, 0.0, 0.82].into_iter().enumerate() {
        let out = |r: f32, y: f32| [x - r * turn.sin(), y, z - r * turn.cos()];
        let pane = slab([0.66, 0.82, 0.10], out(R - 0.03, FLOOR + 1.50), Coat::Room);
        parts.push(set(pane, out(R - 0.03, FLOOR + 1.50), quat_y(turn)));
        for side in [-0.36, 0.36] {
            let at = out(R - 0.01, FLOOR + 1.50);
            let at = [at[0] + side * turn.cos(), at[1], at[2] - side * turn.sin()];
            parts.push(set(
                slab([0.07, 0.90, 0.13], at, Coat::White),
                at,
                quat_y(turn),
            ));
        }
        if i == 1 {
            let shelf = out(R + 0.13, FLOOR + 1.07);
            parts.push(firm(worn([1.0, 0.06, 0.42], 0.05, shelf, Coat::Ash)));
            let glass = out(R + 0.030, FLOOR + 1.62);
            parts.push(slab([0.05, 0.66, 0.05], glass, Coat::White));
        }
    }
    // The tent, its rope, and little flags all round.
    let tent = Tent {
        top: [x, FLOOR + 3.42, z],
        neck: 0.09,
        eave: [1.55, FLOOR + 2.22],
        gores: 14,
        sag: 0.17,
    };
    let mut trim = tent.rim(0.026, Coat::White);
    for i in 0..tent.gores {
        let [a, b] = [tent.corner(i), tent.corner(i + 1)];
        let wide = (b[0] - a[0]).hypot(b[2] - a[2]);
        let flag = sheet(
            [wide * 0.97, 0.25],
            &[
                [0.0, 1.0],
                [0.0, 0.62],
                [0.14, 0.24],
                [0.36, 0.03],
                [0.64, 0.03],
                [0.86, 0.24],
                [1.0, 0.62],
                [1.0, 1.0],
            ],
            BANDS[i % 4],
        );
        let turn = TAU * (i as f32 + 0.5) / tent.gores as f32;
        let middle = [(a[0] + b[0]) / 2.0, a[1] - 0.245, (a[2] + b[2]) / 2.0];
        trim.push(set(flag, middle, quat_y(turn)));
    }
    // The posts that hold the eave off the wall.
    for i in 0..7 {
        let [cx, cy, cz] = tent.corner(2 * i);
        let k = (R - 0.05) / 1.55;
        trim.push(strut(
            [x + (cx - x) * k, cy + 0.08, z + (cz - z) * k],
            [cx, cy, cz],
            0.022,
            6,
            Coat::White.into(),
        ));
    }
    parts.extend(tent.cloth(&[Coat::YellowCloth, Coat::Acrylic]));
    parts.push(mast(
        [x, FLOOR + 3.0, z],
        [x, FLOOR + 4.15, z],
        0.05,
        Coat::White,
    ));
    parts.push(boss(
        [0.13, 0.09, 0.13],
        [8, 14],
        [x, FLOOR + 3.42, z],
        Coat::White,
    ));
    let pennant = sheet(
        [0.62, 0.30],
        &[[0.0, 0.0], [0.0, 1.0], [1.0, 0.5]],
        Coat::Orange,
    );
    parts.push(turning(
        drum(0.035, 0.32, 8, [x, FLOOR + 3.98, z], Coat::White),
        [0.0, 1.0, 0.0],
        vane([-1.0, 0.0, 0.0]),
        vec![set(pennant, [x - 0.33, FLOOR + 3.83, z], quat_y(0.0))],
    ));

    // The way in: two rounded posts, and three arms on a hub between them.
    for (px, coat) in [(1.0, Coat::Sky), (2.08, Coat::Leaf)] {
        parts.push(firm(drum(
            0.15,
            1.02,
            18,
            [px, FLOOR + 0.49, -0.45],
            Coat::White,
        )));
        parts.push(cut_round(
            &[
                (0.0, 0.0),
                (0.16, 0.0),
                (0.16, 0.06),
                (0.10, 0.12),
                (0.0, 0.14),
            ],
            18,
            [px, FLOOR + 0.98, -0.45],
            coat,
        ));
    }
    let hub = [1.20, FLOOR + 0.86, -0.45];
    parts.push(drum(0.055, 0.13, 12, hub, Coat::Silver));
    for i in 0..3 {
        let a = TAU * i as f32 / 3.0 + 0.0;
        let end = [
            hub[0] + 0.52 * a.cos().max(-0.25),
            hub[1] - 0.10 * (1.0 - a.cos()),
            hub[2] + 0.42 * a.sin(),
        ];
        trim.push(strut(hub, end, 0.024, 8, Coat::Silver.into()));
    }
    // Two masts and their bunting over the way.
    for (px, pz) in [(2.32, -1.28), (2.32, 1.28)] {
        trim.push(mast(
            [px, 0.0, pz],
            [px, FLOOR + 2.75, pz],
            0.05,
            Coat::White,
        ));
        trim.push(boss(
            [0.06; 3],
            [6, 10],
            [px, FLOOR + 2.77, pz],
            BANDS[(pz > 0.0) as usize + 1],
        ));
    }
    trim.extend(bunting(
        [2.32, FLOOR + 2.65, -1.28],
        [2.32, FLOOR + 2.65, 1.28],
        0.32,
        7,
        0.24,
        &BANDS,
    ));
    trim.extend(bunting(
        [2.32, FLOOR + 2.65, -1.28],
        [x + 1.45, FLOOR + 2.24, z - 0.45],
        0.26,
        7,
        0.24,
        &BANDS,
    ));

    // The giant ticket, on the hut's flank toward those who come.
    let ticket = [0.62, FLOOR, 1.05];
    trim.push(firm(slab(
        [0.09, 1.2, 0.09],
        [ticket[0], FLOOR + 0.5, ticket[2]],
        Coat::White,
    )));
    trim.extend(giant_ticket([ticket[0], FLOOR + 0.72, ticket[2] - 0.055]));
    parts.extend(tub([-2.12, FLOOR - 0.02, -1.05], 0.30, 2));
    parts.push(hoop(
        [R + 0.03, 0.03],
        [8, 32],
        [x, FLOOR + 2.30, z],
        Coat::Sky,
    ));
    parts.push(disc(
        0.16,
        0.05,
        20,
        [x, FLOOR + 2.16, z - R - 0.03],
        Coat::Orange,
    ));
    // One step up from the lawn.
    parts.push(firm(worn(
        [2.6, 0.5, 0.62],
        0.06,
        [0.9, 0.0, -1.72],
        Coat::Paving,
    )));
    parts.extend(bind(trim));
    let mut root = nest(sole, parts);
    attach(&mut root, footing(4.8, 2.9, [0.0, 0.0], 3.5));
    root
}

/// A ticket as large as a door, bites out of its ends, a dancer on it. It
/// hangs from the post behind it and is painted on both sides.
fn giant_ticket(at: [f32; 3]) -> Vec<Generator> {
    const SIZE: [f32; 2] = [0.86, 1.30];
    let bite = |x: f32, y: f32| {
        (0..5).map(move |k| {
            let a = std::f32::consts::PI * k as f32 / 4.0;
            let side = if y > 0.5 { 1.0 } else { -1.0 };
            [x - side * 0.16 * a.cos(), y - side * 0.10 * a.sin()]
        })
    };
    let mut outline = vec![[0.0, 1.0]];
    outline.extend(bite(0.5, 1.0));
    outline.extend([[1.0, 1.0], [1.0, 0.0]]);
    outline.extend(bite(0.5, 0.0));
    outline.push([0.0, 0.0]);
    let [x, y, z] = at;
    let mut parts = vec![set(sheet(SIZE, &outline, Coat::Yellow), at, quat_y(0.0))];
    for front in [true, false] {
        let turn = if front { 0.0 } else { std::f32::consts::PI };
        let out = if front { -0.004 } else { 0.004 };
        parts.push(Figure::Dancer.drawn(
            [x, y + 0.20, z + out],
            quat_y(turn),
            0.86,
            [Coat::Deep, Coat::Orange],
        ));
    }
    parts
}
