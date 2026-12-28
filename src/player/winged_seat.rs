//! Where a winged body wears a prop (#1879, the owner's choice): a collar at
//! its neck, anything at its crown, and a band on either leg - an animal's
//! cut, the beast's `fitBeastMm` reused, and the crown's circlet at its
//! authored size. Not its back, where the folded wings lie, nor its hands, a
//! wing's wrists ([`crate::pds::avatar::WINGED_SOCKETS`]).
//!
//! **The beast's seats do not fit a bird** ([`super::beast_seat`]). It has no
//! ears for the crown seat to read, so the crown stands on the head itself. And
//! its feathers stand off its body, so a collar is fitted to what is drawn,
//! skin and plumage together, which are one mesh. A bat or a glider is in fur
//! and has ears, and is dressed at its neck and its head as a beast is.
//!
//! **Only off what crosses the web's worker** (#1813): the rig, its measured
//! surface, its pelt and the drawn meshes. A body built on a worker keeps
//! neither its closed surface (`Parts::body`) nor its declared head, and a seat
//! read off them would leave a browser's bird wearing nothing.
//!
//! A seat is a local transform on the joint it rides, at rest, as a beast's
//! is: the crown the skull, the collar the neck joint whose turn carries the
//! neck, a band the joint above the leg bone it rings.

use bevy::prelude::*;
use symbios_avatar::rig::Role;
use symbios_avatar::{Avatar, MeshKind, PolyMesh, Rig, Socket, WingedFamily, Zone};

use crate::pds::avatar::RiggedKind;

use super::beast_seat::{self, BAND_EASE, CUT_REACH, SKIN_AIR, height_on};

/// Where along the neck a collar may sit, as shares of the bone from the neck's
/// last joint into the head, and of the one before it: the narrowest of them all
/// takes it, clear of the breast below and a facial disc above. An owl and a duck
/// have no neck to speak of on the last one: a plane across that cuts the head.
const NECK_STATIONS: [f32; 5] = [0.2, 0.35, 0.5, 0.65, 0.8];

/// How far a collar's back may sink, from square to the neck's bone to level with
/// its front, as shares: the smallest cut of them takes it. An owl's head is set
/// right on its shoulders, and the ring square to its short, slanting bone stood
/// up behind the head like a halo: sunk, it is a quarter smaller (#2131). An
/// eagle's only grows, and stays as it was.
const NECK_TURNS: [f32; 4] = [0.0, 0.33, 0.67, 1.0];

/// Where along the leg bone a band may sit, as shares of it from the joint
/// above: the narrowest takes it, clear of the feathers over a bird's heel and of
/// its toes.
const BAND_STATIONS: [f32; 3] = [0.5, 0.65, 0.8];

/// Directions round a leg a band reads the skin's nearest point in
/// ([`Ring::leg`]).
const SECTORS: usize = 24;

/// How far out from a leg's bone its skin may stand, in the leg skin's own
/// reach from it: a bird's scaled and feathered tarsus, short of the flank.
const LEG_COAT: f32 = 1.6;

/// How much of the head's drawn width an ornament cut for an animal spans:
/// about the share a dog's ear bases span of its head, which is what such an
/// ornament is cut for.
const CROWN_SPAN: f32 = 0.6;

/// The joint a winged body wears `socket` at, or `None` for one it is not
/// dressed at.
pub(super) fn carrier(avatar: &Avatar, socket: Socket) -> Option<usize> {
    let rig = &avatar.rig;
    match socket {
        Socket::Crown | Socket::Neck if avatar.pelt.is_some() => {
            beast_seat::carrier(avatar, socket)
        }
        Socket::Crown => skull(rig),
        Socket::Neck => nape(rig).map(|(neck, _)| neck),
        Socket::LeftFoot | Socket::RightFoot => rig.joints[below_the_band(rig, socket)?].parent,
        _ => None,
    }
}

/// The joint at the lower end of the bone a band rings, whose upper one carries
/// it. The engine's foot is the joint that a leg's last part turns on: a bat's
/// and a glider's ankle, below the shin that wears the band, and a bird's heel,
/// high up under its feathers. A bird is ringed below that, on the bare bone
/// down to its toes.
fn below_the_band(rig: &Rig, socket: Socket) -> Option<usize> {
    let foot = socket.joint(rig)?;
    if RiggedKind::of_rig(rig) != RiggedKind::Winged(WingedFamily::Bird) {
        return Some(foot);
    }
    let toes = |joint: &usize| {
        let own = &rig.joints[*joint];
        own.parent == Some(foot) && own.role == Role::Deform
    };
    (0..rig.joints.len()).find(toes)
}

