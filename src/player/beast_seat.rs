//! Where a four-legged body wears a prop (#1807, owner decision D9).
//!
//! The engine's landmarks follow the person rule on a beast - its Crown is
//! the occiput with the skull's axis for a direction, so `Socket::seat` lands
//! ahead of the face - and its node radii say nothing of a neck much deeper
//! than it is wide. So every seat here is read off what was built: the ear
//! joints in its rig, and the skin itself, cut by a plane or dropped onto along
//! a line.
//!
//! **Only off what a body keeps across the web's worker boundary** (#1813). A
//! body built on a worker comes back drawable and no more: its closed surface
//! (`Parts::body`) and its declared head (`Parts::beast`) stay behind, and a
//! seat read off them leaves a browser's beast wearing nothing. The rig and the
//! drawn meshes both arrive, and every client reads the same two.
//!
//! A seat is a local transform on the joint it rides, at rest, so it follows
//! the pose the way the skin nearest that joint does. Each rides the joint
//! that skin is bound to, which is the one a bone leads into: between the ears,
//! the head joint the ears hang from; a collar, the neck; a pad, the second
//! joint of the chest.
//!
//! **Standing fur counts as skin, pressed down** ([`PRESSED`]): on a wolf's
//! ruff a collar fitted to the skin is not to be seen for hair.

use std::borrow::Cow;
use std::ops::RangeInclusive;

use bevy::prelude::*;
use symbios_avatar::rig::Role;
use symbios_avatar::{Avatar, HeadKind, MeshKind, PolyMesh, Rig, Socket, Zone};

/// Air between a seat and the skin it stands on, in metres: a prop stands
/// on a head, where the person's seat keeps clear of a chest.
pub(super) const SKIN_AIR: f32 = 0.003;

/// How much of the length of a fur something worn over it leaves standing under
/// itself. Chosen by looking: at nothing a collar drowns in a ruff, at the whole
/// of it a saddle floats over the back.
pub(super) const PRESSED: f32 = 0.35;

/// The same for a collar. It lies loose in the longest fur an animal has, and
/// that closes over a narrow band where a pad's own weight parts it.
pub(super) const PRESSED_BY_A_COLLAR: f32 = 0.6;

/// How much roomier than the cut skin a fitted band runs, as a factor: the
/// section's facets lie inside the ellipse fitted to them, the band's own
/// facets do not.
pub(super) const BAND_EASE: f32 = 1.04;

/// How far from a bone a cut still counts as that bone's section, in measured
/// radii: far enough for a section off its bone, short of a head hanging past
/// the neck or a leg under the chest.
pub(super) const CUT_REACH: f32 = 1.7;

/// How far along the back the slope a pad lies at is read, in the trunk's
/// measured radii: about the pad's own length.
const PAD_RUN: f32 = 0.7;

/// How far of the way along that run a pad's fit also reads the barrel.
const PAD_FIT: f32 = 0.4;

/// Where the shoulder of a back is, out from its middle, as a share of half its
/// width: beside whatever stands along the spine.
const SHOULDER: f32 = 0.8;

/// How much higher than its shoulders let one expect a back must be before what
/// is on top is something that stands there, and not a hump.
const BLADES: f32 = 1.6;

/// How steep a back a pad on an animal lies on, rise over run: about eight
/// degrees. On a horse, whose withers stand up out of it, the back behind them
/// falls away by 20 to 30, and a pad put there faces the tail.
const PAD_LEVEL: f32 = 0.14;

/// In how many steps a pad looks for such a place between there and the hips.
const PAD_SLIPS: usize = 8;

/// The joint a beast wears `socket` at, or `None` for a head that declares no
/// ears.
pub(super) fn carrier(avatar: &Avatar, socket: Socket) -> Option<usize> {
    let on_the_first = match socket {
        Socket::Crown => Ears::of(&avatar.rig).map(|ears| ears.head),
        // The engine's back is the first joint of the chest. The pad lies on
        // the bone after it, whose skin the next joint carries: on the first,
        // a sitting dog's back swings out from under it.
        // A worn wing's joints are the chest's as well, and no part of it.
        Socket::Back => chest(&avatar.rig).nth(1),
        // The engine's neck is its lowest joint: down in a wolf's ruff, against
        // a pad's front edge, or in the opening of a tortoise's shell. A collar
        // goes higher, and round the first of several necks.
        Socket::Neck => neck_of_the_first(&avatar.rig),
        _ => socket.joint(&avatar.rig),
    }?;
    let beside = Beside::of(avatar).and_then(|beside| beside.joint(on_the_first));
    Some(beside.unwrap_or(on_the_first))
}

/// The upper joint of the first head's neck.
fn neck_of_the_first(rig: &Rig) -> Option<usize> {
    let mut necks = rig.in_zone(Zone::Neck).into_iter();
    necks.rfind(|&neck| !of_a_twin(rig, neck))
}

/// The trunk's own joints of the chest, tail to head.
fn chest(rig: &Rig) -> impl Iterator<Item = usize> + '_ {
    rig.trunk()
        .filter(|&joint| rig.joints[joint].zone == Zone::Chest)
}

/// Whether a joint is of a further head or tail, which goes with the first one's.
fn of_a_twin(rig: &Rig, joint: usize) -> bool {
    rig.twins.iter().any(|twin| twin.joint == joint)
}

/// The seat of a prop with an identity offset on a beast, in the rest frame
/// of `joint`, the socket's [`carrier`]. `None` for a socket a beast is not
/// dressed at, or a body whose skin there cannot be measured.
pub(super) fn seat(
    avatar: &Avatar,
    socket: Socket,
    joint: usize,
    fit_beast_mm: u32,
) -> Option<Transform> {
    let cut = (fit_beast_mm != 0).then_some(fit_beast_mm as f32 / 1000.0);
    // Measured on the first head's own joints either way: they are there on
    // every body.
    let beside = Beside::of(avatar);
    let first = beside.as_ref().and_then(|beside| beside.first(joint));
    let on = first.unwrap_or(joint);
    let seat = match socket {
        Socket::Crown => between_the_ears(avatar, on, cut),
        Socket::Neck => collar(avatar, on, cut),
        Socket::Back => saddle(avatar, on, cut),
        _ => None,
    }?;
    Some(match beside.filter(|_| first.is_some()) {
        Some(beside) => beside.set_down(seat, cut.is_some()),
        None => seat,
    })
}

