//! What stands about at a festival (#972): banners, bunting, lamps on their
//! masts, nets, seats, balls and trees, each drawn once for the whole set.

use std::f32::consts::{FRAC_PI_2, TAU};

use bevy::math::Quat;

use crate::catalogue::items::fx::light::{Lamp, lit_at};
use crate::catalogue::items::util::{
    bind, boss, carried, cuboid_tapered, disc, drum, hoop, id_quat, jitter, limb, number, numbers,
    plus, prim, quat_y, sphere, tipped, turned, turning, upright, vane, with_cut,
};
use crate::pds::{Fp2, Fp3, Fp4, Generator, GeneratorKind};

use super::bands::sheet;
use super::cloth::{hung, rope};
use super::coats::Coat;

/// One grammar without anything solid, its materials by slot.
pub(super) fn grammar(rules: String, coats: &[(&str, Coat)], round: &[&str]) -> Generator {
    let kind = GeneratorKind::Shape {
        grammar_source: rules,
        root_rule: "Lot".to_string(),
        footprint: Fp3([0.001, 0.0, 0.001]),
        seed: 1,
        materials: coats
            .iter()
            .map(|(slot, coat)| (slot.to_string(), (*coat).into()))
            .collect(),
        round_meshes: round.iter().map(|mesh| mesh.to_string()).collect(),
        solid_meshes: vec!["None".to_string()],
    };
    prim(kind, [0.0; 3], id_quat())
}

/// How deep a [`rooted`] part has its foot (m).
const ROOT: f32 = 0.75;

/// A grammar drawn as it was, its foot in the ground: a town at war knocks
/// its parts askew, but not what stands as deep as a footing
/// (`pds::ruin::apply_ruin_level`). Paint on a floor needs it: tilted by a
/// hair it is gone.
pub(super) fn rooted(mut part: Generator) -> Generator {
    let up = number(part.transform.translation.0[1] + ROOT);
    let level = part.transform.rotation == id_quat();
    if let GeneratorKind::Shape { grammar_source, .. } = &mut part.kind
        && level
    {
        let (lot, rest) = grammar_source.split_once("-->").expect("a rule");
        *grammar_source = format!("{lot}-->Translate(0,{up},0) {}", rest.trim_start());
        part.transform.translation.0[1] = -ROOT;
    }
    part
}

pub(super) fn set(mut part: Generator, at: [f32; 3], turn: Fp4) -> Generator {
    part.transform.translation = Fp3(at);
    part.transform.rotation = turn;
    part
}

/// A tall banner, the festival's flag: a pole `high` on `foot`, and along its
/// upper part a cloth `size` wide and high in upright strips, which swings
/// round downwind.
pub(super) fn banner(foot: [f32; 3], high: f32, size: [f32; 2], coats: &[Coat]) -> Vec<Generator> {
    let [x, y, z] = foot;
    let [wide, tall] = size;
    let middle = y + high - 0.12 - tall / 2.0;
    let strip = wide / coats.len() as f32;
    let cloth = coats.iter().enumerate().map(|(i, coat)| {
        // Each strip a hair thicker than the next: no two share a face.
        let thick = 0.026 - 0.004 * i as f32;
        let mut kind = cuboid_tapered([strip, tall, thick], 0.0, (*coat).into());
        if let Some(torture) = kind.torture_mut() {
            torture.s_bend = Fp2([0.0, 0.07 * wide.sqrt()]);
        }
        prim(
            kind,
            [x + 0.06 + strip * (i as f32 + 0.5), middle, z],
            id_quat(),
        )
    });
    let mut cloth: Vec<Generator> = cloth.collect();
    // Two short arms hold it out from its pole.
    for up in [-0.36, 0.36] {
        let arm = cuboid_tapered([0.14, 0.03, 0.034], 0.0, Coat::White.into());
        cloth.push(prim(arm, [x + 0.07, middle + up * tall, z], id_quat()));
    }
    vec![
        limb(
            &[[x, y - 0.05, z, 0.048], [x, y + high, z, 0.030]],
            [8, 2],
            Coat::White,
        ),
        boss([0.065; 3], [6, 10], [x, y + high + 0.03, z], Coat::White),
        turning(
            drum(0.05, 0.10, 8, [x, middle, z], Coat::White),
            [0.0, 1.0, 0.0],
            vane([1.0, 0.0, 0.0]),
            cloth,
        ),
    ]
}

/// Three-cornered flags on a rope that hangs `sag` between two points.
pub(super) fn bunting(
    from: [f32; 3],
    to: [f32; 3],
    sag: f32,
    flags: usize,
    size: f32,
    coats: &[Coat],
) -> Vec<Generator> {
    let yaw = (from[2] - to[2]).atan2(to[0] - from[0]);
    let mut parts = vec![rope(from, to, sag, 0.012, Coat::White)];
    for i in 0..flags {
        let [x, y, z] = hung(from, to, sag, (i as f32 + 0.5) / flags as f32);
        let flag = sheet(
            [0.8 * size, size],
            &[[0.0, 1.0], [0.5, 0.0], [1.0, 1.0]],
            coats[i % coats.len()],
        );
        parts.push(set(flag, [x, y - size + 0.005, z], quat_y(yaw)));
    }
    parts
}

