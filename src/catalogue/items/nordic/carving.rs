//! What is cut, laid and painted on the steading's boards and stones (#972).
//!
//! A [`Carving`] is one grammar node of many small bits - bars, points,
//! plates - for a runic line, a shield's pattern or a tuft of grass is more
//! bits than a record has room for as parts of their own. A braid and a
//! [`ribbon`] are the North's interlace, swept: strands that really pass
//! over and under one another, half sunk in the board they are cut from.
//!
//! Everything faces the front (-Z) of its own frame, and nothing is solid.

use std::collections::HashMap;
use std::f32::consts::{FRAC_PI_2, TAU};

use bevy::math::{Mat3, Quat, Vec3};

use crate::catalogue::items::util::{limb, prim, quat_x};
use crate::pds::{Fp3, Fp4, Generator, GeneratorKind, PrimCommon, SovereignMaterialSettings};

use super::coats::Coat;

/// A number as short as three places write it: a grammar has 16 KiB.
fn n(v: f32) -> String {
    let long = format!("{v:.3}");
    let short = long.trim_end_matches('0').trim_end_matches('.');
    if short == "-0" { "0" } else { short }.to_string()
}

/// The turn whose Y runs along `along` and whose Z stays as near to `face`
/// as that lets it.
pub(in crate::catalogue::items) fn facing(along: Vec3, face: Vec3) -> Fp4 {
    let y = along.normalize();
    let mut z = face - y * face.dot(y);
    if z.length_squared() < 1.0e-4 {
        // It runs the way it should look: its upper side takes the face's place.
        z = Vec3::Y - y * y.y;
    }
    let z = z.normalize_or(Vec3::X);
    Fp4(Quat::from_mat3(&Mat3::from_cols(y.cross(z), y, z)).to_array())
}

/// The slots a node may name its coats by.
const SLOTS: [&str; 16] = [
    "A", "B", "C", "D", "E", "F", "G", "H", "I", "J", "K", "L", "M", "N", "O", "P",
];

/// One box or drum of a [`Carving`].
struct Bit {
    slot: usize,
    round: bool,
    corner: Vec3,
    size: [f32; 3],
    turn: Quat,
    taper: f32,
}

/// Many small bits in one node, drawn round the origin and set down by
/// [`at`](Carving::at) or [`each`](Carving::each).
#[derive(Default)]
pub(in crate::catalogue::items) struct Carving {
    bits: Vec<Bit>,
    coats: Vec<SovereignMaterialSettings>,
    solid: bool,
}

impl Carving {
    pub fn new() -> Self {
        Self::default()
    }

    /// One whose every bit is solid: posts, beams, boards.
    pub fn solid() -> Self {
        Self {
            solid: true,
            ..Self::default()
        }
    }

    /// A box, or a turned drum if `round`: `size` round `middle`, turned by
    /// `turn`, its top narrower by `taper`.
    fn bit(
        &mut self,
        coat: impl Into<SovereignMaterialSettings>,
        middle: [f32; 3],
        size: [f32; 3],
        taper: f32,
        turn: Fp4,
        round: bool,
    ) -> &mut Self {
        let coat = coat.into();
        let slot = self.coats.iter().position(|c| *c == coat);
        let slot = slot.unwrap_or_else(|| {
            self.coats.push(coat);
            self.coats.len() - 1
        });
        let turn = Quat::from_array(turn.0);
        self.bits.push(Bit {
            slot,
            round,
            corner: Vec3::from(middle) - turn * (Vec3::from(size) / 2.0),
            size,
            turn,
            taper,
        });
        self
    }

    /// A flat bar from `a` to `b`, `wide` across its run and `thick` toward
    /// the front.
    pub fn bar(
        &mut self,
        coat: impl Into<SovereignMaterialSettings>,
        a: [f32; 3],
        b: [f32; 3],
        [wide, thick]: [f32; 2],
    ) -> &mut Self {
        self.stroke(coat, a, b, [wide, thick], 0.0)
    }

