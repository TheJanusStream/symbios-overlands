//! The panes of rooms behind windows (#2172).
//!
//! A house is a shell: behind a window's glass stands a plane in the colour of a lit
//! or a dark room. On such a plane the walls' shader draws a room that is not there
//! (`assets/shaders/rooms.wesl`): it follows each pixel's line of sight through the
//! pane to the walls, the floor and the furniture it would meet. What it needs for
//! that is made here, from the mesh alone, so a record says nothing new and a world
//! saved long ago has its rooms too.
//!
//! - **Which planes** ([`kind_of`]): what wears one of the slots every building
//!   grammar keeps for a room, or a plain material that lights a room from dusk to
//!   dawn. Of its mesh every flat upright face of some size ([`furnish`]); the rest -
//!   a pane's edges, a strip of light, a round window - shows its colour as before.
//! - **What it is given**: UVs from the pane's own upper left corner in metres, its
//!   tangent along them, and a second pair, the same at all its corners: the pane's
//!   width and height with its lot and its kind beside them in [`STEP`]s. A mesh with
//!   that second pair draws rooms (`crate::weathered`).
//! - **Its lot** furnishes it: a number from where the pane stands in its building, so
//!   that the same house grown twice is furnished alike; the shader adds where the
//!   building stands, so that two copies of one house are not.

use bevy::math::{Vec2, Vec3};
use bevy::mesh::{Mesh, PrimitiveTopology, VertexAttributeValues};

use crate::pds::{SovereignMaterialSettings, SovereignTextureConfig};

/// What a pane's lot and kind are counted in beside its width and height (m).
/// `rooms.wesl` has the same, which a test pins.
pub(crate) const STEP: f32 = 64.0;

/// The least a pane measures either way to show a room (m): through less nobody looks
/// into one.
const LEAST_M: f32 = 0.45;

/// The most (m), under [`STEP`] with something to spare.
const MOST_M: f32 = 60.0;

/// The least share of its upright frame a pane fills: a gable's triangle fills half of
/// it, a slanting board next to nothing.
const LEAST_FILLED: f32 = 0.4;

/// How far from upright a pane may lean: the height its normal points up or down.
const MOST_LEAN: f32 = 0.35;

/// How many lots there are.
const LOTS: u32 = 256;

/// What a room is furnished as.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum RoomKind {
    /// Somebody lives there.
    Home,
    /// Shelves of goods, a counter.
    Shop,
    /// Lit in no colour a lamp or a candle has: not people's.
    Strange,
}

impl RoomKind {
    /// Its number in the shader.
    fn number(self) -> f32 {
        match self {
            RoomKind::Home => 0.0,
            RoomKind::Shop => 1.0,
            RoomKind::Strange => 2.0,
        }
    }
}

/// The room behind what wears `settings`, in a grammar's `slot` or on its own: `None`
/// for anything that is no room, or whose picture says what it is.
pub(crate) fn kind_of(
    slot: Option<&str>,
    settings: &SovereignMaterialSettings,
) -> Option<RoomKind> {
    if settings.texture != SovereignTextureConfig::None {
        return None;
    }
    let shop = match slot {
        Some("ShopLit") => true,
        Some("RoomLit" | "RoomDark") => false,
        _ if settings.lights_a_room() => false,
        _ => return None,
    };
    let [red, green, blue] = settings.emission_color.0;
    let strange = settings.emission_strength.0 > 0.0 && red < green.max(blue);
    // A shop's sign may be any colour, and so its light.
    Some(match (shop, strange) {
        (true, _) => RoomKind::Shop,
        (false, true) => RoomKind::Strange,
        (false, false) => RoomKind::Home,
    })
}