/// The head a body wears things on whose first one is not drawn (#2134).
///
/// An even number of heads has none in the middle, where the first one stands:
/// its joints stay and its skin goes. Every further head is a copy of it,
/// turned about the root of its neck, set aside and a little smaller. So a seat
/// is measured with the copy's skin laid back where the first one's was, and
/// then set down on the copy.
struct Beside {
    /// Its joints, each with the first head's own that it goes with.
    joints: Vec<(usize, usize)>,
    /// How it stands: a point of the first head is turned so, sized so and
    /// moved so to be the same point of this one.
    turn: Quat,
    size: f32,
    off: Vec3,
}

impl Beside {
    /// The one of a body's further heads that stands nearest its middle.
    /// `None` for a body whose first head is drawn.
    fn of(avatar: &Avatar) -> Option<Self> {
        let rig = &avatar.rig;
        let neck = neck_of_the_first(rig)?;
        let twin = rig
            .twins
            .iter()
            .filter(|twin| twin.of == neck)
            .min_by(|a, b| {
                let aside = |joint: usize| rig.joints[joint].position.x.abs();
                aside(a.joint).total_cmp(&aside(b.joint))
            })?;
        if draws_the_first_head(avatar) {
            return None;
        }
        // Where a copy's joints begin: at the one hung on the body's own.
        let top = |mut joint: usize| {
            while let Some(up) = rig.joints[joint].parent.filter(|&up| of_a_twin(rig, up)) {
                joint = up;
            }
            joint
        };
        let root = top(twin.joint);
        let joints = rig
            .twins
            .iter()
            .filter(|own| top(own.joint) == root)
            .map(|own| (own.joint, own.of))
            .collect();
        let (own, first) = (rig.joints[twin.joint], rig.joints[neck]);
        let size = own.radius / first.radius;
        Some(Self {
            joints,
            turn: twin.turn,
            size,
            off: own.position - twin.turn * (first.position * size),
        })
    }

    /// Its joint that goes with this one of the first head's.
    fn joint(&self, first: usize) -> Option<usize> {
        let mut joints = self.joints.iter();
        joints.find(|own| own.1 == first).map(|own| own.0)
    }

    /// The first head's joint that this one of its own goes with.
    fn first(&self, joint: usize) -> Option<usize> {
        let mut joints = self.joints.iter();
        joints.find(|own| own.0 == joint).map(|own| own.1)
    }

    /// Where a point of it lies on the first head.
    fn laid_back(&self, at: Vec3) -> Vec3 {
        self.turn.inverse() * (at - self.off) / self.size
    }

    /// A seat on the first head's joint, on this one's. What is `cut` for an
    /// animal goes with the head's size, and anything else stays as authored.
    fn set_down(&self, seat: Transform, cut: bool) -> Transform {
        Transform {
            translation: self.turn * seat.translation * self.size,
            rotation: self.turn * seat.rotation,
            scale: if cut {
                seat.scale * self.size
            } else {
                seat.scale
            },
        }
    }
}

/// Whether any skin is drawn that the first head's own joints hold.
fn draws_the_first_head(avatar: &Avatar) -> bool {
    let rig = &avatar.rig;
    let of_it: Vec<bool> = (0..rig.joints.len())
        .map(|joint| rig.joints[joint].zone == Zone::Head && !of_a_twin(rig, joint))
        .collect();
    let mut skins = avatar
        .meshes
        .iter()
        .filter(|drawn| drawn.kind == MeshKind::Skin);
    skins.any(|drawn| {
        let mut corners = drawn.mesh.faces.iter().flatten();
        corners.any(|&corner| holder(&drawn.mesh, corner as usize).is_some_and(|own| of_it[own]))
    })
}

/// The joint that holds the most of a mesh's vertex.
fn holder(mesh: &PolyMesh, vertex: usize) -> Option<usize> {
    let hold = mesh.skin.get(vertex)?;
    let most = hold.iter().max_by(|a, b| a.weight.total_cmp(&b.weight));
    most.map(|own| usize::from(own.joint))
}

/// Between the ears: on the skin under the midpoint of the ear bases, facing
/// up. Read off the bases rather than the tips, which a rolled ear folds
/// anywhere. A prop cut for a beast scales with the span between them, and
/// anything else, the circlet, stays the size it was authored.
fn between_the_ears(avatar: &Avatar, joint: usize, across: Option<f32>) -> Option<Transform> {
    let ears = Ears::of(&avatar.rig)?;
    let head = avatar.rig.joints[joint];
    let middle = (ears.left + ears.right) * 0.5;
    let reach = avatar.parts.surface.widest(joint).max(head.radius);
    // Whatever of the head stands there, however high: an elephant's rises a
    // good way over its ears.
    let skin = Hide::of(avatar)
        .of_the_head(&avatar.rig)
        .under(middle, reach..=reach * 4.0)
        .unwrap_or(middle.y);
    let span = (ears.left - ears.right).length();
    Some(Transform {
        translation: Vec3::new(middle.x, skin + SKIN_AIR, middle.z) - head.position,
        rotation: Quat::IDENTITY,
        scale: Vec3::splat(across.map_or(1.0, |across| span / across)),
    })
}

/// A beast's ears, as its rig holds them.
struct Ears {
    /// The head joint they hang from.
    head: usize,
    /// One base, in body space.
    left: Vec3,
    /// The other.
    right: Vec3,
}