    /// The same, narrowing toward `b`: 1 is a point.
    pub fn stroke(
        &mut self,
        coat: impl Into<SovereignMaterialSettings>,
        a: [f32; 3],
        b: [f32; 3],
        [wide, thick]: [f32; 2],
        taper: f32,
    ) -> &mut Self {
        let run = Vec3::from(b) - Vec3::from(a);
        let middle = ((Vec3::from(a) + Vec3::from(b)) / 2.0).to_array();
        let turn = facing(run, Vec3::Z);
        self.bit(
            coat,
            middle,
            [wide, run.length(), thick],
            taper,
            turn,
            false,
        )
    }

    /// An oval plate facing the front, `half` its half width and height.
    pub fn plate(&mut self, coat: Coat, at: [f32; 3], [rx, ry]: [f32; 2], thick: f32) -> &mut Self {
        self.knob(coat, at, [rx, ry], thick, 0.0)
    }

    /// The same, its face narrower than its back by `taper`: a boss.
    pub fn knob(
        &mut self,
        coat: Coat,
        at: [f32; 3],
        [rx, ry]: [f32; 2],
        thick: f32,
        taper: f32,
    ) -> &mut Self {
        let size = [2.0 * rx, thick, 2.0 * ry];
        self.bit(coat, at, size, taper, quat_x(-FRAC_PI_2), true)
    }

    /// An upright rod or a stem from `a` to `b`, round.
    pub fn rod(&mut self, coat: Coat, a: [f32; 3], b: [f32; 3], radius: f32) -> &mut Self {
        self.post(coat, a, b, radius, 0.0)
    }

    /// The same, narrowing toward `b` by the share `taper`.
    pub fn post(
        &mut self,
        coat: Coat,
        a: [f32; 3],
        b: [f32; 3],
        radius: f32,
        taper: f32,
    ) -> &mut Self {
        let run = Vec3::from(b) - Vec3::from(a);
        let middle = ((Vec3::from(a) + Vec3::from(b)) / 2.0).to_array();
        let turn = facing(run, Vec3::Z);
        let size = [2.0 * radius, run.length(), 2.0 * radius];
        self.bit(coat, middle, size, taper, turn, true)
    }

    /// `text` in runes along `path`, which runs as a reader's eye does: its
    /// letters `high`, cut with strokes `wide`, their faces at `z`.
    pub fn runes(
        &mut self,
        coat: Coat,
        text: &str,
        path: &[[f32; 2]],
        z: f32,
        [high, wide]: [f32; 2],
    ) -> &mut Self {
        let legs: Vec<([f32; 2], [f32; 2], f32)> = path
            .windows(2)
            .map(|leg| {
                let run = [leg[1][0] - leg[0][0], leg[1][1] - leg[0][1]];
                let long = run[0].hypot(run[1]);
                (leg[0], [run[0] / long, run[1] / long], long)
            })
            .collect();
        let whole: f32 = legs.iter().map(|leg| leg.2).sum();
        let count = text.chars().count();
        for (i, letter) in text.chars().enumerate() {
            let mut along = whole * (i as f32 + 0.5) / count as f32;
            let mut leg = legs[0];
            for l in &legs {
                leg = *l;
                if along <= l.2 {
                    break;
                }
                along -= l.2;
            }
            let ([x, y], [dx, dy], _) = leg;
            // The path is the letters' middle line; a reader sees +X to the
            // left, so up is a quarter turn the other way.
            let (up_x, up_y) = (dy, -dx);
            let point = |[across, rise]: [f32; 2]| {
                let (across, rise) = (across * high, (rise - 0.5) * high);
                [
                    x + dx * (along + across) + up_x * rise,
                    y + dy * (along + across) + up_y * rise,
                    z,
                ]
            };
            for (k, [a, b]) in rune(letter).iter().enumerate() {
                // Each stroke a hair deeper than the last: they cross.
                let mut a = point(*a);
                let mut b = point(*b);
                a[2] -= 0.002 * k as f32;
                b[2] -= 0.002 * k as f32;
                self.bar(coat, a, b, [wide, wide]);
            }
        }
        self
    }

    /// Set down once at `at`, turned by `turn`.
    pub fn at(&self, at: [f32; 3], turn: Fp4) -> Generator {
        self.each(&[(at, turn)])
    }