/// Seven lamps in a flower, `r` to its rim, on a white ring: a mast's head.
/// Its middle is at `at`, and it faces -Z until `turn` turns it. `light` is
/// the one real light its middle lamp carries, aimed in the piece's frame.
pub(super) fn flower(r: f32, at: [f32; 3], turn: Fp4, light: Option<Lamp>) -> Vec<Generator> {
    let small = 0.30 * r;
    let petals = |deep: f32, wide: f32, front: f32, slot: &str| {
        let calls: Vec<String> = (0..7)
            .map(|i| {
                let (out, a) = if i == 6 {
                    (0.0, 0.0)
                } else {
                    (0.64 * r, TAU * i as f32 / 6.0)
                };
                format!("~1:{slot}P({})", numbers(&[out * a.sin(), out * a.cos()]))
            })
            // The middle one's glass is a part of its own, for its light.
            .take(if slot == "F" { 6 } else { 7 })
            .collect();
        let d = number(2.0 * wide);
        format!(
            "{slot} --> Split(Z) {{ {} }}\n\
             {slot}P(x,y) --> Translate(x,y,{}) Rotate(0.7071,0.7071,0,0) Translate(-{d}/2,0,-{d}/2) Size({d},{},{d}) Mat(\"{slot}\") I(\"Disc\")",
            calls.join(" | "),
            number(front),
            number(deep),
        )
    };
    let cans = grammar(
        format!(
            "Lot --> Size(0.001,0.001,0.001) Split(Z) {{ ~1: C | ~1: F }}\n{}\n{}",
            petals(0.55 * small, small, -0.45 * small, "C"),
            petals(0.05, 0.80 * small, -0.45 * small - 0.03, "F"),
        ),
        &[("C", Coat::Deep), ("F", Coat::Flood)],
        &["Disc"],
    );
    let glass = disc(
        0.80 * small,
        0.05,
        14,
        [0.0, 0.0, -0.45 * small - 0.005],
        Coat::Flood,
    );
    let mut trim = vec![cans];
    for i in 0..3 {
        let a = TAU * i as f32 / 6.0;
        let end = [r * a.sin(), r * a.cos()];
        trim.push(limb(
            &[[end[0], end[1], 0.06, 0.03], [-end[0], -end[1], 0.06, 0.03]],
            [6, 2],
            Coat::White,
        ));
    }
    let mut parts = vec![tipped(
        hoop([r, 0.055 * r + 0.012], [8, 28], [0.0; 3], Coat::White),
        upright(),
    )];
    parts.extend(bind(trim));
    let mut parts = carried(parts, at, turn, 1.0);
    parts.extend(
        carried(vec![glass], at, turn, 1.0)
            .into_iter()
            .map(|glass| {
                let front = turned(turn, [0.0, 0.0, -0.45 * small - 0.05]);
                match light {
                    Some(lamp) => lit_at(glass, lamp, plus(at, front)),
                    None => glass,
                }
            }),
    );
    parts
}

/// A net of square meshes, `size` large and `mesh` apart, its lower left
/// corner's middle at the origin, in the plane of X and Y.
pub(super) fn net(size: [f32; 2], mesh: f32, cord: f32, coat: Coat) -> Generator {
    let [w, h, mesh, cord] = [size[0], size[1], mesh, cord].map(number);
    grammar(
        format!(
            "Lot --> Translate(-{w}/2,0,-{cord}/2) Size({w},{h},{cord}) Mat(\"A\") Split(Z) {{ ~1: Up | ~1: On }}\n\
             Up --> Repeat(X,{mesh}) {{ UpC }}\n\
             UpC --> Split(X) {{ {cord}: Cord | ~1: NIL }}\n\
             On --> Repeat(Y,{mesh}) {{ OnC }}\n\
             OnC --> Split(Y) {{ {cord}: Cord | ~1: NIL }}\n\
             Cord --> I(\"Bar\")"
        ),
        &[("A", coat)],
        &[],
    )
}

/// The confetti of a stand: which seats are laid, by share. The bowl drifts
/// from one mix into the next.
pub(super) const MIXES: [&str; 4] = [
    "46% Mat(\"S\") Seat | 22% Mat(\"D\") Seat | 16% Mat(\"W\") Seat | 10% Mat(\"L\") Seat | 6% Mat(\"Y\") Seat",
    "42% Mat(\"L\") Seat | 24% Mat(\"S\") Seat | 14% Mat(\"W\") Seat | 14% Mat(\"Y\") Seat | 6% Mat(\"P\") Seat",
    "44% Mat(\"Y\") Seat | 22% Mat(\"L\") Seat | 14% Mat(\"W\") Seat | 14% Mat(\"O\") Seat | 6% Mat(\"S\") Seat",
    "30% Mat(\"O\") Seat | 34% Mat(\"Y\") Seat | 16% Mat(\"W\") Seat | 12% Mat(\"S\") Seat | 8% Mat(\"L\") Seat",
];