impl Ears {
    /// Found as the engine's own driver finds them: each base is the parent of
    /// a spring at an ear's tip, on a joint of a beast's head. `None` for a
    /// body with no such pair, whatever else hangs off its head.
    fn of(rig: &Rig) -> Option<Self> {
        let mut bases = Self::joints(rig)
            .into_iter()
            .filter(|&joint| rig.joints[joint].role != Role::Spring);
        let (left, right) = (bases.next()?, bases.next()?);
        Some(Self {
            head: rig.joints[left].parent?,
            left: rig.joints[left].position,
            right: rig.joints[right].position,
        })
    }

    /// The joints of both, base and tip: a spring at the end of a pair that
    /// hangs from the head, alone on its base. An elephant's trunk is a chain
    /// of springs, and none of its first two.
    fn joints(rig: &Rig) -> Vec<usize> {
        if rig.anatomy.head != HeadKind::Beast {
            return Vec::new();
        }
        let has_more = |tip: usize| rig.joints.iter().any(|joint| joint.parent == Some(tip));
        let mut joints = Vec::new();
        for (tip, own) in rig.joints.iter().enumerate() {
            let Some(base) = own.parent.filter(|_| own.role == Role::Spring) else {
                continue;
            };
            let from_the_head = rig.joints[base]
                .parent
                .is_some_and(|head| rig.joints[head].zone == Zone::Head);
            if from_the_head && !of_a_twin(rig, tip) && !has_more(tip) {
                joints.extend([base, tip]);
            }
        }
        joints.sort_unstable();
        joints
    }
}

/// The drawn skin, as far out as something worn on it lies.
struct Hide<'a> {
    /// Each mesh of it, and where its vertices are.
    meshes: Vec<(&'a PolyMesh, Cow<'a, [Vec3]>)>,
    /// Which joints hold what nothing is worn on: a further head's or tail's,
    /// since a collar cut to three necks at once would ring them all, and the
    /// ears', which a bow stands between and a collar lies under, however far
    /// an elephant's hang down.
    left_out: Vec<bool>,
    /// Which joints stand for one of the first head's, on a body that wears
    /// things on a further head: that one's skin is laid back in its place.
    beside: Vec<(usize, usize)>,
}

impl<'a> Hide<'a> {
    fn of(avatar: &'a Avatar) -> Self {
        Self::under_a_fur(avatar, PRESSED)
    }

    /// With so much of the fur's length left on it.
    fn under_a_fur(avatar: &'a Avatar, left: f32) -> Self {
        let beside = Beside::of(avatar);
        let meshes = avatar
            .meshes
            .iter()
            .filter(|drawn| drawn.kind == MeshKind::Skin)
            .map(|drawn| {
                let mesh = &drawn.mesh;
                // One mesh has the fur, a length to each of its vertices.
                let fur = avatar.pelt.as_ref().map(|pelt| &pelt.long);
                let mut lies = match fur.filter(|long| long.len() == mesh.positions.len()) {
                    Some(long) => mesh
                        .positions
                        .iter()
                        .zip(&mesh.normals)
                        .zip(long)
                        .map(|((&at, &out), &long)| at + out * (long * left))
                        .collect(),
                    None => Cow::Borrowed(mesh.positions.as_slice()),
                };
                if let Some(beside) = &beside {
                    for (vertex, at) in lies.to_mut().iter_mut().enumerate() {
                        let own = holder(mesh, vertex);
                        if own.is_some_and(|own| beside.first(own).is_some()) {
                            *at = beside.laid_back(*at);
                        }
                    }
                }
                (mesh, lies)
            })
            .collect();
        let mut left_out = vec![false; avatar.rig.joints.len()];
        for twin in &avatar.rig.twins {
            left_out[twin.joint] = true;
        }
        for ear in Ears::joints(&avatar.rig) {
            left_out[ear] = true;
        }
        let beside = beside.map_or_else(Vec::new, |beside| beside.joints);
        for &(joint, first) in &beside {
            left_out[joint] = left_out[first];
        }
        Self {
            meshes,
            left_out,
            beside,
        }
    }

    /// No more of it than the head's, and the upper end of the neck's, which
    /// holds the back of a short head.
    fn of_the_head(mut self, rig: &Rig) -> Self {
        let head = |joint: usize| rig.joints[joint].zone == Zone::Head;
        let mut stays: Vec<bool> = (0..rig.joints.len()).map(head).collect();
        for joint in (0..rig.joints.len()).filter(|&joint| head(joint)) {
            if let Some(parent) = rig.joints[joint].parent {
                stays[parent] = true;
            }
        }
        for &(joint, first) in &self.beside {
            stays[joint] = stays[first];
        }
        for (out, stays) in self.left_out.iter_mut().zip(stays) {
            *out |= !stays;
        }
        self
    }

    /// Whether a joint nothing is worn on holds this corner of a mesh.
    fn is_left_out(&self, mesh: &PolyMesh, corner: u32) -> bool {
        self.left_out.contains(&true)
            && holder(mesh, corner as usize).is_some_and(|own| self.left_out[own])
    }

    /// Every face, by the places of its corners.
    fn faces(&self) -> impl Iterator<Item = impl ExactSizeIterator<Item = Vec3> + Clone> {
        self.meshes.iter().flat_map(|(mesh, lies)| {
            mesh.faces
                .iter()
                .filter(|face| !face.iter().any(|&corner| self.is_left_out(mesh, corner)))
                .map(move |face| face.iter().map(move |&corner| lies[corner as usize]))
        })
    }