    /// The same bits at every one of `spots`, each with its own turn, all of
    /// it one node.
    ///
    /// A record has no room to spare and a grammar has rules with arguments:
    /// each kind of bit is one short rule, and a bit is one call of it.
    pub fn each(&self, spots: &[([f32; 3], Fp4)]) -> Generator {
        let home = spots[0].0;
        let calls = spots.iter().enumerate().map(|(i, (spot, turn))| {
            let [x, y, z] = [0, 1, 2].map(|k| spot[k] - home[k]);
            let [qx, qy, qz, qw] = turn.0;
            call("S", &[x - i as f32, y, z, qw, qx, qy, qz])
        });
        let mut rules = split("Lot", calls.collect());
        rules.push_str("\nS(x, y, z, w, a, b, c) --> Translate(x, y, z) Rotate(w, a, b, c) Bits\n");
        let mut kinds: Vec<(String, String)> = Vec::new();
        let mut calls = Vec::new();
        for (i, bit) in self.bits.iter().enumerate() {
            let turned = bit.turn.w.abs() < 0.99999;
            let tapered = bit.taper > 0.0;
            let slot = SLOTS[bit.slot];
            let name = format!(
                "{slot}{}",
                bit.round as u8 + 2 * turned as u8 + 4 * tapered as u8
            );
            let mut args = vec![bit.corner.x - i as f32, bit.corner.y, bit.corner.z];
            args.extend(bit.size);
            let mut rule = format!("{name}(x, y, z, u, v, t");
            if turned {
                args.extend([bit.turn.w, bit.turn.x, bit.turn.y, bit.turn.z]);
                rule.push_str(", w, a, b, c");
            }
            if tapered {
                args.push(bit.taper);
                rule.push_str(", k");
            }
            rule.push_str(&format!(") --> Mat(\"{slot}\") Translate(x, y, z) "));
            if turned {
                rule.push_str("Rotate(w, a, b, c) ");
            }
            rule.push_str("Size(u, v, t) ");
            if tapered {
                rule.push_str("Taper(k) ");
            }
            rule.push_str(if bit.round {
                "I(\"Disc\")"
            } else {
                "I(\"Bar\")"
            });
            calls.push(call(&name, &args));
            if !kinds.iter().any(|(known, _)| *known == name) {
                kinds.push((name, rule));
            }
        }
        rules.push_str(&split("Bits", calls));
        for (_, rule) in kinds {
            rules.push('\n');
            rules.push_str(&rule);
        }
        let materials: HashMap<String, SovereignMaterialSettings> = SLOTS
            .into_iter()
            .zip(&self.coats)
            .map(|(slot, coat)| (slot.to_string(), coat.clone()))
            .collect();
        // An empty list would say that nobody has thought about what is
        // solid here.
        let solid: &[&str] = if self.solid {
            &["Bar", "Disc"]
        } else {
            &["None"]
        };
        let kind = GeneratorKind::Shape {
            grammar_source: rules,
            root_rule: "Lot".to_string(),
            footprint: Fp3([1.0, 0.0, 1.0]),
            seed: 1,
            materials,
            round_meshes: vec!["Disc".to_string()],
            solid_meshes: solid.iter().map(|mesh| mesh.to_string()).collect(),
        };
        prim(kind, home, Fp4([0.0, 0.0, 0.0, 1.0]))
    }
}

/// A call of the rule `name`.
fn call(name: &str, args: &[f32]) -> String {
    let args: Vec<String> = args.iter().map(|v| n(*v)).collect();
    format!("{name}({})", args.join(","))
}

/// The rule `name`, which draws all of `calls` in one place: a grammar has
/// no other way to say "and".
fn split(name: &str, calls: Vec<String>) -> String {
    let count = calls.len();
    let calls: Vec<String> = calls.iter().map(|call| format!("1:{call}")).collect();
    format!(
        "{name} --> Size({count}, 1, 1) Split(X) {{ {} }}",
        calls.join("|")
    )
}

