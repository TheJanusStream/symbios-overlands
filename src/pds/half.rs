//! One half of a way between two places (#2101): what a
//! [`GeneratorKind::Portal`] says beyond where it leads.
//!
//! A crossing is two halves, one in each region, each built by its own owner.
//! Whoever goes into the opening of the one comes out of the opening of the
//! other. Nothing joins them but the two records: this half says which half
//! it leads to, by region and by name, and the other says the same of this
//! one. **The far half leading back is its owner's yes**
//! ([`answer`]); no region ever writes into another.
//!
//! # The opening
//!
//! An opening stands on its node's origin, its floor's middle: `width` along
//! X, `height` up from the floor, `depth` along Z. Its **front is -Z**, as
//! every Catalogue thing's is, and one goes in from the front. Depth nought is
//! a line to cross; more is a space to be in - a ring on the grass, a cloud, a
//! cabin - and that may be entered from any side.
//!
//! # On the wire
//!
//! Five optional fields on the portal's own object, never a new `$type`: a
//! program that does not know one could not save the world at all (#1111).
//! Each is left out while it says nothing, so a portal without them keeps its
//! bytes and its behaviour. `target_pos` goes on holding the far half's last
//! known place, so that an older program, which reads past these fields, sets
//! its person down beside the right door.

use std::collections::HashMap;

use bevy::math::Affine3A;
use serde::{Deserialize, Serialize};

use super::generator::{Generator, GeneratorKind, Placement};
use super::room::RoomRecord;
use super::types::Fp3;

/// The opening of a half that gives none (m): wide and high enough for a
/// person and most animals, a line to cross.
pub const DEFAULT_SEAM: [f32; 3] = [3.0, 3.0, 0.0];

/// The most halves of one region that count. Those after it are not there to
/// arrive at.
pub const MOST_HALVES: usize = 256;

/// What a portal says of itself as one half of a crossing. All of it empty is
/// the portal there always was.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Half {
    /// What this half is called in its own region. Public, as everything in a
    /// region is.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub name: String,
    /// The name of the half it leads to, in the region `target_did`. Empty:
    /// a one-way entrance (with a region), or a place to arrive at only.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub to: String,
    /// The opening: its width, height and depth (m).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub seam: Option<Fp3>,
    /// The owner's own latch: nobody goes in here, and nobody comes out.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub shut: bool,
    /// The colour of the curtain that hangs before whoever goes in here while
    /// the other region is built (#2102): white frost, fire, the dark of a
    /// tunnel. Unset, the game's own.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub curtain: Option<Fp3>,
}

impl Half {
    /// The opening (m), or `None` for the portal there always was, which is
    /// touched rather than walked through. A colour alone makes none.
    pub fn opening(&self) -> Option<[f32; 3]> {
        let uncoloured = Self {
            curtain: None,
            ..self.clone()
        };
        (uncoloured != Self::default()).then(|| self.seam.map_or(DEFAULT_SEAM, |seam| seam.0))
    }
}

/// One half as it stands in a region's record.
#[derive(Clone, Debug, PartialEq)]
pub struct PlacedHalf {
    pub half: Half,
    /// The region it leads to; empty for one to arrive at only.
    pub target_did: String,
    /// The placement it stands in, and the way down that placement's tree.
    pub placement: usize,
    pub path: Vec<usize>,
    /// Its floor's middle in the region (m), as far as the record alone says:
    /// a thing that stands on the ground has its height over the ground here,
    /// for the ground is not in the record.
    pub at: [f32; 3],
    /// Its opening as it stands (m), scaled as what it stands in is.
    pub size: [f32; 3],
}

impl PlacedHalf {
    /// Whether it is only a place to arrive at.
    pub fn receives_only(&self) -> bool {
        self.target_did.is_empty() && self.half.to.is_empty()
    }
}