/// Give the panes of `mesh` their rooms (see the module docs): `false`, leaving it as
/// it is, where it has none or is no plain triangle list.
pub(crate) fn furnish(mesh: &mut Mesh, kind: RoomKind) -> bool {
    if mesh.primitive_topology() != PrimitiveTopology::TriangleList {
        return false;
    }
    let (Some(positions), Some(normals), Some(indices)) = (
        vectors(mesh, Mesh::ATTRIBUTE_POSITION),
        vectors(mesh, Mesh::ATTRIBUTE_NORMAL),
        mesh.indices()
            .map(|all| all.iter().map(|i| i as u32).collect::<Vec<u32>>()),
    ) else {
        return false;
    };
    if normals.len() != positions.len() || indices.iter().any(|&i| i as usize >= positions.len()) {
        return false;
    }
    let (
        Some(VertexAttributeValues::Float32x2(uvs)),
        Some(VertexAttributeValues::Float32x4(along)),
    ) = (
        mesh.attribute(Mesh::ATTRIBUTE_UV_0),
        mesh.attribute(Mesh::ATTRIBUTE_TANGENT),
    )
    else {
        return false;
    };
    let (mut uvs, mut along) = (uvs.clone(), along.clone());
    if uvs.len() != positions.len() || along.len() != positions.len() {
        return false;
    }

    let mut pairs = vec![[0.0f32; 2]; positions.len()];
    let mut any = false;
    for (face, triangles) in faces(positions.len(), &indices) {
        let normal = normals[face[0] as usize];
        let flat = face
            .iter()
            .all(|&i| normals[i as usize].dot(normal) > 0.9995);
        if !flat || normal.y.abs() > MOST_LEAN {
            continue;
        }
        // To the right of who looks at it, and up it.
        let right = Vec3::Y.cross(normal).normalize_or_zero();
        let up = normal.cross(right);
        let place = |i: u32| {
            let p = positions[i as usize];
            Vec2::new(p.dot(right), p.dot(up))
        };
        let (low, high) = face
            .iter()
            .map(|&i| place(i))
            .fold((Vec2::MAX, Vec2::MIN), |(low, high), p| {
                (low.min(p), high.max(p))
            });
        let size = high - low;
        if !(size.min_element() >= LEAST_M && size.max_element() <= MOST_M) {
            continue;
        }
        let filled: f32 = triangles
            .iter()
            .map(|t| {
                let [a, b, c] = t.map(place);
                (b - a).perp_dot(c - a).abs() * 0.5
            })
            .sum();
        if filled < LEAST_FILLED * size.x * size.y {
            continue;
        }
        any = true;
        let middle = (low + high) * 0.5;
        let at =
            right * middle.x + up * middle.y + normal * positions[face[0] as usize].dot(normal);
        let pair = [
            size.x + STEP * lot(at) as f32,
            size.y + STEP * kind.number(),
        ];
        for &i in &face {
            let p = place(i);
            let i = i as usize;
            uvs[i] = [p.x - low.x, high.y - p.y];
            // V runs down the pane, against `normal x right`.
            along[i] = [right.x, right.y, right.z, -1.0];
            pairs[i] = pair;
        }
    }
    if !any {
        return false;
    }
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uvs);
    mesh.insert_attribute(Mesh::ATTRIBUTE_TANGENT, along);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_1, pairs);
    true
}

/// Another lot for every pane of a `mesh` that is a part of something larger, by where
/// it stands in that: the panes of a house built of single boxes each know only
/// themselves.
pub(crate) fn let_anew(mesh: &mut Mesh, stands: Vec3) {
    let Some(VertexAttributeValues::Float32x2(pairs)) = mesh.attribute_mut(Mesh::ATTRIBUTE_UV_1)
    else {
        return;
    };
    let by = lot(stands);
    for pair in pairs.iter_mut().filter(|pair| pair[0] > 0.0) {
        let old = (pair[0] / STEP).floor();
        pair[0] += (((old as u32 + by) % LOTS) as f32 - old) * STEP;
    }
}

/// The lot of a pane whose middle stands at `at`: on a grid, so that what rounding
/// does to a place does not refurnish it.
fn lot(at: Vec3) -> u32 {
    let [x, y, z] = (at * 4.0).round().to_array().map(|c| c as i32 as u32);
    let mut lot =
        x.wrapping_mul(0x9E37_79B1) ^ y.wrapping_mul(0x85EB_CA77) ^ z.wrapping_mul(0xC2B2_AE3D);
    lot ^= lot >> 15;
    lot = lot.wrapping_mul(0x2C1B_3C6D);
    lot ^= lot >> 12;
    lot % LOTS
}

/// Each run of triangles that share corners: its corners and its triangles, in the
/// order they come.
fn faces(corners: usize, indices: &[u32]) -> Vec<(Vec<u32>, Vec<[u32; 3]>)> {
    let mut of: Vec<u32> = (0..corners as u32).collect();
    fn root(of: &mut [u32], mut i: u32) -> u32 {
        while of[i as usize] != i {
            of[i as usize] = of[of[i as usize] as usize];
            i = of[i as usize];
        }
        i
    }
    let (triangles, _) = indices.as_chunks::<3>();
    for &[a, b, c] in triangles {
        let a = root(&mut of, a);
        let b = root(&mut of, b);
        of[b as usize] = a;
        let c = root(&mut of, c);
        of[c as usize] = a;
    }
    let mut used = vec![false; corners];
    for &i in indices {
        used[i as usize] = true;
    }
    let mut place = vec![usize::MAX; corners];
    let mut out: Vec<(Vec<u32>, Vec<[u32; 3]>)> = Vec::new();
    for i in (0..corners as u32).filter(|&i| used[i as usize]) {
        let r = root(&mut of, i) as usize;
        if place[r] == usize::MAX {
            place[r] = out.len();
            out.push(Default::default());
        }
        out[place[r]].0.push(i);
    }
    for &triangle in triangles {
        let r = root(&mut of, triangle[0]) as usize;
        out[place[r]].1.push(triangle);
    }
    out
}