/// `parts` with every plain box among them gathered into a few nodes, the
/// solid ones apart: a hall has more boards than its record has room for as
/// parts of their own. What glows, bends, turns or carries another part
/// stays as it is.
pub(in crate::catalogue::items) fn joined(parts: Vec<Generator>) -> Vec<Generator> {
    // A grammar has 16 KiB, and a call takes up to 80 bytes.
    const MOST: usize = 150;
    let mut open = [Carving::solid(), Carving::new()];
    let mut done = Vec::new();
    for part in parts {
        let plain = match &part.kind {
            GeneratorKind::Cuboid { size, common } => {
                let bare = PrimCommon {
                    solid: common.solid,
                    ..PrimCommon::with_material(common.material.clone())
                };
                let kind = GeneratorKind::Cuboid {
                    size: *size,
                    common: bare,
                };
                let same = prim(kind, part.transform.translation.0, part.transform.rotation);
                (same == part && common.material.emission_strength.0 == 0.0)
                    .then(|| (size.0, common.solid, common.material.clone()))
            }
            _ => None,
        };
        let Some((size, solid, coat)) = plain else {
            done.push(part);
            continue;
        };
        let node = &mut open[!solid as usize];
        let (at, turn) = (part.transform.translation.0, part.transform.rotation);
        node.bit(coat, at, size, 0.0, turn, false);
        if node.bits.len() == MOST || node.coats.len() == SLOTS.len() {
            done.push(node.at([0.0; 3], quat_x(0.0)));
            node.bits.clear();
            node.coats.clear();
        }
    }
    done.extend(
        open.iter()
            .filter(|node| !node.bits.is_empty())
            .map(|node| node.at([0.0; 3], quat_x(0.0))),
    );
    done
}

/// The strokes of a letter of the younger futhark, its stave from (0, 0) to
/// (0, 1); `Z` is the yew rune of a word's end, `T` the thorn.
fn rune(letter: char) -> &'static [[[f32; 2]; 2]] {
    const STAVE: [[f32; 2]; 2] = [[0.0, 0.0], [0.0, 1.0]];
    match letter {
        'f' => &[
            STAVE,
            [[0.0, 0.45], [0.36, 0.95]],
            [[0.0, 0.15], [0.36, 0.65]],
        ],
        'u' => &[
            STAVE,
            [[0.0, 0.97], [0.34, 0.62]],
            [[0.34, 0.66], [0.34, 0.0]],
        ],
        'T' => &[
            STAVE,
            [[0.0, 0.82], [0.30, 0.52]],
            [[0.30, 0.52], [0.0, 0.22]],
        ],
        'o' => &[
            STAVE,
            [[-0.24, 0.86], [0.24, 0.62]],
            [[-0.24, 0.56], [0.24, 0.32]],
        ],
        'r' => &[
            STAVE,
            [[0.0, 0.97], [0.30, 0.74]],
            [[0.30, 0.74], [0.0, 0.50]],
            [[0.0, 0.50], [0.34, 0.02]],
        ],
        'k' => &[STAVE, [[0.0, 0.42], [0.36, 0.95]]],
        'h' => &[
            STAVE,
            [[-0.24, 0.72], [0.24, 0.30]],
            [[-0.24, 0.30], [0.24, 0.72]],
        ],
        'n' => &[STAVE, [[-0.22, 0.66], [0.22, 0.38]]],
        'a' => &[STAVE, [[-0.22, 0.38], [0.22, 0.66]]],
        's' => &[
            [[-0.14, 1.0], [-0.14, 0.45]],
            [[-0.14, 0.47], [0.14, 0.68]],
            [[0.14, 0.68], [0.14, 0.0]],
        ],
        't' => &[
            STAVE,
            [[0.0, 0.98], [-0.26, 0.70]],
            [[0.0, 0.98], [0.26, 0.70]],
        ],
        'b' => &[
            STAVE,
            [[0.0, 0.97], [0.28, 0.75]],
            [[0.28, 0.75], [0.0, 0.52]],
            [[0.0, 0.48], [0.28, 0.26]],
            [[0.28, 0.26], [0.0, 0.03]],
        ],
        'm' => &[
            STAVE,
            [[0.0, 0.48], [-0.26, 0.95]],
            [[0.0, 0.48], [0.26, 0.95]],
        ],
        'l' => &[STAVE, [[0.0, 0.98], [0.30, 0.68]]],
        'Z' => &[
            STAVE,
            [[0.0, 0.48], [-0.26, 0.04]],
            [[0.0, 0.48], [0.26, 0.04]],
        ],
        'i' => &[STAVE],
        _ => &[[[0.0, 0.42], [0.0, 0.56]]],
    }
}