/// The seat of a prop with an identity offset on a winged body, in the rest
/// frame of `joint`, the socket's [`carrier`]. `None` for a socket a winged
/// body is not dressed at, or a body whose outside there cannot be measured.
pub(super) fn seat(
    avatar: &Avatar,
    socket: Socket,
    joint: usize,
    fit_beast_mm: u32,
) -> Option<Transform> {
    let cut = (fit_beast_mm != 0).then_some(fit_beast_mm as f32 / 1000.0);
    match socket {
        Socket::Crown | Socket::Neck if avatar.pelt.is_some() => {
            beast_seat::seat(avatar, socket, joint, fit_beast_mm)
        }
        Socket::Crown => on_the_head(avatar, joint, cut),
        Socket::Neck => collar(avatar, joint, cut),
        Socket::LeftFoot | Socket::RightFoot => {
            leg_band(avatar, below_the_band(&avatar.rig, socket)?, cut)
        }
        _ => None,
    }
}

/// The neck's last joint and the head's joint on it: the bone a collar rings.
/// A swan's neck is a curve of several, and a straight line from its foot into
/// the head runs outside it.
fn nape(rig: &Rig) -> Option<(usize, usize)> {
    let neck = *rig.in_zone(Zone::Neck).last()?;
    let head = rig.in_zone(Zone::Head).into_iter();
    let mut head = head.filter(|&joint| rig.joints[joint].parent == Some(neck));
    Some((neck, head.next()?))
}

/// The skull: the head's widest joint, whose turn carries the crown and the
/// face.
fn skull(rig: &Rig) -> Option<usize> {
    rig.in_zone(Zone::Head)
        .iter()
        .copied()
        .filter(|&joint| rig.joints[joint].role == Role::Deform)
        .max_by(|&a, &b| rig.joints[a].radius.total_cmp(&rig.joints[b].radius))
}

/// On the head: the top of what is drawn over the skull joint, a bird's
/// crown feathers included, facing up. A prop cut for an animal spans
/// [`CROWN_SPAN`] of the head's drawn width there; anything else, the
/// circlet, stays the size it was authored.
fn on_the_head(avatar: &Avatar, joint: usize, across: Option<f32>) -> Option<Transform> {
    let head = avatar.rig.joints[joint];
    let reach = avatar.parts.surface.widest(joint).max(head.radius) * 2.0;
    let top = drawn_over(avatar, head.position, reach)?;
    let scale = match across {
        Some(across) => {
            let ring = Ring::cut(avatar, head.position, Vec3::Z, Vec3::Y, reach)?;
            let wide = ring
                .points
                .iter()
                .filter(|point| point.y >= 0.0)
                .fold(0.0f32, |wide, point| wide.max(point.x.abs()));
            CROWN_SPAN * 2.0 * wide / across
        }
        None => 1.0,
    };
    Some(Transform {
        translation: Vec3::new(0.0, top + SKIN_AIR - head.position.y, 0.0),
        rotation: Quat::IDENTITY,
        scale: Vec3::splat(scale),
    })
}

/// Round the neck, over its plumage: across the narrowest place of it
/// ([`neck_ring`]), centred on what is drawn there and scaled across and
/// through to hold all of it. The band's `+Z` turns to the
/// throat.
fn collar(avatar: &Avatar, neck: usize, across: Option<f32>) -> Option<Transform> {
    let (at, axis, ring) = neck_ring(avatar)?;
    ring.fitted(at, axis, across?, avatar.rig.joints[neck].position)
}