    /// The highest skin on the vertical line through `point`, no further below
    /// it and above it than `reach` says, in height: where something dropped
    /// there lands.
    fn under(&self, point: Vec3, reach: RangeInclusive<f32>) -> Option<f32> {
        let reach = -reach.start()..=*reach.end();
        let at = Vec2::new(point.x, point.z);
        let mut top: Option<f32> = None;
        for mut face in self.faces() {
            let (Some(corner), Some(mut b)) = (face.next(), face.next()) else {
                continue;
            };
            for c in face {
                if let Some(height) = height_on(at, corner, b, c)
                    && reach.contains(&(height - point.y))
                {
                    top = Some(top.map_or(height, |top| top.max(height)));
                }
                b = c;
            }
        }
        top
    }
}

/// Round the neck, at the joint the bone into it ends at: the point of the
/// neck a turn of that joint leaves where it is. Lined up with the bone and
/// centred on the section, which hangs off the bone on a deep neck, and
/// scaled across and through so the bore follows a horse's narrow, deep neck
/// as it does a cat's round one. The band's `+Z` turns to the throat.
///
/// It slips back along the bone to where that is thinnest, as a collar does: a
/// young one's neck is so short that its upper end is cut together with the
/// cheeks.
fn collar(avatar: &Avatar, neck: usize, across: Option<f32>) -> Option<Transform> {
    let rig = &avatar.rig;
    let (start, end) = rig.bone(neck);
    let axis = (end - start).try_normalize()?;
    let reach = avatar.parts.surface.radius(neck, 1.0) * CUT_REACH;
    let hide = Hide::under_a_fur(avatar, PRESSED_BY_A_COLLAR);
    let (at, section, (half_side, half_deep)) = [0.0f32, 0.2, 0.4, 0.6, 0.8]
        .into_iter()
        .filter_map(|slip| {
            let at = end.lerp(start, slip);
            let section = Section::cut(&hide, at, axis, reach)?;
            let half = section.half_extents();
            Some((at, section, half))
        })
        .min_by(|(_, _, a), (_, _, b)| (a.0 + a.1).total_cmp(&(b.0 + b.1)))?;
    let centre = section.centre();
    let fill = section.fill(centre, half_side, half_deep) * BAND_EASE;
    let bore = across? * 0.5;
    let scale_side = half_side * fill / bore;
    let scale_deep = half_deep * fill / bore;
    Some(Transform {
        translation: at + section.deep * centre - rig.joints[neck].position,
        rotation: Quat::from_rotation_arc(Vec3::Y, axis),
        scale: Vec3::new(scale_side, (scale_side * scale_deep).sqrt(), scale_deep),
    })
}

/// Over the back: the top of the skin between the first two joints of the
/// chest, behind the withers, facing up and pitched with the skin, with no
/// turn - a person's back faces behind them, a beast's the sky. Where that
/// slopes, further back, where a rider sits ([`PAD_LEVEL`]). The skin and not
/// the spine, whose first chest bone stands up to 30 degrees off a back that
/// barely slopes. Scaled across and down to the upper half of the trunk's
/// sections along the pad, so its arc lies on the barrel, and along by their
/// mean.
fn saddle(avatar: &Avatar, joint: usize, across: Option<f32>) -> Option<Transform> {
    let rig = &avatar.rig;
    let (start, end) = rig.bone(joint);
    let middle = (start + end) * 0.5;
    let widest = avatar.parts.surface.widest(joint);
    let hide = Hide::of(avatar);
    // A ruff is no slope: the pad lies along the back under it.
    let bare = Hide::under_a_fur(avatar, 0.0);
    // As far along as the pad runs, short of where the withers rise.
    let withers = rig
        .withers()
        .map_or(middle.z, |last| rig.joints[last].position.z);
    let run = (widest * PAD_RUN).min((withers - middle.z) * 0.9);
    let reach = widest * CUT_REACH;
    // Beside a sail or plates, on the barrel they stand on.
    let beside = Section::cut(&hide, middle, Vec3::Z, reach)
        .map(Section::over_the_spine)
        // Folded wings stand out from a body, and it is no blade between them.
        .filter(|section| rig.flier().is_none() && section.blades_from().is_some())
        .map_or(0.0, |section| section.half_extents().0 * SHOULDER);
    // Which way the skin runs there, tail to head.
    let lie = |at: Vec3| {
        let reach = widest * 1.5..=widest * 1.5;
        let skin = |z: f32| bare.under(Vec3::new(at.x + beside, at.y + widest, z), reach.clone());
        Vec3::new(0.0, skin(at.z + run)? - skin(at.z - run)?, 2.0 * run).try_normalize()
    };
    let mut at = middle;
    let mut along = (run > 0.0).then(|| lie(at)).flatten().unwrap_or(Vec3::Z);
    if (avatar.pelt.is_some() || beside > 0.0) && run > 0.0 {
        // The pad stays clear of the croup.
        let room = middle.z - spine_end(rig) - run;
        for slip in 1..=PAD_SLIPS {
            if room <= 0.0 || along.y.abs() <= PAD_LEVEL * along.z {
                break;
            }
            let z = middle.z - room * slip as f32 / PAD_SLIPS as f32;
            let there = on_the_spine(rig, z).unwrap_or(middle);
            if let Some(lies) = lie(there)
                && lies.y.abs() < along.y.abs()
            {
                (at, along) = (there, lies);
            }
        }
    }
    // Fitted a little either way of its middle, or the barrel's swell toward
    // the loin comes up through the rear of the cloth. To the whole of its
    // length it stands off the back like a box, and more so on one that bends.
    let mut section = Section::cut(&hide, at, along, reach)?;
    for end in [run * PAD_FIT, -run * PAD_FIT] {
        if let Some(cut) = Section::cut(&hide, at + along * end, along, reach) {
            section.points.extend(cut.points);
        }
    }
    section = section.over_the_spine();
    if beside > 0.0 {
        section = section.without_blades();
    }
    let (half_side, _) = section.half_extents();
    let high = section.points.iter().fold(0.0f32, |top, p| top.max(p.y));
    let fill = section.fill(0.0, half_side, high) * BAND_EASE;
    let radius = across? * 0.5;
    let scale_side = half_side * fill / radius;
    let scale_up = high * fill / radius;
    Some(Transform {
        translation: at + section.deep * (high * fill + SKIN_AIR) - end,
        rotation: Quat::from_rotation_arc(Vec3::Z, along),
        scale: Vec3::new(scale_side, scale_up, (scale_side * scale_up).sqrt()),
    })
}