// ---------------------------------------------------------------------------
// Interlace
// ---------------------------------------------------------------------------

/// A run of interlace along a board.
#[derive(Clone, Copy)]
pub(in crate::catalogue::items) struct Braid {
    /// Where it starts and ends, on the board's face.
    pub from: [f32; 3],
    pub to: [f32; 3],
    /// Which way the board looks.
    pub face: [f32; 3],
    /// Half how wide it swings, and half how thick a strand is.
    pub swing: f32,
    pub cord: f32,
    /// How often a strand swings to and fro, at most three times.
    pub waves: f32,
}

impl Braid {
    /// One strand in each of `coats`, passing over and under one another.
    pub fn of(self, coats: &[Coat]) -> Vec<Generator> {
        const STATIONS: usize = 16;
        let (from, to) = (Vec3::from(self.from), Vec3::from(self.to));
        let along = to - from;
        let front = Vec3::from(self.face).normalize();
        let across = front.cross(along.normalize());
        let strands = coats.len() as f32;
        // Two strands cross once a half wave, three twice.
        let weave = if coats.len() > 2 { 2.0 } else { 1.0 };
        let start = if coats.len() > 2 { 0.0 } else { FRAC_PI_2 };
        coats
            .iter()
            .enumerate()
            .map(|(k, coat)| {
                let phase = TAU * k as f32 / strands;
                let stations: Vec<[f32; 4]> = (0..STATIONS)
                    .map(|i| {
                        let t = i as f32 / (STATIONS - 1) as f32;
                        let turn = TAU * self.waves * t + phase;
                        let lift = self.cord * (0.15 + 0.62 * (weave * turn + start).sin());
                        let p = from + along * t + across * self.swing * turn.sin() + front * lift;
                        [p.x, p.y, p.z, self.cord]
                    })
                    .collect();
                limb(&stations, [6, 3], *coat)
            })
            .collect()
    }
}

/// A flat band through `points` - x, y and how far it lies over what it
/// crosses - on a stone's face at `z`, half as `wide`, standing `proud`.
pub(in crate::catalogue::items) fn ribbon(
    points: &[[f32; 3]],
    z: f32,
    [wide, proud]: [f32; 2],
    coat: Coat,
) -> Generator {
    let flat = proud / wide;
    let stations: Vec<[f32; 4]> = points
        .iter()
        .map(|[x, y, over]| [*x, *y, -over / flat, wide])
        .collect();
    let mut band = limb(&stations, [8, 4], coat);
    band.transform.scale = Fp3([1.0, 1.0, flat]);
    band.transform.translation = Fp3([0.0, 0.0, z]);
    band
}

/// A spiral in the plane of X and Y: `out` its first radius, wound inward
/// through `turns` from `start` round `hub`, `thick` at its start and a
/// third of that at its end.
pub(in crate::catalogue::items) fn curl(
    hub: [f32; 3],
    [out, thick]: [f32; 2],
    start: f32,
    turns: f32,
    coat: Coat,
) -> Generator {
    let stations: Vec<[f32; 4]> = (0..14)
        .map(|i| {
            let t = i as f32 / 13.0;
            let r = out * (1.0 - 0.80 * t);
            let turn = start + TAU * turns * t;
            [
                hub[0] + r * turn.cos(),
                hub[1] + r * turn.sin(),
                hub[2],
                thick * (1.0 - 0.62 * t),
            ]
        })
        .collect();
    limb(&stations, [8, 3], coat)
}

/// Points of an ellipse from `start` through `sweep`, for a [`ribbon`] or a
/// path of runes.
pub(in crate::catalogue::items) fn ring(
    middle: [f32; 2],
    half: [f32; 2],
    start: f32,
    sweep: f32,
    count: usize,
) -> Vec<[f32; 2]> {
    (0..count)
        .map(|i| {
            let turn = start + sweep * i as f32 / (count - 1) as f32;
            [
                middle[0] + half[0] * turn.cos(),
                middle[1] + half[1] * turn.sin(),
            ]
        })
        .collect()
}