/// Where the collar goes on the neck, the way up it, and what is drawn there: at
/// the narrowest place square to the neck, and from there its back sunk while its
/// front stays under the chin ([`NECK_TURNS`]).
fn neck_ring(avatar: &Avatar) -> Option<(Vec3, Vec3, Ring)> {
    let rig = &avatar.rig;
    let (neck, head) = nape(rig)?;
    let before = rig.joints[neck].parent;
    let bones = [Some([neck, head]), before.map(|before| [before, neck])];
    let cut = |at: Vec3, axis: Vec3, reach: f32| {
        let throat = Vec3::X.cross(axis).try_normalize()?;
        Ring::cut(avatar, at, axis, throat, reach)
    };
    let (at, axis, ring, reach) = bones
        .into_iter()
        .flatten()
        .flat_map(|[from, to]| NECK_STATIONS.map(|along| (from, to, along)))
        .filter_map(|(from, to, along)| {
            let (start, end) = (rig.joints[from].position, rig.joints[to].position);
            let axis = (end - start).try_normalize()?;
            let at = start.lerp(end, along);
            let reach = avatar.parts.surface.radius(to, along) * CUT_REACH;
            Some((at, axis, cut(at, axis, reach)?, reach))
        })
        .min_by(|(.., a, _), (.., b, _)| a.area().total_cmp(&b.area()))?;
    let (centre, half) = ring.extents();
    let chin = at + ring.face * (centre.y + half.y);
    NECK_TURNS
        .into_iter()
        .filter_map(|turn| {
            let axis = axis.lerp(Vec3::Y, turn).try_normalize()?;
            let at = chin - Vec3::X.cross(axis).try_normalize()? * half.y;
            Some((at, axis, cut(at, axis, reach)?))
        })
        .min_by(|(.., a), (.., b)| a.area().total_cmp(&b.area()))
}

/// Round the leg: across the bone into the foot joint `foot` at the narrowest of
/// [`BAND_STATIONS`], square to it, centred on the leg there and scaled across and
/// through to hold it - a bird's tarsus and the feathers lying on it, a bat's
/// or a glider's shin ([`Ring::leg`]: not a membrane's fold or a flank's
/// feathers that the plane also cuts). The band's `+Z` turns out of the body, to the side the
/// leg is on.
fn leg_band(avatar: &Avatar, foot: usize, across: Option<f32>) -> Option<Transform> {
    let (at, axis, ring) = leg_ring(avatar, foot)?;
    let knee = avatar.rig.joints[foot].parent?;
    ring.fitted(at, axis, across?, avatar.rig.joints[knee].position)
}

/// Where the band goes on the leg into `foot`, the way up the leg, and the leg
/// there.
fn leg_ring(avatar: &Avatar, foot: usize) -> Option<(Vec3, Vec3, Ring)> {
    let rig = &avatar.rig;
    let knee = rig.joints[foot].parent?;
    let (start, end) = (rig.joints[knee].position, rig.joints[foot].position);
    // Up the leg, so the band is never turned over end to end.
    let axis = (start - end).try_normalize()?;
    let outward = Vec3::X * end.x.signum();
    let face = (outward - axis * outward.dot(axis)).try_normalize()?;
    BAND_STATIONS
        .iter()
        .filter_map(|&along| {
            let at = start.lerp(end, along);
            let reach = avatar.parts.surface.radius(foot, along) * CUT_REACH;
            let ring = Ring::leg(avatar, [knee, foot], at, axis, face, reach)?;
            Some((at, axis, ring))
        })
        .min_by(|(.., a), (.., b)| a.area().total_cmp(&b.area()))
}

/// What a plane cuts of the drawn body round a bone, in the plane's own two
/// directions: `x` across ([`Self::across`]) and `y` along the way the band's
/// face turns ([`Self::face`]).
struct Ring {
    points: Vec<Vec2>,
    across: Vec3,
    face: Vec3,
}

impl Ring {
    /// Cuts what is drawn through `at`, square to `axis`, keeping what stands
    /// within `reach` of `at`; `face` is the way the band's `+Z` turns, square
    /// to `axis`. `None` for a plane that finds nothing.
    fn cut(avatar: &Avatar, at: Vec3, axis: Vec3, face: Vec3, reach: f32) -> Option<Self> {
        Self::cut_of(avatar, |_| true, at, axis, face, reach)
    }