/// The joints the trunk runs along, tail to head.
fn spine(rig: &Rig) -> Vec<Vec3> {
    let mut spine: Vec<Vec3> = rig
        .trunk()
        .filter(|&joint| !of_a_twin(rig, joint))
        .map(|joint| rig.joints[joint].position)
        .collect();
    spine.sort_by(|a, b| a.z.total_cmp(&b.z));
    spine
}

/// Where the trunk ends at the hips, along the body.
fn spine_end(rig: &Rig) -> f32 {
    spine(rig).first().map_or(0.0, |hips| hips.z)
}

/// The point of the spine so far along the body, if it reaches there.
fn on_the_spine(rig: &Rig, z: f32) -> Option<Vec3> {
    spine(rig).windows(2).find_map(|bone| {
        let (behind, ahead) = (bone[0], bone[1]);
        let share = (z - behind.z) / (ahead.z - behind.z);
        (0.0..=1.0)
            .contains(&share)
            .then(|| behind.lerp(ahead, share))
    })
}

/// The skin a plane cuts round a bone: every point where an edge of the body
/// crosses it, in the plane's own two directions.
struct Section {
    /// The cut, `x` across the body and `y` along [`Self::deep`].
    points: Vec<Vec2>,
    /// The plane's direction through the body's midline, toward the back of
    /// a neck and the top of a trunk.
    deep: Vec3,
}

impl Section {
    /// Cuts the body's skin through `at`, square to `axis`, keeping what
    /// stands within `reach` of `at`. `None` for a plane that finds no skin.
    fn cut(hide: &Hide, at: Vec3, axis: Vec3, reach: f32) -> Option<Self> {
        let deep = axis.cross(Vec3::X).try_normalize()?;
        let mut points = Vec::new();
        for face in hide.faces() {
            for (a, b) in face.clone().zip(face.clone().cycle().skip(1)) {
                let (above, below) = ((a - at).dot(axis), (b - at).dot(axis));
                if above * below >= 0.0 {
                    continue;
                }
                let crossing = a + (b - a) * (above / (above - below)) - at;
                if crossing.length() <= reach {
                    points.push(Vec2::new(crossing.x, crossing.dot(deep)));
                }
            }
        }
        (!points.is_empty()).then_some(Self { points, deep })
    }

    /// The half of the section above the bone, which is the half a pad lies on.
    fn over_the_spine(mut self) -> Self {
        self.points.retain(|point| point.y >= 0.0);
        self
    }

    /// How high over the bone begins what stands up from this upper half of a
    /// section and is no part of its barrel, a spinosaurus' sail or a
    /// stegosaurus' plates: well over what the barrel's shoulders let one expect
    /// of its top. `None` where nothing does.
    fn blades_from(&self) -> Option<f32> {
        let side = self.half_extents().0;
        let over_the_shoulders = self.points.iter().filter_map(|p| {
            let out = p.x.abs() / side;
            // An ellipse through this point of a shoulder is so high.
            (SHOULDER - 0.1..=SHOULDER + 0.12)
                .contains(&out)
                .then(|| p.y / (1.0 - out * out).sqrt())
        });
        let barrel = over_the_shoulders.fold(0.0, f32::max);
        let (_, top) = self.span();
        (barrel > 0.0 && top > barrel * BLADES).then_some(barrel * 1.1)
    }

    /// Without them: a pad lies on the barrel, and they come up through it.
    fn without_blades(mut self) -> Self {
        if let Some(from) = self.blades_from() {
            self.points.retain(|point| point.y <= from);
        }
        self
    }

    /// The section's half width across the body and half depth through it.
    fn half_extents(&self) -> (f32, f32) {
        let side = self
            .points
            .iter()
            .fold(0.0f32, |side, p| side.max(p.x.abs()));
        let (low, high) = self.span();
        (side, (high - low) * 0.5)
    }

    /// The middle of the section along [`Self::deep`].
    fn centre(&self) -> f32 {
        let (low, high) = self.span();
        (low + high) * 0.5
    }

    fn span(&self) -> (f32, f32) {
        self.points
            .iter()
            .fold((f32::MAX, f32::MIN), |(low, high), p| {
                (low.min(p.y), high.max(p.y))
            })
    }

    /// How far an ellipse of these half extents about `centre` must grow to
    /// hold every point of the cut.
    fn fill(&self, centre: f32, half_side: f32, half_deep: f32) -> f32 {
        self.points.iter().fold(0.0f32, |fill, p| {
            fill.max(Vec2::new(p.x / half_side, (p.y - centre) / half_deep).length())
        })
    }
}