/// The rules of one seat, 0.5 m wide and facing -Z, for a scope 0.62 high
/// and 0.44 deep: `Seat`. Its back goes down to the step it stands on.
pub(super) const SEAT: &str = "Seat --> Split(X) { 0.035: NIL | ~1: SeatIn | 0.035: NIL }\n\
     SeatIn --> Split(Z) { ~1: Pan | 0.05: Shell }\n\
     Pan --> Split(Y) { 0.24: NIL | 0.05: Shell | ~1: NIL }\n\
     Shell --> I(\"Shell\")";

/// The slots a mix draws from.
pub(super) const SEAT_COATS: [(&str, Coat); 7] = [
    ("S", Coat::Sky),
    ("D", Coat::Deep),
    ("W", Coat::White),
    ("L", Coat::Leaf),
    ("Y", Coat::Yellow),
    ("O", Coat::Orange),
    ("P", Coat::Pine),
];

/// A ball sewn of slices, their coats by turns.
pub(super) fn ball(at: [f32; 3], r: f32, coats: &[Coat]) -> Vec<Generator> {
    let share = 1.0 / coats.len() as f32;
    let slice = |(i, coat): (usize, &Coat)| {
        let kind = sphere(r, 6, (*coat).into());
        let cut = [i as f32 * share, (i + 1) as f32 * share];
        prim(with_cut(kind, cut, [0.0, 1.0], 0.0), at, tilt())
    };
    coats.iter().enumerate().map(slice).collect()
}

/// How a ball lies that has rolled to a stop.
fn tilt() -> Fp4 {
    Fp4(Quat::from_rotation_z(0.6)
        .mul_quat(Quat::from_rotation_x(0.4))
        .to_array())
}

/// A white tub of flowers, `r` wide, in the four colours.
pub(super) fn tub(at: [f32; 3], r: f32, salt: usize) -> Vec<Generator> {
    use crate::catalogue::items::util::{firm, thrown};
    let [x, y, z] = at;
    let high = 0.72 * r;
    let mut parts = vec![firm(thrown(
        &[
            (0.0, 0.0),
            (0.62 * r, 0.0),
            (0.90 * r, 0.45 * high),
            (r, high),
            (0.90 * r, high),
            (0.84 * r, 0.80 * high),
            (0.0, 0.80 * high),
        ],
        20,
        at,
        Coat::White,
    ))];
    // What is green between the leaves: a mound that carries them.
    parts.push(boss(
        [0.90 * r, 0.52 * r, 0.90 * r],
        [8, 14],
        [x, y + 0.78 * high, z],
        Coat::Shade,
    ));
    let calls: Vec<String> = (0..26)
        .map(|i| {
            let a = 2.399_963 * i as f32;
            let out = 0.80 * r * (i as f32 / 26.0).sqrt();
            let up =
                high * 1.05 + 0.34 * r * (1.0 - (out / r).powi(2)) + 0.10 * r * jitter(i, salt);
            let turn = Quat::from_rotation_y(a) * Quat::from_rotation_x(-1.1 + 0.4 * jitter(i, 7));
            let size = r * (0.36 + 0.06 * jitter(i, salt + 2));
            let put = numbers(&[
                out * a.cos(),
                up,
                out * a.sin(),
                turn.w,
                turn.x,
                turn.y,
                turn.z,
                size,
            ]);
            format!("~1:T({put})")
        })
        .collect();
    let bed = grammar(
        format!(
            "Lot --> Size(0.001,0.001,0.001) Split(Z) {{ {} }}\n\
             T(x,y,z,w,i,j,k,q) --> Translate(x,y,z) Rotate(w,i,j,k) Translate(-q/2,-q/2,0) Size(q,q,0.012) Tint\n\
             Tint --> 40% Mat(\"L\") Leaves | 22% Mat(\"Y\") Bloom | 20% Mat(\"O\") Bloom | 18% Mat(\"W\") Bloom\n\
             Leaves --> Polygon((0,0.3),(0.4,0.2),(0.5,0),(0.62,0.24),(1,0.34),(0.7,0.55),(0.8,1),(0.5,0.75),(0.2,0.95),(0.3,0.56)) I(\"Sheet\")\n\
             Bloom --> Polygon((0.35,0),(0.65,0),(0.7,0.25),(1,0.35),(0.92,0.65),(0.68,0.7),(0.5,1),(0.32,0.7),(0.08,0.65),(0,0.35),(0.3,0.25)) I(\"Sheet\")",
            calls.join(" | ")
        ),
        &[
            ("L", Coat::Shade),
            ("Y", Coat::Yellow),
            ("O", Coat::Orange),
            ("W", Coat::White),
        ],
        &[],
    );
    parts.push(set(bed, [x, y, z], id_quat()));
    parts
}

/// The turn that lays a face that looks to the front down flat, face up.
pub(super) fn laid() -> Fp4 {
    crate::catalogue::items::util::quat_x(FRAC_PI_2)
}