    /// [`Self::cut`] of the faces `holds` says yes to, by the joint each of
    /// their corners hangs on most.
    fn cut_of(
        avatar: &Avatar,
        holds: impl Fn(usize) -> bool,
        at: Vec3,
        axis: Vec3,
        face: Vec3,
        reach: f32,
    ) -> Option<Self> {
        let across = axis.cross(face).try_normalize()?;
        let mut points = Vec::new();
        let hangs = |mesh: &PolyMesh, &corner: &u32| {
            let mut bones = mesh.skin.get(corner as usize)?.iter();
            let first = bones.next()?;
            let most = bones.fold(first, |most, bone| {
                if bone.weight > most.weight {
                    bone
                } else {
                    most
                }
            });
            Some(most.joint as usize)
        };
        for (mesh, face_indices) in faces_of(avatar) {
            let mut on = face_indices.iter().map(|corner| hangs(mesh, corner));
            if !on.all(|joint| joint.is_none_or(&holds)) {
                continue;
            }
            for (index, &from) in face_indices.iter().enumerate() {
                let to = face_indices[(index + 1) % face_indices.len()];
                let (a, b) = (mesh.positions[from as usize], mesh.positions[to as usize]);
                let (above, below) = ((a - at).dot(axis), (b - at).dot(axis));
                if above * below >= 0.0 {
                    continue;
                }
                let crossing = a + (b - a) * (above / (above - below)) - at;
                if crossing.length() <= reach {
                    points.push(Vec2::new(crossing.dot(across), crossing.dot(face)));
                }
            }
        }
        (!points.is_empty()).then_some(Self {
            points,
            across,
            face,
        })
    }

    /// The leg a plane through `at` cuts, as [`Self::cut`] reads it, of what
    /// hangs on the two joints of `bone` and not on the thigh or the belly,
    /// whose feathers reach down round a duck's short leg: the leg's
    /// reach from its bone found from the skin's nearest point in each of
    /// [`SECTORS`] directions round it, which is never a membrane folded
    /// beside it or the flank above; then every point within [`LEG_COAT`] of
    /// that reach - a bird's tarsus and what lies on it - and not a membrane's
    /// fold, a toe or the breast feathers hanging past it. `None` for a plane
    /// that finds no leg.
    fn leg(
        avatar: &Avatar,
        bone: [usize; 2],
        at: Vec3,
        axis: Vec3,
        face: Vec3,
        reach: f32,
    ) -> Option<Self> {
        use std::f32::consts::TAU;
        let on_it = |joint: usize| bone.contains(&joint);
        let mut skin = Self::cut_of(avatar, on_it, at, axis, face, reach)?;
        let mut nearest: [Option<Vec2>; SECTORS] = [None; SECTORS];
        for &point in &skin.points {
            let sector = ((point.y.atan2(point.x) / TAU + 0.5) * SECTORS as f32) as usize % SECTORS;
            if nearest[sector].is_none_or(|was| was.length() > point.length()) {
                nearest[sector] = Some(point);
            }
        }
        // The leg's reach from its bone: the middle of those nearest points,
        // so a toe or the belly the plane also cuts in a direction or two
        // cannot stand in for it.
        let mut reaches: Vec<f32> = nearest
            .iter()
            .flatten()
            .map(|point| point.length())
            .collect();
        if reaches.is_empty() {
            return None;
        }
        reaches.sort_by(f32::total_cmp);
        let round = reaches[reaches.len() / 2];
        skin.points
            .retain(|point| point.length() <= round * LEG_COAT);
        Some(skin)
    }

    /// The middle of the cut, and its half extents about it.
    fn extents(&self) -> (Vec2, Vec2) {
        let (low, high) = self
            .points
            .iter()
            .fold((Vec2::MAX, Vec2::MIN), |(low, high), point| {
                (low.min(*point), high.max(*point))
            });
        ((low + high) * 0.5, (high - low) * 0.5)
    }

    /// How far an ellipse of half extents `half` about `centre` must grow to
    /// hold every point of the cut.
    fn fill(&self, centre: Vec2, half: Vec2) -> f32 {
        self.points.iter().fold(0.0f32, |fill, point| {
            fill.max(((*point - centre) / half).length())
        })
    }

    /// The area of the band that holds the cut.
    fn area(&self) -> f32 {
        let (centre, half) = self.extents();
        let fill = self.fill(centre, half);
        half.x * half.y * fill * fill
    }

    /// A band of authored bore `across` holding this cut, through `at` and
    /// lined up with `axis`, in the rest frame of the joint at `carrier`.
    fn fitted(&self, at: Vec3, axis: Vec3, across: f32, carrier: Vec3) -> Option<Transform> {
        let (centre, half) = self.extents();
        if half.min_element() <= 0.0 {
            return None;
        }
        let fill = self.fill(centre, half) * BAND_EASE;
        let bore = across * 0.5;
        let (side, through) = (half.x * fill / bore, half.y * fill / bore);
        Some(Transform {
            translation: at + self.across * centre.x + self.face * centre.y - carrier,
            rotation: Quat::from_mat3(&Mat3::from_cols(self.across, axis, self.face)),
            scale: Vec3::new(side, (side * through).sqrt(), through),
        })
    }
}