/// The height of a triangle over the point `at` of the ground plane, if it
/// lies over it.
pub(super) fn height_on(at: Vec2, a: Vec3, b: Vec3, c: Vec3) -> Option<f32> {
    let flat = |p: Vec3| Vec2::new(p.x, p.z);
    let (u, v, w) = (flat(b) - flat(a), flat(c) - flat(a), at - flat(a));
    let area = u.perp_dot(v);
    if area.abs() <= f32::EPSILON {
        return None;
    }
    let (s, t) = (w.perp_dot(v) / area, u.perp_dot(w) / area);
    // Over an edge it lies over both sides of it: down the middle of a face the
    // line runs along edges, and what neither side took it fell through.
    const EDGE: f32 = 1e-4;
    (s >= -EDGE && t >= -EDGE && s + t <= 1.0 + EDGE)
        .then_some(a.y + (b.y - a.y) * s + (c.y - a.y) * t)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pds::avatar::EngineAvatarRecord;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::{Arc, Mutex, OnceLock, PoisonError, Weak};
    use symbios_avatar::{Archetype, AvatarConfig};

    /// Rolls the seats are judged over, whichever animals they are: some four
    /// of each species, beside the dinosaurs.
    const ROLLS: i64 = 140;
    const EAR_SPAN_MM: u32 = 140;
    const BORE_MM: u32 = 200;
    const WIDTH_MM: u32 = 600;

    /// [`ROLLS`] of the engine's own rolled animals, as they fall: every
    /// species, crosses among them, and what a fable gives them.
    ///
    /// The tests that only look at them share them: whichever run at once
    /// build the bodies between them, each taking the next that nobody has
    /// begun, and they go when the last test is done with them.
    fn rolled() -> Arc<Rolled> {
        static SHARED: Mutex<Weak<Rolled>> = Mutex::new(Weak::new());
        let rolled = {
            let mut shared = SHARED.lock().unwrap_or_else(PoisonError::into_inner);
            shared.upgrade().unwrap_or_else(|| {
                let mut records: Vec<_> = (0..ROLLS).map(rolled_from).collect();
                records.extend(dinosaurs());
                let rolled = Arc::new(Rolled {
                    built: records.iter().map(|_| OnceLock::new()).collect(),
                    records,
                    next: AtomicUsize::new(0),
                });
                *shared = Arc::downgrade(&rolled);
                rolled
            })
        };
        loop {
            let at = rolled.next.fetch_add(1, Ordering::Relaxed);
            if at >= rolled.records.len() {
                break rolled;
            }
            rolled.body(at);
        }
    }

    /// The rolls the tests share, each built once.
    struct Rolled {
        records: Vec<(String, EngineAvatarRecord)>,
        built: Vec<OnceLock<Avatar>>,
        /// The next that nobody has begun to build.
        next: AtomicUsize,
    }

    impl Rolled {
        /// The body `at`: built here, or waited for where another test is at
        /// it.
        fn body(&self, at: usize) -> &Avatar {
            self.built[at].get_or_init(|| build(&self.records[at].1))
        }

        fn iter(&self) -> impl Iterator<Item = (&str, &Avatar)> {
            (0..self.records.len()).map(|at| (self.records[at].0.as_str(), self.body(at)))
        }
    }

    fn build(record: &EngineAvatarRecord) -> Avatar {
        let config = AvatarConfig {
            atlas: 16,
            ..Default::default()
        };
        Avatar::build_with(record, &config).expect("a rolled beast builds")
    }

    /// Notes what does not hold, so that one run says every animal it does not
    /// hold for.
    macro_rules! hold {
        ($wrong:ident, $holds:expr, $($said:tt)+) => {
            let holds: bool = $holds;
            if !holds {
                $wrong.push(format!($($said)+));
            }
        };
    }

    /// The animal `seed` rolls, and what it is.
    fn rolled_from(seed: i64) -> (String, EngineAvatarRecord) {
        let mut record = EngineAvatarRecord {
            archetype: Archetype::Animal(Default::default()),
            ..EngineAvatarRecord::default()
        };
        record.reroll(seed);
        let Archetype::Animal(params) = &record.archetype else {
            panic!("a re-roll keeps the plan");
        };
        (format!("{} {seed}", params.species), record)
    }

    /// One of each species of dinosaur, which the rolls do not reach.
    fn dinosaurs() -> impl Iterator<Item = (String, EngineAvatarRecord)> {
        let all = symbios_avatar::animal::species::ALL.iter();
        let these = all.filter(|own| own.family.is_dinosaur() && !own.family.flies());
        these.map(|own| {
            let body = crate::pds::avatar::locomotion::default_animal(own.name);
            (own.name.to_owned(), body)
        })
    }

    fn world_of(avatar: &Avatar, joint: usize, seat: &Transform) -> Vec3 {
        avatar.rig.joints[joint].position + seat.translation
    }

    /// **Between the ears, on the skull, on every roll** (#1807): the
    /// midpoint of the bases whatever the ears' shape or size, with no skin
    /// over it and skin close under it. The engine's Crown seat lands ahead of
    /// the face and the first assert is what says so. The circlet, which is
    /// not cut for a beast, keeps its authored size.
    #[test]
    fn a_crown_seat_stands_on_the_skull_between_the_ears() {
        let mut wrong = Vec::new();
        for (family, avatar) in rolled().iter() {
            let rig = &avatar.rig;
            let joint = carrier(avatar, Socket::Crown).expect("ears");
            let seated = seat(avatar, Socket::Crown, joint, EAR_SPAN_MM).expect("a seat");
            let at = world_of(avatar, joint, &seated);
            let Ears { left, right, .. } = Ears::of(rig).expect("ears");
            let middle = (left + right) * 0.5;
            let span = (left - right).length();
            hold!(
                wrong,
                (at.x - middle.x).abs() < 0.001 && (at.z - middle.z).abs() < 0.001,
                "{family}: the seat {at} is not over the ears' midpoint {middle}"
            );
            let hit = rig.nearest_bone(at);
            // A hedgehog's ears stand at the back of its small head, over the
            // end of the neck.
            hold!(
                wrong,
                matches!(rig.joints[hit.joint].zone, Zone::Head | Zone::Neck),
                "{family}: the seat is nearest {:?}",
                rig.joints[hit.joint].zone
            );
            // The head's own skin there, and not the ears, which on a hare
            // stand closer together than a bow is wide.
            let head = Hide::under_a_fur(avatar, 0.0).of_the_head(rig);
            let near: Vec<Vec3> = head
                .faces()
                .flatten()
                .filter(|p| {
                    Vec2::new(p.x - at.x, p.z - at.z).length() < span * 0.2
                        && (p.y - at.y).abs() < span * 1.5
                })
                .collect();
            let above = near.iter().map(|p| p.y - at.y).fold(f32::MIN, f32::max);
            // A pachycephalosaurus' dome has corners far apart, so by its faces.
            let below = head
                .under(at, span..=0.0)
                .map_or(f32::MAX, |skin| at.y - skin);
            hold!(
                wrong,
                above < span * 0.15,
                "{family}: skin stands {above:.3} m over a seat on a {span:.3} m span"
            );
            hold!(
                wrong,
                below < span * 0.35,
                "{family}: the seat floats {below:.3} m over a {span:.3} m span's skin"
            );
            hold!(
                wrong,
                (seated.scale.x - span / 0.14).abs() < 1e-4 && seated.rotation == Quat::IDENTITY,
                "{family}: a bow's scale {} on a {span:.3} m span",
                seated.scale
            );
            let circlet = seat(avatar, Socket::Crown, joint, 0).expect("a seat");
            assert_eq!(circlet.scale, Vec3::ONE, "{family}: the circlet resized");
        }
        assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    }

    /// **A collar rings the neck, on every roll** (#1807): lined up with the
    /// bone, its `+Z` at the throat, and its bore holding every point of the
    /// skin's cut while hugging at least one - from a cat's round neck to a
    /// horse's deep one, which a uniform ring leaves hanging off the sides.
    #[test]
    fn a_collar_rings_the_neck_and_holds_its_skin() {
        let mut wrong = Vec::new();
        let bore = BORE_MM as f32 / 2000.0;
        for (family, avatar) in rolled().iter() {
            let rig = &avatar.rig;
            let neck = carrier(avatar, Socket::Neck).expect("a neck");
            assert_eq!(rig.joints[neck].zone, Zone::Neck);
            let seated = seat(avatar, Socket::Neck, neck, BORE_MM).expect("a seat");
            let at = world_of(avatar, neck, &seated);
            let (start, end) = rig.bone(neck);
            let axis = (end - start).normalize();
            let ring_axis = seated.rotation * Vec3::Y;
            hold!(
                wrong,
                ring_axis.dot(axis) > 0.9999,
                "{family}: the ring lies at {ring_axis} on a bone along {axis}"
            );
            let reach = avatar.parts.surface.radius(neck, 1.0) * CUT_REACH;
            let end = end + axis * (at - end).dot(axis);
            let hide = Hide::under_a_fur(avatar, PRESSED_BY_A_COLLAR);
            let section = Section::cut(&hide, end, axis, reach).expect("a neck's skin");
            let throat = seated.rotation * Vec3::Z;
            hold!(
                wrong,
                throat.dot(section.deep) < -0.99,
                "{family}: the buckle faces {throat}, the crest is {}",
                section.deep
            );
            // The ring's own bore, in the plane: every point of the cut lies
            // in it, and the tightest within a tenth of it.
            let across = bore * seated.scale.x;
            let through = bore * seated.scale.z;
            let centre = (at - end).dot(section.deep);
            let filled = section.points.iter().fold(0.0f32, |most, p| {
                most.max(Vec2::new(p.x / across, (p.y - centre) / through).length())
            });
            hold!(
                wrong,
                filled <= 1.0 && filled > 0.9,
                "{family}: the skin fills {filled:.3} of the bore"
            );
            // And by the engine's own measure of the neck, independent of the
            // cut: a collar the size of the neck and not of something else, on a
            // mammoth of the neck in its wool.
            let measured = avatar.parts.surface.radius(neck, 1.0);
            hold!(
                wrong,
                through > measured * 0.5 && through < measured * 2.5,
                "{family}: a {through:.3} m bore on a {measured:.3} m neck"
            );
            hold!(
                wrong,
                across > measured * 0.35 && across < measured * 2.5,
                "{family}: a {across:.3} m bore across a {measured:.3} m neck"
            );
            let hit = rig.nearest_bone(at);
            // On the joint, the bones in and out of it tie, and the bone out
            // of it is the rest of the neck, though it leads into the head. A
            // sheep's is so short that the skull is as near.
            let up = |joint: usize| rig.joints[joint].parent;
            let at_neck = |joint: usize| {
                joint == neck || up(joint) == Some(neck) || up(joint).and_then(up) == Some(neck)
            };
            hold!(
                wrong,
                at_neck(hit.joint),
                "{family}: the collar stands nearest {:?}",
                rig.joints[hit.joint].zone
            );
        }
        assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    }

    /// **A body of many heads wears a bow and a collar on one that is there**
    /// (#2134): with three or five the first, in the middle, as with one; with
    /// two or four, where none stands in the middle, the one nearest to it, and
    /// just as that species wears them on its only head, turned and sized with
    /// the copy.
    #[test]
    fn many_heads_wear_a_bow_and_a_collar_on_one_that_is_drawn() {
        let mut wrong = Vec::new();
        let of = |species: &str, heads: u8| {
            let animal = symbios_avatar::AnimalParams {
                species: species.to_owned(),
                heads,
                ..Default::default()
            };
            build(&EngineAvatarRecord {
                archetype: Archetype::Animal(animal),
                ..EngineAvatarRecord::default()
            })
        };
        const SOCKETS: [(Socket, u32); 3] = [
            (Socket::Crown, EAR_SPAN_MM),
            (Socket::Crown, 0),
            (Socket::Neck, BORE_MM),
        ];
        for species in ["wolf", "horse", "elephant", "hedgehog", "house cat"] {
            let alone = of(species, 1);
            for heads in 2..=5 {
                let many = of(species, heads);
                let rig = &many.rig;
                for (socket, mm) in SOCKETS {
                    let name = format!("{species} of {heads} heads, {socket:?} {mm}");
                    let first = carrier(&alone, socket).expect("a joint");
                    let as_one = seat(&alone, socket, first, mm).expect("a seat");
                    let joint = carrier(&many, socket).expect("a joint");
                    let seated = seat(&many, socket, joint, mm).expect("a seat");
                    let twin = rig.twins.iter().find(|twin| twin.joint == joint);
                    hold!(
                        wrong,
                        twin.is_some() == heads.is_multiple_of(2),
                        "{name}: worn at joint {joint}"
                    );
                    let (turn, size) = twin.map_or((Quat::IDENTITY, 1.0), |twin| {
                        let size = rig.joints[joint].radius / rig.joints[twin.of].radius;
                        (twin.turn, size)
                    });
                    let off = seated
                        .translation
                        .distance(turn * as_one.translation * size);
                    let around = seated.rotation.angle_between(turn * as_one.rotation);
                    let sized = if mm == 0 { 1.0 } else { size };
                    let scale = (seated.scale / (as_one.scale * sized) - 1.0).abs();
                    hold!(
                        wrong,
                        off < 0.004 && around < 0.01 && scale.max_element() < 0.04,
                        "{name}: {:.1} mm off, turned {around:.3}, scale off by {scale}",
                        off * 1000.0
                    );
                }
            }
        }
        assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    }

    /// **A pad lies on the back, on every roll** (#1807): facing up and along
    /// the body, with no half turn, on the top of the skin behind the withers,
    /// its width the width of the back it lies on.
    #[test]
    fn a_saddle_pad_lies_on_the_back_facing_up() {
        let mut wrong = Vec::new();
        let radius = WIDTH_MM as f32 / 2000.0;
        for (family, avatar) in rolled().iter() {
            let rig = &avatar.rig;
            let chest = carrier(avatar, Socket::Back).expect("a chest");
            let seated = seat(avatar, Socket::Back, chest, WIDTH_MM).expect("a seat");
            let at = world_of(avatar, chest, &seated);
            let up = seated.rotation * Vec3::Y;
            let along = seated.rotation * Vec3::Z;
            // Within 27 degrees: a young corgi's back rises by 18 to its neck,
            // and a young giraffe's falls by 26 from there.
            hold!(wrong, up.y > 0.89, "{family}: the pad faces {up}");
            hold!(
                wrong,
                along.z > 0.89,
                "{family}: the pad runs along {along}"
            );

            // Between the hips and the withers. The nearest bone does not say:
            // over a corgi's thick fur that is the bone the neck rises by.
            let along_it = |joint: Option<&usize>| rig.joints[*joint.expect("a joint")].position.z;
            let front = along_it(rig.withers().as_ref());
            let back = along_it(rig.in_zone(Zone::Pelvis).first());
            hold!(
                wrong,
                at.z < front && at.z > back,
                "{family}: the pad stands at {:.3}, the withers at {front:.3}, the hips at {back:.3}",
                at.z
            );
            // The skin's top at the seat, from the plane through it: the seat
            // stands over it, and by no more than its fit's slack.
            let reach = avatar.parts.surface.widest(chest) * 2.0;
            let (start, end) = rig.bone(chest);
            assert_eq!(rig.joints[chest].zone, Zone::Chest);
            let middle = (start + end) * 0.5;
            let spine = middle + along * (at - middle).dot(along);
            let section = Section::cut(&Hide::of(avatar), spine, along, reach)
                .expect("a trunk's skin")
                .over_the_spine();
            let has_blades = ["stegosaurus", "spinosaurus"].contains(&family);
            if rig.flier().is_none() {
                hold!(
                    wrong,
                    section.blades_from().is_some() == has_blades,
                    "{family}: what stands on its back begins at {:?}",
                    section.blades_from()
                );
            }
            let section = if has_blades {
                section.without_blades()
            } else {
                section
            };
            let top = section.points.iter().fold(0.0f32, |top, p| top.max(p.y));
            let standing = (at - spine).dot(section.deep);
            hold!(
                wrong,
                standing >= top * 0.97 && standing < top * 1.45,
                "{family}: a seat {standing:.3} m over the spine on skin {top:.3} m over it"
            );
            let (side, _) = section.half_extents();
            let wide = radius * seated.scale.x;
            hold!(
                wrong,
                wide > side && wide < side * 2.0,
                "{family}: a pad {wide:.3} m wide on a back {side:.3} m wide"
            );
        }
        assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    }

    /// **A body back from the browser's worker seats a prop as one built here
    /// does** (#1813): to the bit, on what the wire leaves out emptied - the
    /// closed surface, its weights and zones.
    #[test]
    fn a_body_from_the_worker_seats_as_one_built_here() {
        const SOCKETS: [(Socket, u32); 3] = [
            (Socket::Crown, EAR_SPAN_MM),
            (Socket::Neck, BORE_MM),
            (Socket::Back, WIDTH_MM),
        ];
        for (family, record) in (0..ROLLS / 3).map(rolled_from) {
            let mut avatar = build(&record);
            let seats = |avatar: &Avatar| {
                SOCKETS.map(|(socket, mm)| {
                    let joint = carrier(avatar, socket).expect("a joint");
                    seat(avatar, socket, joint, mm).expect("a seat")
                })
            };
            let here = seats(&avatar);
            let parts = &mut avatar.parts;
            parts.body = Default::default();
            parts.weights = Default::default();
            parts.zones.clear();
            parts.unwrap = Default::default();
            assert_eq!(here, seats(&avatar), "{family}");
        }
    }

    /// The test over the seat rule itself, on the shape a plane cuts: a cut
    /// through a quad finds its edges, and a line finds its height. These two
    /// are every measure in the file.
    #[test]
    fn the_measures_read_a_triangle_as_it_lies() {
        let height = height_on(
            Vec2::new(0.25, 0.25),
            Vec3::new(0.0, 1.0, 0.0),
            Vec3::new(1.0, 2.0, 0.0),
            Vec3::new(0.0, 3.0, 1.0),
        );
        assert_eq!(height, Some(1.0 + 0.25 + 0.5));
        let outside = height_on(Vec2::new(2.0, 2.0), Vec3::ZERO, Vec3::X, Vec3::Z);
        assert_eq!(outside, None);
    }
}