/// An attribute of three numbers a corner.
fn vectors(mesh: &Mesh, id: bevy::mesh::MeshVertexAttribute) -> Option<Vec<Vec3>> {
    match mesh.attribute(id) {
        Some(VertexAttributeValues::Float32x3(all)) => {
            Some(all.iter().map(|v| Vec3::from_array(*v)).collect())
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pds::{Fp, Fp3, ROOM_BY_DAY};
    use bevy::mesh::{MeshBuilder, Meshable};
    use bevy::prelude::{Cuboid, Sphere};

    const SHADER: &str = include_str!("../../assets/shaders/rooms.wesl");

    fn pane(size: Vec3) -> Mesh {
        Cuboid::from_size(size)
            .mesh()
            .build()
            .with_generated_tangents()
            .expect("a box has UVs")
    }

    fn pairs(mesh: &Mesh, id: bevy::mesh::MeshVertexAttribute) -> Vec<[f32; 2]> {
        match mesh.attribute(id) {
            Some(VertexAttributeValues::Float32x2(all)) => all.clone(),
            _ => Vec::new(),
        }
    }

    fn tangents(mesh: &Mesh) -> Vec<[f32; 4]> {
        match mesh.attribute(Mesh::ATTRIBUTE_TANGENT) {
            Some(VertexAttributeValues::Float32x4(all)) => all.clone(),
            _ => Vec::new(),
        }
    }

    /// A glow as the catalogue lights a room with.
    fn lit(color: [f32; 3]) -> SovereignMaterialSettings {
        SovereignMaterialSettings {
            base_color: Fp3(color.map(|c| c * ROOM_BY_DAY)),
            emission_color: Fp3(color),
            emission_strength: Fp(1.6),
            dusk_to_dawn: true,
            ..Default::default()
        }
    }

    /// The pane measures itself in metres from its upper left corner as one looks at
    /// it, whichever way it faces, and says the same at all its corners. Its edges,
    /// too narrow to look into, and its top show no room.
    #[test]
    fn a_pane_is_measured_from_its_upper_left_corner() {
        let mut mesh = pane(Vec3::new(1.2, 1.5, 0.06));
        assert!(furnish(&mut mesh, RoomKind::Shop));
        let at = vectors(&mesh, Mesh::ATTRIBUTE_POSITION).expect("positions");
        let normals = vectors(&mesh, Mesh::ATTRIBUTE_NORMAL).expect("normals");
        let uvs = pairs(&mesh, Mesh::ATTRIBUTE_UV_0);
        let rooms = pairs(&mesh, Mesh::ATTRIBUTE_UV_1);
        let along = tangents(&mesh);
        let mut seen = 0;
        for i in 0..at.len() {
            if normals[i].z.abs() < 0.5 {
                assert_eq!(rooms[i], [0.0, 0.0], "an edge has no room");
                continue;
            }
            seen += 1;
            // Looked at from in front, the viewer's right is +X; from behind, -X.
            let right = normals[i].z.signum();
            assert!((along[i][0] - right).abs() < 1e-5 && along[i][3] == -1.0);
            assert!((uvs[i][0] - (at[i].x * right + 0.6)).abs() < 1e-5);
            assert!((uvs[i][1] - (0.75 - at[i].y)).abs() < 1e-5);
            assert!((rooms[i][0].rem_euclid(STEP) - 1.2).abs() < 1e-3);
            assert!((rooms[i][1] - (1.5 + STEP * RoomKind::Shop.number())).abs() < 1e-4);
        }
        assert_eq!(seen, 8, "the front and the back");
    }

    /// Nobody looks into a room through a slit, a skylight or a lantern's side.
    #[test]
    fn what_is_small_or_leans_shows_no_room() {
        for (size, turned) in [
            (Vec3::new(0.3, 1.5, 0.06), 0.0),
            (Vec3::new(1.5, 0.3, 0.06), 0.0),
            (Vec3::new(70.0, 1.5, 0.06), 0.0),
            (Vec3::new(1.5, 1.5, 0.06), 0.6),
        ] {
            let mut mesh = pane(size).rotated_by(bevy::math::Quat::from_rotation_x(turned));
            assert!(!furnish(&mut mesh, RoomKind::Home), "{size} at {turned}");
            assert!(!mesh.contains_attribute(Mesh::ATTRIBUTE_UV_1));
        }
        let mut upright =
            pane(Vec3::new(1.5, 1.5, 0.06)).rotated_by(bevy::math::Quat::from_rotation_x(0.1));
        assert!(
            furnish(&mut upright, RoomKind::Home),
            "a little is a wall's"
        );
    }

    /// The corner of a round thing is shared by its sides: it has no pane.
    #[test]
    fn what_is_round_shows_no_room() {
        let mut ball = Sphere::new(1.0)
            .mesh()
            .uv(12, 8)
            .with_generated_tangents()
            .expect("a ball has UVs");
        assert!(!furnish(&mut ball, RoomKind::Home));
    }

    /// The boxes of a house built by hand are all alike to themselves: where each
    /// stands furnishes it, and its size and kind stay.
    #[test]
    fn a_pane_is_let_anew_where_it_stands() {
        let mut here = pane(Vec3::new(1.2, 1.5, 0.06));
        furnish(&mut here, RoomKind::Shop);
        let (mut there, mut again) = (here.clone(), here.clone());
        let_anew(&mut here, Vec3::new(1.0, 2.0, 3.0));
        let_anew(&mut there, Vec3::new(4.0, 2.0, 3.0));
        let_anew(&mut again, Vec3::new(1.01, 2.0, 3.0));
        let [here, there, again] =
            [here, there, again].map(|mesh| pairs(&mesh, Mesh::ATTRIBUTE_UV_1));
        assert_eq!(here, again, "a hair's breadth refurnishes nothing");
        assert_ne!(here, there);
        for (a, b) in here.iter().zip(&there) {
            assert_eq!(a[1], b[1]);
            if a[0] > 0.0 {
                assert!((a[0].rem_euclid(STEP) - 1.2).abs() < 1e-2);
                assert!((b[0].rem_euclid(STEP) - 1.2).abs() < 1e-2);
                assert!(a[0] < STEP * LOTS as f32 && b[0] < STEP * LOTS as f32);
            } else {
                assert_eq!(b[0], 0.0);
            }
        }
    }

    /// A slot every grammar keeps for a room shows one whatever its light; anything
    /// else only as the catalogue lights a room. A picture shows itself.
    #[test]
    fn a_room_is_told_by_its_slot_or_its_light() {
        let warm = lit([1.0, 0.56, 0.24]);
        let dark = SovereignMaterialSettings::default();
        assert_eq!(kind_of(Some("RoomLit"), &warm), Some(RoomKind::Home));
        assert_eq!(kind_of(Some("RoomDark"), &dark), Some(RoomKind::Home));
        assert_eq!(kind_of(Some("ShopLit"), &warm), Some(RoomKind::Shop));
        assert_eq!(kind_of(None, &warm), Some(RoomKind::Home));
        assert_eq!(kind_of(Some("Lamp"), &dark), None);
        assert_eq!(
            kind_of(Some("RoomLit"), &lit([0.2, 0.9, 0.7])),
            Some(RoomKind::Strange)
        );
        let lamp = SovereignMaterialSettings {
            base_color: warm.emission_color,
            ..warm.clone()
        };
        assert_eq!(
            kind_of(None, &lamp),
            None,
            "a lamp's glass is as bright by day"
        );
        let by_day = SovereignMaterialSettings {
            dusk_to_dawn: false,
            ..warm.clone()
        };
        assert_eq!(kind_of(None, &by_day), None);
        let painted = SovereignMaterialSettings {
            texture: SovereignTextureConfig::Window(Default::default()),
            ..warm
        };
        assert_eq!(kind_of(Some("RoomLit"), &painted), None);
    }

    /// The shader takes the pair apart by the same step and knows the kinds by the
    /// same numbers.
    #[test]
    fn the_shader_reads_what_is_written() {
        for line in [
            format!("const ROOM_STEP: f32 = {STEP:.1};"),
            format!("const KIND_SHOP: u32 = {}u;", RoomKind::Shop.number()),
            format!("const KIND_STRANGE: u32 = {}u;", RoomKind::Strange.number()),
        ] {
            assert!(SHADER.contains(&line), "{line}");
        }
    }
}