/// Every face of what is drawn as the body's outside, with the mesh it indexes:
/// its skin, whose mesh has the feathers too.
fn faces_of(avatar: &Avatar) -> impl Iterator<Item = (&PolyMesh, &[u32])> {
    avatar
        .meshes
        .iter()
        .filter(|drawn| drawn.kind == MeshKind::Skin)
        .flat_map(|drawn| {
            let mesh = &drawn.mesh;
            mesh.faces.iter().map(move |face| (mesh, face.as_slice()))
        })
}

/// The highest of what is drawn on the vertical line through `point`, within
/// `reach` of it, in height: where something dropped there lands.
fn drawn_over(avatar: &Avatar, point: Vec3, reach: f32) -> Option<f32> {
    let at = Vec2::new(point.x, point.z);
    let mut top: Option<f32> = None;
    for (mesh, face) in faces_of(avatar) {
        let Some((first, rest)) = face.split_first() else {
            continue;
        };
        let corner = mesh.positions[*first as usize];
        for pair in rest.windows(2) {
            let (b, c) = (
                mesh.positions[pair[0] as usize],
                mesh.positions[pair[1] as usize],
            );
            if let Some(height) = height_on(at, corner, b, c)
                && (height - point.y).abs() <= reach
            {
                top = Some(top.map_or(height, |top| top.max(height)));
            }
        }
    }
    top
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pds::avatar::EngineAvatarRecord;
    use symbios_avatar::{Archetype, AvatarConfig, WingedFamily};

    const COLLAR_MM: u32 = 200;
    const BOW_MM: u32 = 140;
    const BAND_MM: u32 = 50;

    /// The widest a band's bore may read against its leg's own node radius
    /// and stay snug on it, a bird's tarsus and the feathers lying on it.
    const SNUG: f32 = 2.0;

    /// One of every species that flies as the editor makes it, and rolled ones, as
    /// a re-roll draws them, each by its sort.
    fn bodies() -> Vec<(String, Avatar)> {
        use crate::pds::avatar::locomotion::{default_winged, every_flier};
        let mut records: Vec<(String, EngineAvatarRecord)> = every_flier()
            .into_iter()
            .filter(|(_, body)| RiggedKind::of_record(body).is_winged())
            .map(|(name, body)| (name.to_string(), body))
            .collect();
        // A short-legged owl, whose legs leave the least for a band.
        let mut short = default_winged(WingedFamily::Bird);
        if let Archetype::Animal(params) = &mut short.archetype {
            params.traits.legs = -1.0;
        }
        records.push(("a short-legged owl".to_string(), short));
        let kind = default_winged(WingedFamily::Bird).archetype;
        for seed in 0..9i64 {
            let record = EngineAvatarRecord::rolled("Seat", kind.clone(), seed);
            records.push((format!("rolled seed {seed}"), record));
        }
        for (_, record) in &mut records {
            record.sanitize();
        }
        records
            .into_iter()
            .map(|(name, record)| {
                let config = AvatarConfig {
                    atlas: 16,
                    ..Default::default()
                };
                let avatar = Avatar::build_with(&record, &config).expect("a winged body builds");
                let family = RiggedKind::of_rig(&avatar.rig);
                (format!("{name} ({family:?})"), avatar)
            })
            .collect()
    }

    /// Notes what does not hold, so that one run says every body it does not
    /// hold for.
    macro_rules! hold {
        ($wrong:ident, $holds:expr, $($said:tt)+) => {
            let holds: bool = $holds;
            if !holds {
                $wrong.push(format!($($said)+));
            }
        };
    }

    fn world_of(avatar: &Avatar, joint: usize, seat: &Transform) -> Vec3 {
        avatar.rig.joints[joint].position + seat.translation
    }

    /// What a seated band holds: the furthest any point of `ring` lies out
    /// in the band's own bore, which is inside it at 1 or under.
    fn filled(ring: &Ring, seat: &Transform, at: Vec3, carrier: Vec3, bore: f32) -> f32 {
        let centre = seat.translation + carrier - at;
        let centre = Vec2::new(centre.dot(ring.across), centre.dot(ring.face));
        let half = Vec2::new(bore * seat.scale.x, bore * seat.scale.z);
        ring.fill(centre, half)
    }

    /// **A collar rings the neck over the plumage, on every bird** (#1879):
    /// lined up with the way the seat chose up the neck, its `+Z` at the
    /// throat, its bore holding every point of skin and feather the plane
    /// cuts while hugging one.
    #[test]
    fn a_collar_rings_the_neck_over_its_plumage() {
        let bore = COLLAR_MM as f32 / 2000.0;
        let mut wrong = Vec::new();
        for (name, avatar) in bodies().iter().filter(|(_, avatar)| avatar.pelt.is_none()) {
            let rig = &avatar.rig;
            let neck = carrier(avatar, Socket::Neck).expect("a neck");
            let seated = seat(avatar, Socket::Neck, neck, COLLAR_MM).expect("a seat");
            let at = world_of(avatar, neck, &seated);
            let (_, head) = nape(rig).expect("a head on it");
            let start = rig.joints[neck].position;
            // The place and the turn the seat chose: the plane through it cuts
            // what the band holds.
            let (station, axis, ring) = neck_ring(avatar).expect("a neck");
            assert!((seated.rotation * Vec3::Y).dot(axis) > 0.9999, "{name}");
            let face = Vec3::X.cross(axis).normalize();
            assert!((seated.rotation * Vec3::Z).dot(face) > 0.9999, "{name}");
            let fill = filled(&ring, &seated, station, start, bore);
            let wide = seated.scale.x * bore;
            let node = rig.joints[neck].radius.max(rig.joints[head].radius);
            println!("{name}: holds {fill:.3}, {wide:.3} m wide on a {node:.3} m neck");
            if !(fill <= 1.0 && fill > 0.9 && wide > node * 0.5 && wide < node * 3.0) {
                wrong.push(format!("{name}: {fill:.3}, {wide:.3} m on {node:.3} m"));
            }
            let zone = rig.joints[rig.nearest_bone(at).joint].zone;
            if !matches!(zone, Zone::Neck | Zone::Head) {
                wrong.push(format!("{name}: the collar stands nearest {zone:?}"));
            }
        }
        assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    }

    /// **What flies in fur is dressed as a beast** (#2131): a bat or a glider
    /// has a beast's ears and a coat over its skin, so its collar and its bow
    /// are the beast's own seats - the collar round all of its skin, the bow
    /// over the middle of its head.
    #[test]
    fn a_bat_and_a_glider_wear_a_beasts_collar_and_bow() {
        let mut met = 0;
        for (name, avatar) in bodies().iter().filter(|(_, avatar)| avatar.pelt.is_some()) {
            met += 1;
            let rig = &avatar.rig;
            let neck = carrier(avatar, Socket::Neck).expect("a neck");
            assert_eq!(rig.joints[neck].zone, Zone::Neck, "{name}");
            let seated = seat(avatar, Socket::Neck, neck, COLLAR_MM).expect("a seat");
            let wide = seated.scale.x * COLLAR_MM as f32 / 2000.0;
            let node = rig.joints[neck].radius;
            assert!(
                wide > node * 0.8 && wide < node * 3.0,
                "{name}: a collar {wide:.3} m wide on a {node:.3} m neck"
            );
            let skull = carrier(avatar, Socket::Crown).expect("ears");
            assert_eq!(rig.joints[skull].zone, Zone::Head, "{name}");
            let seated = seat(avatar, Socket::Crown, skull, BOW_MM).expect("a seat");
            let at = world_of(avatar, skull, &seated);
            assert!(
                at.x.abs() < 1e-3 && at.y > rig.joints[skull].position.y,
                "{name}: the bow at {at}"
            );
        }
        assert!(met >= 3, "the premise: {met} in fur");
    }

    /// **The crown stands on the head, on every bird** (#1879): over the
    /// skull joint, on top of what is drawn there with nothing drawn over it,
    /// riding a joint of the head. A bird has no spring ears, so the beast's
    /// seat finds no crown on it at all - the premise. An ornament cut for an
    /// animal spans its share of the head; the circlet keeps its size.
    #[test]
    fn a_crown_stands_on_the_head() {
        for (name, avatar) in bodies() {
            if avatar.pelt.is_some() {
                continue;
            }
            let rig = &avatar.rig;
            let skull = carrier(&avatar, Socket::Crown).expect("a skull");
            assert_eq!(rig.joints[skull].zone, Zone::Head, "{name}");
            let seated = seat(&avatar, Socket::Crown, skull, BOW_MM).expect("a seat");
            let at = world_of(&avatar, skull, &seated);
            let joint = rig.joints[skull].position;
            assert!(
                (at.x - joint.x).abs() < 1e-5 && (at.z - joint.z).abs() < 1e-5,
                "{name}: the crown {at} is not over the skull {joint}"
            );
            // Everything drawn on the line through the seat, however high or
            // low: the seat stands on the highest, just clear of it.
            let over = drawn_over(&avatar, at, f32::MAX).expect("a head under the crown");
            assert!(
                at.y >= over && at.y - over < 0.01,
                "{name}: the crown stands {:.4} m over the highest thing drawn under it",
                at.y - over
            );
            let width = seated.scale.x * BOW_MM as f32 / 1000.0 / CROWN_SPAN;
            assert!(
                width > rig.joints[skull].radius && width < rig.joints[skull].radius * 5.0,
                "{name}: a {width:.3} m head on a {:.3} m skull",
                rig.joints[skull].radius
            );
            let circlet = seat(&avatar, Socket::Crown, skull, 0).expect("a seat");
            assert_eq!(circlet.scale, Vec3::ONE, "{name}: the circlet resized");
            // It has no ears, so the beast's seat finds no crown on it at all.
            let joint = beast_seat::carrier(&avatar, Socket::Crown);
            assert_eq!(joint, None, "{name}: the premise, a bird with ears");
        }
    }

    /// **A band rings the leg, on every body** (#1879): on a bird's bare bone
    /// between its heel and its toes, or a bat's or a glider's shin -
    /// riding the joint above it, lined up with it, its plate turned out of
    /// the body, and its bore holding the leg's skin and the feathers lying
    /// on it while staying the size of the leg: a membrane anchored near the
    /// ankle does not swell it, nor do the feathers standing off an owl's
    /// tarsus ([`SNUG`]) - a short-legged owl among the bodies.
    #[test]
    fn a_band_rings_the_leg() {
        let bore = BAND_MM as f32 / 2000.0;
        let mut wrong = Vec::new();
        for (name, avatar) in bodies() {
            let rig = &avatar.rig;
            for socket in [Socket::LeftFoot, Socket::RightFoot] {
                let foot = below_the_band(rig, socket).expect("a foot");
                let knee = carrier(&avatar, socket).expect("a leg");
                assert_eq!(rig.joints[foot].parent, Some(knee));
                let seated = seat(&avatar, socket, knee, BAND_MM).expect("a seat");
                let at = world_of(&avatar, knee, &seated);
                let (start, end) = (rig.joints[knee].position, rig.joints[foot].position);
                let axis = (start - end).normalize();
                hold!(
                    wrong,
                    (seated.rotation * Vec3::Y).dot(axis) > 0.9999,
                    "{name} at {socket:?}: the band lies off the leg"
                );
                let out = seated.rotation * Vec3::Z;
                hold!(
                    wrong,
                    out.x * end.x > 0.0,
                    "{name} at {socket:?}: the plate faces {out}, into the body"
                );
                let (station, _, ring) = leg_ring(&avatar, foot).expect("a leg");
                let fill = filled(&ring, &seated, station, start, bore);
                hold!(
                    wrong,
                    fill <= 1.0 && fill > 0.9,
                    "{name} at {socket:?}: the leg fills {fill:.3} of the bore"
                );
                let (r_knee, r_foot) = rig.bone_radii(foot);
                let along = start.distance(station) / start.distance(end);
                let node = r_knee + (r_foot - r_knee) * along;
                // And it is the size of the leg, not of what is folded by it:
                // by the joints' own radii, which no membrane widens.
                let (across, through) = (bore * seated.scale.x, bore * seated.scale.z);
                println!(
                    "{name} at {socket:?}: a {across:.3} by {through:.3} m bore on a \
                     {node:.3} m leg, {along:.2} down"
                );
                hold!(
                    wrong,
                    across.max(through) < node * SNUG && across.min(through) > node * 0.4,
                    "{name} at {socket:?}: a {across:.3} by {through:.3} m bore on a \
                     {node:.3} m leg"
                );
                let hit = rig.nearest_bone(at);
                hold!(
                    wrong,
                    hit.joint == foot || hit.joint == knee,
                    "{name} at {socket:?}: the band stands nearest {:?}",
                    rig.joints[hit.joint].zone
                );
            }
        }
        assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    }
}