/// The halves of `record`, in the order that decides between two of one name:
/// **the first counts** - the placements in the record's order, and in each
/// the tree from the top down.
///
/// Only things placed one by one. What a scatter or a grid strews would be
/// one name in a hundred places; a half in one can be left by and not
/// arrived at.
///
/// At most [`MOST_HALVES`]: the record is somebody else's, and a hundred
/// thousand copies of a house would otherwise be as many answers to look
/// through.
pub fn halves_of(record: &RoomRecord) -> Vec<PlacedHalf> {
    let mut out = Vec::new();
    // What each generator holds, looked for once however often it is placed.
    let mut known: HashMap<&str, Vec<Within>> = HashMap::new();
    for (index, placement) in record.placements.iter().enumerate() {
        let Placement::Absolute {
            generator_ref,
            transform,
            size,
            ..
        } = placement
        else {
            continue;
        };
        let Some(tree) = record.generators.get(generator_ref) else {
            continue;
        };
        let within = known.entry(generator_ref).or_insert_with(|| {
            let mut found = Vec::new();
            walk(tree, &mut Vec::new(), Affine3A::IDENTITY, &mut found);
            found
        });
        if within.is_empty() {
            continue;
        }
        // The copy's own size, never `transform.scale`, which is written and
        // not drawn (#2080).
        let anchor = Affine3A::from_scale_rotation_translation(
            bevy::math::Vec3::splat(size.bounded().0),
            bevy::prelude::Transform::from(transform).rotation,
            bevy::math::Vec3::from_array(transform.translation.0),
        );
        for found in within.iter() {
            if out.len() == MOST_HALVES {
                return out;
            }
            let at = anchor * found.at;
            out.push(PlacedHalf {
                half: found.half.clone(),
                target_did: found.target_did.to_owned(),
                placement: index,
                path: found.path.clone(),
                at: at.translation.to_array(),
                size: [
                    found.size[0] * at.matrix3.x_axis.length(),
                    found.size[1] * at.matrix3.y_axis.length(),
                    found.size[2] * at.matrix3.z_axis.length(),
                ],
            });
        }
    }
    out
}

/// A half in a generator's tree, before it is placed.
struct Within<'a> {
    half: &'a Half,
    target_did: &'a str,
    path: Vec<usize>,
    at: Affine3A,
    size: [f32; 3],
}

fn walk<'a>(
    node: &'a Generator,
    path: &mut Vec<usize>,
    under: Affine3A,
    out: &mut Vec<Within<'a>>,
) {
    if out.len() == MOST_HALVES || !crate::pds::generator::spawns(&node.kind, path.is_empty()) {
        return;
    }
    let here = under * bevy::prelude::Transform::from(&node.transform).compute_affine();
    if let GeneratorKind::Portal {
        target_did, half, ..
    } = &node.kind
        && let Some(size) = half.opening()
    {
        out.push(Within {
            half,
            target_did,
            path: path.clone(),
            at: here,
            size,
        });
    }
    for (index, child) in node.children.iter().enumerate() {
        path.push(index);
        walk(child, path, here, out);
        path.pop();
    }
}

/// The half called `name` among `halves`: the first of that name.
pub fn half_named<'a>(halves: &'a [PlacedHalf], name: &str) -> Option<&'a PlacedHalf> {
    halves
        .iter()
        .find(|placed| !name.is_empty() && placed.half.name == name)
}

/// What the far region says to somebody who wants to come through.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FarAnswer {
    /// The half is there, leads back, and is open.
    Yes,
    /// Nothing there has that name.
    NobodyThere,
    /// It is there and leads somewhere else, or nowhere yet.
    LeadsElsewhere,
    /// Its owner has it shut.
    Shut,
}

/// Whether the half called `to` among the far region's `halves` takes in
/// somebody who comes from the half called `from` in the region `here`.
///
/// It does where it leads back: to that region and that half, or to that
/// region without naming a half. A half that leads nowhere is a place to
/// arrive at only, put up by its owner for exactly that, and takes in
/// everybody the region does.
pub fn answer(halves: &[PlacedHalf], to: &str, here: &str, from: &str) -> FarAnswer {
    answer_of(half_named(halves, to), here, from)
}

/// [`answer`] of the half itself, `None` where there is none of that name.
pub fn answer_of(far: Option<&PlacedHalf>, here: &str, from: &str) -> FarAnswer {
    let Some(far) = far else {
        return FarAnswer::NobodyThere;
    };
    let leads_back = far.target_did == here && (far.half.to.is_empty() || far.half.to == from);
    if !far.receives_only() && !leads_back {
        return FarAnswer::LeadsElsewhere;
    }
    if far.half.shut {
        return FarAnswer::Shut;
    }
    FarAnswer::Yes
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pds::types::{Fp4, TransformData};

    fn portal(did: &str, half: Half) -> Generator {
        Generator::from_kind(GeneratorKind::Portal {
            target_did: did.into(),
            target_pos: Fp3([1.0, 2.0, 3.0]),
            half,
        })
    }

    fn half(name: &str, to: &str) -> Half {
        Half {
            name: name.into(),
            to: to.into(),
            ..Default::default()
        }
    }

    /// **A portal nobody made a half of keeps its bytes**, and an old one
    /// reads as one.
    #[test]
    fn a_portal_without_the_fields_keeps_its_bytes() {
        let old = r#"{"$type":"network.symbios.gen.portal","target_did":"did:plc:a","target_pos":[10000,20000,30000]}"#;
        let read: Generator = serde_json::from_str(old).expect("an old portal reads");
        assert_eq!(read, portal("did:plc:a", Half::default()));
        assert_eq!(serde_json::to_string(&read).expect("writes"), old);
        assert_eq!(
            Half::default().opening(),
            None,
            "touched, not walked through"
        );
    }

    #[test]
    fn a_half_goes_out_and_comes_back() {
        let whole = portal(
            "did:plc:a",
            Half {
                name: "burrow".into(),
                to: "den".into(),
                seam: Some(Fp3([2.9, 2.9, 0.0])),
                shut: true,
                curtain: Some(Fp3([1.0, 0.4, 0.0])),
            },
        );
        let json = serde_json::to_string(&whole).expect("writes");
        for field in ["\"name\":\"burrow\"", "\"to\":\"den\"", "\"shut\":true"] {
            assert!(json.contains(field), "{json}");
        }
        assert!(json.contains("\"seam\":[29000,29000,0]"), "{json}");
        assert!(json.contains("\"curtain\":[10000,4000,0]"), "{json}");
        let back: Generator = serde_json::from_str(&json).expect("reads");
        assert_eq!(back, whole);
    }

    /// A colour says how the curtain looks, not that there is an opening.
    #[test]
    fn a_colour_alone_makes_no_opening() {
        let coloured = Half {
            curtain: Some(Fp3([1.0; 3])),
            ..Half::default()
        };
        assert_eq!(coloured.opening(), None);
    }

    /// What a program from before the fields makes of a half: the portal it
    /// knows. Its reader is written out here as it stood.
    #[test]
    fn an_older_program_reads_a_half_as_the_portal_it_knows() {
        #[derive(Deserialize, Debug, PartialEq)]
        #[serde(tag = "$type")]
        enum Then {
            #[serde(rename = "network.symbios.gen.portal")]
            Portal { target_did: String, target_pos: Fp3 },
        }
        let json = serde_json::to_string(&portal("did:plc:a", half("in", "out"))).expect("writes");
        assert_eq!(
            serde_json::from_str::<Then>(&json).expect("an older program reads it"),
            Then::Portal {
                target_did: "did:plc:a".into(),
                target_pos: Fp3([1.0, 2.0, 3.0]),
            }
        );
    }

    /// And saving over one is noticed: the guard of #2068 names each field
    /// that a reader without them would drop.
    #[test]
    fn the_save_guard_names_what_a_reader_without_them_would_drop() {
        #[derive(Serialize, Deserialize)]
        struct Then {
            #[serde(rename = "$type")]
            kind: String,
            target_did: String,
            target_pos: Fp3,
        }
        let raw = serde_json::to_value(portal("did:plc:a", half("in", "out"))).expect("writes");
        let mut lost = Vec::new();
        crate::pds::save_guard::lost_fields::<Then>(&raw, "\"door\"", &mut lost);
        lost.sort();
        assert_eq!(lost, ["\"name\" in \"door\"", "\"to\" in \"door\""]);
    }

    fn at(generator_ref: &str, x: f32, turn: [f32; 4]) -> Placement {
        Placement::Absolute {
            generator_ref: generator_ref.into(),
            transform: TransformData {
                translation: Fp3([x, 0.0, 0.0]),
                rotation: Fp4(turn),
                scale: Fp3([1.0; 3]),
            },
            snap_to_terrain: false,
            avoid_water: false,
            avoid_water_clearance: crate::pds::Fp(0.0),
            seed: None,
            params: Default::default(),
            size: Default::default(),
        }
    }

    /// A house with a half inside, placed twice: two of one name, and the
    /// first in the record's order counts.
    #[test]
    fn of_two_halves_of_one_name_the_first_placed_counts() {
        let mut house = Generator::default_cuboid();
        let mut inside = portal("", half("cellar", ""));
        inside.transform.translation = Fp3([0.0, 0.0, -2.0]);
        house.children.push(inside);
        let mut record = crate::pds::room::small_room::small_room();
        record.generators.insert("house".into(), house);
        let quarter = std::f32::consts::FRAC_1_SQRT_2;
        record.placements = vec![
            at("house", 10.0, [0.0, quarter, 0.0, quarter]),
            at("house", 50.0, [0.0, 0.0, 0.0, 1.0]),
        ];
        let halves = halves_of(&record);
        assert_eq!(halves.len(), 2);
        let first = half_named(&halves, "cellar").expect("it is there");
        assert_eq!((first.placement, first.path.as_slice()), (0, &[0][..]));
        // Turned a quarter to the left, 2 m ahead of the house is 2 m along -X.
        let [x, y, z] = first.at;
        assert!((x - 8.0).abs() < 1e-4 && y.abs() < 1e-4 && z.abs() < 1e-4);
        assert_eq!(half_named(&halves, ""), None, "no name is nobody's name");
    }

    /// A record is somebody else's: however many copies it places, the answer
    /// stays small enough to look through.
    #[test]
    fn no_more_halves_count_than_one_can_look_through() {
        let mut record = crate::pds::room::small_room::small_room();
        record
            .generators
            .insert("door".into(), portal("", half("cellar", "")));
        record.placements = (0..MOST_HALVES + 50)
            .map(|x| at("door", x as f32, [0.0, 0.0, 0.0, 1.0]))
            .collect();
        let halves = halves_of(&record);
        assert_eq!(halves.len(), MOST_HALVES);
        assert_eq!(halves[3].at, [3.0, 0.0, 0.0]);
    }

    /// Who is let in: the far half's leading back is its owner's yes.
    #[test]
    fn the_far_half_has_to_be_there_to_lead_back_and_to_be_open() {
        let here = "did:plc:here";
        let placed = |did: &str, half: Half| PlacedHalf {
            half,
            target_did: did.into(),
            placement: 0,
            path: Vec::new(),
            at: [0.0; 3],
            size: DEFAULT_SEAM,
        };
        let ask = |far: PlacedHalf| answer(&[far], "den", here, "burrow");
        assert_eq!(ask(placed(here, half("den", "burrow"))), FarAnswer::Yes);
        assert_eq!(ask(placed(here, half("den", ""))), FarAnswer::Yes);
        assert_eq!(ask(placed("", half("den", ""))), FarAnswer::Yes);
        assert_eq!(
            ask(placed(here, half("hole", "burrow"))),
            FarAnswer::NobodyThere
        );
        for (did, to) in [(here, "cellar"), ("did:plc:else", "burrow"), ("", "burrow")] {
            assert_eq!(
                ask(placed(did, half("den", to))),
                FarAnswer::LeadsElsewhere,
                "{did} {to}"
            );
        }
        let shut = Half {
            shut: true,
            ..half("den", "burrow")
        };
        assert_eq!(ask(placed(here, shut)), FarAnswer::Shut);
        assert_eq!(answer(&[], "den", here, "burrow"), FarAnswer::NobodyThere);
        assert_eq!(
            answer(&[placed("", half("", ""))], "", here, "burrow"),
            FarAnswer::NobodyThere,
            "a half without a name cannot be asked for"
        );
    }
}
