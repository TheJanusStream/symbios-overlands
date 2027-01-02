//! Where one sits down in a world (#2160): every place of every
//! [`GeneratorKind::Seat`] in it, whether its piece was spawned as a tree or its bench
//! is one of a set's merged copies, and who sits there.
//!
//! **Nothing is sent for it.** Whoever stands still right before a seat with their
//! back to it is sitting on it, on every screen that shows them: the drawn body goes
//! to the seat from where it stands ([`symbios_avatar::anim::Sit`]), and what is told
//! to the others stays a person standing there. A build from before the seats shows
//! them standing before the bench.

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use bevy_symbios_avatar::{AvatarBody, AvatarPose, Drive};
use symbios_avatar::anim::{Lie, Pose, Sit};

use crate::camera::Solids;
use crate::pds::generator::{Generator, GeneratorKind, Placement};
use crate::pds::life::{SeatParams, SeatPose};
use crate::player::rigged::RiggedRoot;
use crate::state::{LiveRoomRecord, RemotePeer};
use crate::terrain::FinishedHeightMap;
use crate::world_builder::WorldRebuilds;
use crate::world_builder::compile::SpawnCtx;
use crate::world_builder::instances::InstanceBuilds;

/// How far to the side of the middle of a bed one stands before lying down on it (m).
const BEDSIDE: f32 = 0.66;

/// How near the place before a seat, and how straight away from it, somebody stands
/// who sits on it (m, and the cosine).
const NEAR: f32 = 0.14;
const STRAIGHT: f32 = 0.965;

/// The farthest behind the feet one sits down, in the body's own heights.
const SPAN: f32 = 0.30;

/// How high a board may be over the floor to be sat on (m).
const HIGH: std::ops::RangeInclusive<f32> = 0.12..=1.25;

/// How long somebody stands there before they sit down (s), and how long that takes,
/// lying down, and getting up.
const STANDS: f32 = 0.3;
const DOWN: f32 = 1.5;
const LAID: f32 = 3.2;
const UP: f32 = 0.9;

/// Slower than this is standing (m/s).
const STILL: f32 = 0.08;
/// And slower than this whoever sits is still sitting.
const PUSHED: f32 = 0.35;

/// The most places a world is read for.
const MOST: usize = 4096;

/// How long after a change of the record its seats are read again (s).
const SETTLES: f32 = 0.6;

/// One place on a seat.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Place {
    /// The middle of the board where one sits or lies.
    pub at: Vec3,
    /// Which way one looks who stands before it or sits on it.
    pub looks: Vec2,
    /// Where one stands before sitting down.
    pub before: Vec2,
    /// For lying down on: whether the head comes to the right of whoever stands there.
    pub lies: Option<bool>,
    /// Whether it is one of several side by side. A bench has no back, or a solid one;
    /// a chair's may be rods nobody bumps into.
    pub in_a_row: bool,
}

/// Where the board of a seat is from the feet of whoever stands before it (m).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Board {
    /// How high it is over them, and how far behind them its middle.
    pub high: f32,
    pub back: f32,
}

impl Place {
    /// The places of `params` whose piece stands at `node`.
    pub(crate) fn of(params: &SeatParams, node: &GlobalTransform) -> Vec<Self> {
        if params.is_inert() {
            return Vec::new();
        }
        let way = |along: Vec3| {
            let along = node.affine().transform_vector3(along);
            Vec2::new(along.x, along.z).normalize_or_zero()
        };
        let (ahead, beside) = (way(Vec3::NEG_Z), way(Vec3::X));
        if ahead == Vec2::ZERO || beside == Vec2::ZERO {
            return Vec::new();
        }
        let last = params.places.max(1) as usize - 1;
        let mut all = Vec::new();
        for (index, along) in params.along().enumerate() {
            let at = node.transform_point(Vec3::X * along);
            if params.pose == SeatPose::Lie {
                // From its own side of the bed; whoever has it alone, from either.
                for (side, theirs) in [(beside, 2 * index >= last), (-beside, 2 * index <= last)] {
                    if theirs {
                        all.push(Self {
                            at,
                            looks: side,
                            before: at.xz() + side * BEDSIDE,
                            lies: Some(side == beside),
                            in_a_row: last > 0,
                        });
                    }
                }
            } else {
                all.push(Self {
                    at,
                    looks: ahead,
                    before: at.xz() + ahead * Sit::BEFORE,
                    lies: None,
                    in_a_row: last > 0,
                });
            }
        }
        all
    }

    /// The yaw of a body that looks as this place does.
    pub fn facing(&self) -> f32 {
        self.looks.x.atan2(self.looks.y)
    }

    /// How far from [`Self::before`] somebody is who stands at `here`, if that is near
    /// enough to sit down from.
    pub(crate) fn reached(&self, here: Vec2) -> Option<f32> {
        Some(here.distance(self.before)).filter(|far| *far < NEAR)
    }

    /// How far from [`Self::before`] somebody is whose feet stand at `feet`, if they
    /// can be asked to sit down from there (#2174): over a bench from behind as from
    /// its table's side, but over no chair's back, and through no wall.
    pub(crate) fn offers(&self, feet: Vec3, solids: &Solids) -> Option<f32> {
        let here = feet.xz();
        let far = self.before.distance(here);
        if far >= BY {
            return None;
        }
        let high = self.at.y - feet.y;
        // Or they stand where the cushion lies, on the edge of a pit for their feet.
        let on_its_edge = || {
            let knees = Vec3::new(self.before.x, self.at.y + 0.05, self.before.y);
            (-0.05..*HIGH.start()).contains(&high)
                && solids
                    .off(knees, Dir3::NEG_Y, *HIGH.end())
                    .is_some_and(|off| HIGH.contains(&(off - 0.05)))
        };
        let beside_it = (here - self.at.xz()).dot(self.looks) > -0.05;
        if HIGH.contains(&high) {
            if !beside_it && !self.in_a_row {
                return None;
            }
        } else if !on_its_edge() {
            return None;
        }
        // Over the board and a table before it, and under the top of a back.
        let over = Vec3::Y * OVER;
        let from = Vec3::new(here.x, self.at.y, here.y) + over;
        let Ok((way, off)) = Dir3::new_and_length(self.at + over - from) else {
            return Some(far);
        };
        solids.off(from, way, off).is_none().then_some(far)
    }

    /// Where its board is from `feet`.
    fn board(&self, feet: Vec3) -> Board {
        Board {
            high: self.at.y - feet.y,
            back: (feet.xz() - self.at.xz()).dot(self.looks),
        }
    }

    /// The place and its board, for somebody who stands right before it.
    pub(super) fn stood_before(self, floor: f32) -> (Self, Board) {
        (self, self.board(self.before.extend(floor).xzy()))
    }

    /// Lays whoever is before this place down on it, `through` of the way, over the
    /// `pose` they stand in; the `board` is that far from them, and they are drawn at
    /// `scale`.
    pub(super) fn lay(
        &self,
        rig: &symbios_avatar::Rig,
        pose: &mut Pose,
        (board, scale): (Board, f32),
        through: f32,
    ) {
        let (height, back) = (board.high / scale, board.back / scale);
        match self.lies {
            Some(right) => {
                if let Some(lie) = Lie::on(rig, height, back, right) {
                    lie.lay(rig, pose, through);
                }
            }
            None => {
                // From farther off than a leg is long one sits on the edge of it.
                let most = SPAN * rig.extent();
                if let Some(sit) = Sit::on(rig, height, back.min(most)) {
                    sit.lay(rig, pose, through);
                }
            }
        }
    }

    /// How long it takes to get down here (s).
    pub(super) fn takes(&self) -> f32 {
        if self.lies.is_some() { LAID } else { DOWN }
    }
}

/// Every place one can sit in the world, as it stands.
#[derive(Resource, Debug, Default)]
pub struct Seats {
    all: Vec<Place>,
    /// Which build of the world they were read from, and since when the record has
    /// been another one (s).
    read: Option<u64>,
    stale: Option<f32>,
}

impl Seats {
    /// All of them.
    pub fn all(&self) -> &[Place] {
        &self.all
    }

    /// The place somebody sits on whose feet stand at `feet` and who faces `yaw`, and
    /// where its board is from them.
    pub(crate) fn under(&self, feet: Vec3, yaw: f32) -> Option<(Place, Board)> {
        let looks = Vec2::new(yaw.sin(), yaw.cos());
        self.all
            .iter()
            .filter(|place| place.looks.dot(looks) > STRAIGHT)
            .filter(|place| HIGH.contains(&(place.at.y - feet.y)))
            .filter_map(|place| Some((place, place.reached(feet.xz())?)))
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(place, _)| (*place, place.board(feet)))
    }

    /// The places of `piece` set down at `at`.
    #[cfg(test)]
    pub(crate) fn of_piece(piece: &Generator, at: Transform) -> Vec<Place> {
        let (mut left, mut all) = (MOST, Vec::new());
        of_copies(piece, std::iter::once(at), &mut left, &mut all);
        all
    }

    /// Such places, with no world to read them from.
    #[cfg(any(test, feature = "test-kit"))]
    pub fn with(all: Vec<Place>) -> Self {
        Self {
            all,
            ..Self::default()
        }
    }
}

/// How near one is to a seat to be asked to sit down on it (m).
const BY: f32 = 1.5;

/// How high over its board nothing may stand between them and it (m).
const OVER: f32 = 0.35;

/// Whoever may sit there but the player.
type Others = Or<(With<super::Dweller>, With<RemotePeer>)>;

/// The seats nobody sits on.
#[derive(SystemParam)]
pub struct FreeSeats<'w, 's> {
    seats: Res<'w, Seats>,
    solids: Solids<'w, 's>,
    others: Query<'w, 's, (Entity, &'static GlobalTransform), Others>,
}

impl FreeSeats<'_, '_> {
    /// The free place nearest `player`, whose feet stand at `feet`, that they can sit
    /// down on from there.
    pub fn near(&self, player: Entity, feet: Vec3) -> Option<Place> {
        self.seats
            .all
            .iter()
            .filter_map(|place| Some((place, place.offers(feet, &self.solids)?)))
            .filter(|(place, _)| {
                !self.others.iter().any(|(other, at)| {
                    let at = at.translation();
                    other != player
                        && at.xz().distance(place.before) < 0.4
                        && (at.y - feet.y).abs() < 2.0
                })
            })
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(place, _)| *place)
    }
}

/// On the node of a seat that was spawned as part of a tree.
#[derive(Component, Clone, Debug)]
pub(crate) struct SeatNode(SeatParams);

/// Puts a seat into the world: a node, and what [`gather`] finds.
pub(crate) fn spawn_seat(
    ctx: &mut SpawnCtx<'_, '_, '_, '_, '_>,
    params: &SeatParams,
    transform: Transform,
) -> Entity {
    let node = crate::play::looks::spawn_node(ctx, transform);
    if !ctx.avatar_mode {
        ctx.commands.entity(node).insert(SeatNode(params.clone()));
    }
    node
}

/// The seats in the tree of `piece`, which stands at `at`, each with where it is.
fn in_tree<'a>(
    piece: &'a Generator,
    at: GlobalTransform,
    all: &mut Vec<(&'a SeatParams, GlobalTransform)>,
) {
    let at = at.mul_transform(Transform::from(&piece.transform));
    if let GeneratorKind::Seat(params) = &piece.kind
        && !params.is_inert()
    {
        all.push((params, at));
    }
    for child in &piece.children {
        in_tree(child, at, all);
    }
}

/// Adds the places of `piece` for each of its `copies`, in their order, and asks no more
/// than `left` seats for theirs: a record of a few lines can set down millions.
fn of_copies(
    piece: &Generator,
    copies: impl Iterator<Item = Transform>,
    left: &mut usize,
    all: &mut Vec<Place>,
) {
    let mut own = Vec::new();
    in_tree(piece, GlobalTransform::IDENTITY, &mut own);
    if own.is_empty() {
        return;
    }
    for copy in copies {
        for (params, at) in &own {
            if *left == 0 {
                return;
            }
            *left -= 1;
            all.extend(Place::of(params, &(GlobalTransform::from(copy) * *at)));
        }
    }
}

/// A place to the last two centimetres, to put them in the same order on every machine.
fn order(place: &Place) -> ([i64; 3], Option<bool>) {
    let at = [place.at.x, place.at.z, place.at.y].map(|v| (v * 50.0).round() as i64);
    (at, place.lies)
}

/// Reads the seats of a world that stands, anew whenever it has changed.
#[allow(clippy::too_many_arguments)]
pub(super) fn gather(
    time: Res<Time>,
    living: Res<super::Living>,
    rebuilds: Option<Res<WorldRebuilds>>,
    record: Option<Res<LiveRoomRecord>>,
    sets: Option<Res<InstanceBuilds>>,
    land: Option<Res<FinishedHeightMap>>,
    nodes: Query<(&SeatNode, &GlobalTransform)>,
    moved: Query<(), (With<SeatNode>, Changed<GlobalTransform>)>,
    mut gone: RemovedComponents<SeatNode>,
    mut seats: ResMut<Seats>,
) {
    let build = rebuilds.map_or(0, |rebuilds| rebuilds.count());
    let changed = record.as_ref().is_some_and(|record| record.is_changed())
        || !moved.is_empty()
        || gone.read().next().is_some();
    if changed {
        seats.bypass_change_detection().stale = Some(0.0);
    }
    if !living.world_stands() {
        return;
    }
    let settled = seats.stale.is_some_and(|since| since > SETTLES);
    if let Some(since) = &mut seats.bypass_change_detection().stale {
        *since += time.delta_secs();
    }
    if seats.read == Some(build) && !settled {
        return;
    }
    let mut all: Vec<Place> = nodes
        .iter()
        .flat_map(|(seat, at)| Place::of(&seat.0, at))
        .collect();
    all.sort_by_key(order);
    all.truncate(MOST);
    let mut left = MOST - all.len();
    if let (Some(record), Some(sets)) = (record, sets) {
        let ground = land.as_deref().map(|land| &land.0);
        for (index, placement) in record.0.placements.iter().enumerate() {
            let Placement::Instances {
                generator_ref,
                copies,
                ..
            } = placement
            else {
                continue;
            };
            let Some(piece) = record.0.generators.get(generator_ref) else {
                continue;
            };
            let copies = copies
                .iter()
                .filter_map(|copy| sets.stand(index, copy, ground));
            of_copies(piece, copies, &mut left, &mut all);
        }
    }
    // The same to everybody, whatever order the pieces came in.
    all.sort_by_key(order);
    all.truncate(MOST);
    *seats = Seats {
        all,
        read: Some(build),
        stale: None,
    };
}

/// How far a visitor is down on a seat.
#[derive(Component, Clone, Copy, Debug, Default)]
pub struct Seated {
    place: Option<(Place, Board)>,
    through: f32,
    /// How long they have stood there (s).
    stood: f32,
}

impl Seated {
    /// Whether they are on a seat, or on the way down to it.
    pub fn is_down(&self) -> bool {
        self.through > 0.0
    }

    /// How far down they are, 0 to 1.
    #[cfg(test)]
    pub(crate) fn through(&self) -> f32 {
        self.through
    }

    /// The place they are on, or on the way down to.
    fn on(&self) -> Option<Place> {
        self.place
            .filter(|_| self.is_down())
            .map(|(place, _)| place)
    }

    /// Lays them down on their seat as far as they are, over the `pose` of the body
    /// they have, drawn at `scale`.
    pub(super) fn lay(&self, rig: &symbios_avatar::Rig, pose: &mut Pose, scale: f32) {
        if let Some((place, board)) = self.place.filter(|_| self.through > 0.0) {
            place.lay(rig, pose, (board, scale), self.through);
        }
    }

    /// The next `dt` seconds of somebody who is before `place`, or going at `speed`.
    pub(super) fn go_on(&mut self, dt: f32, place: Option<(Place, Board)>, speed: f32) {
        // Whoever is on the way down is not up again for having been pushed a little.
        let still = if self.is_down() { PUSHED } else { STILL };
        let place = place.filter(|_| speed < still);
        match place {
            Some(place) if self.place.is_none_or(|(own, _)| own == place.0) => {
                self.stood += dt;
                if self.stood > STANDS {
                    self.place = Some(place);
                    self.through = (self.through + dt / place.0.takes()).min(1.0);
                }
            }
            _ => {
                self.stood = 0.0;
                let takes = self.place.map_or(1.0, |(own, _)| own.takes() / DOWN) * UP;
                // Whoever walks off is on their feet sooner than whoever gets up.
                let hurry = 1.0 + 3.0 * (speed / 1.5).min(1.0);
                self.through = (self.through - hurry * dt / takes).max(0.0);
                if self.through <= 0.0 {
                    self.place = None;
                }
            }
        }
    }
}

/// Has `app` sit its visitors down, as [`super::register`] does.
#[cfg(test)]
pub(crate) fn sit_them_down(app: &mut App) {
    app.add_systems(
        Update,
        sit_visitors
            .after(bevy_symbios_avatar::drive_avatar_bodies)
            .in_set(bevy_symbios_avatar::AvatarSystems::Animate),
    );
}

/// Sits every visitor down who stands still before a seat, and gets them up again.
#[allow(clippy::type_complexity)]
pub(super) fn sit_visitors(
    time: Res<Time>,
    seats: Res<Seats>,
    mut commands: Commands,
    chassis: Query<&GlobalTransform, Without<RiggedRoot>>,
    dwellers: Query<&super::Dweller>,
    mut bodies: Query<
        (
            Entity,
            &ChildOf,
            &Transform,
            &AvatarBody,
            &Drive,
            &mut AvatarPose,
            Option<&mut Seated>,
        ),
        With<RiggedRoot>,
    >,
) {
    let dt = time.delta_secs().min(0.1);
    // Not on the lap of somebody who lives here.
    let taken: Vec<Place> = dwellers
        .iter()
        .filter_map(|dweller| dweller.seated.on())
        .collect();
    for (entity, child_of, hung, body, drive, mut pose, seated) in &mut bodies {
        let rig = &body.avatar.rig;
        // A person: nobody else sits on a bench.
        if rig.build.is_none() {
            continue;
        }
        let Ok(at) = chassis.get(child_of.parent()) else {
            continue;
        };
        let feet = at.transform_point(hung.translation);
        let place = (!drive.swimming)
            .then(|| seats.under(feet, drive.facing))
            .flatten()
            .filter(|(place, _)| !taken.contains(place));
        let Some(mut seated) = seated else {
            if place.is_some() {
                commands.entity(entity).try_insert(Seated::default());
            }
            continue;
        };
        seated.go_on(dt, place, drive.velocity.length());
        if seated.is_down() {
            seated.lay(rig, &mut pose.0, hung.scale.y.max(0.05));
        } else if place.is_none() {
            commands.entity(entity).try_remove::<Seated>();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bench(places: u32) -> Vec<Place> {
        let node = Transform::from_xyz(10.0, 2.45, -4.0)
            .with_rotation(Quat::from_rotation_y(std::f32::consts::FRAC_PI_2));
        Place::of(&SeatParams::sit(places), &node.into())
    }

    /// A bench's places lie side by side along it, and one looks away from its back.
    #[test]
    fn a_bench_seats_them_side_by_side() {
        let places = bench(2);
        assert_eq!(places.len(), 2);
        // Turned a quarter to the left, its front (-Z) looks along -X.
        assert!(places[0].looks.distance(Vec2::NEG_X) < 1e-5);
        assert!((places[0].at.distance(places[1].at) - 0.6).abs() < 1e-5);
        for place in places {
            assert!((place.before.x - (10.0 - Sit::BEFORE)).abs() < 1e-5);
            assert!(place.lies.is_none());
        }
    }

    /// A bench has its places in every copy of it, and a few lines that ask for
    /// millions of seats get as many as are left.
    #[test]
    fn a_set_has_seats_up_to_the_most() {
        let seat = |children: Vec<Generator>| Generator {
            children,
            ..Generator::from_kind(GeneratorKind::Seat(SeatParams::sit(2)))
        };
        let at = |count: usize| (0..count).map(|k| Transform::from_xyz(3.0 * k as f32, 0.0, 0.0));
        let (mut left, mut all) = (MOST, Vec::new());
        of_copies(&seat(vec![]), at(5), &mut left, &mut all);
        assert_eq!((left, all.len()), (MOST - 5, 10));
        assert!((all[9].at.x - all[1].at.x - 12.0).abs() < 1e-4);
        let many = seat(vec![seat(vec![]); 1000]);
        of_copies(&many, at(8192), &mut left, &mut all);
        assert_eq!((left, all.len()), (0, 2 * MOST));
        of_copies(&many, at(8192), &mut left, &mut all);
        assert_eq!(all.len(), 2 * MOST);
    }

    /// One lies down from the side of a bed that is theirs, the head where the bed's is.
    #[test]
    fn a_bed_is_got_into_from_its_sides() {
        let node = GlobalTransform::default();
        let one = Place::of(&SeatParams::lie(), &node);
        assert_eq!(one.len(), 2, "from either side");
        for place in one {
            let right = Vec2::new(-place.looks.y, place.looks.x);
            let head = if place.lies == Some(true) {
                right
            } else {
                -right
            };
            assert!(
                head.distance(Vec2::Y) < 1e-5,
                "{place:?}: the head is at +Z"
            );
        }
        let two = SeatParams {
            places: 2,
            ..SeatParams::lie()
        };
        let two = Place::of(&two, &node);
        assert_eq!(two.len(), 2);
        assert!(two[0].at.x < 0.0 && two[0].looks.x < 0.0);
        assert!(two[1].at.x > 0.0 && two[1].looks.x > 0.0);
    }

    /// Whoever stands before a seat with their back to it is on it, and nobody else.
    #[test]
    fn one_sits_who_stands_before_it_and_looks_away() {
        let seats = Seats::with(bench(1));
        let place = seats.all()[0];
        let feet = Vec3::new(place.before.x, 2.0, place.before.y);
        let yaw = place.facing();
        let (own, board) = seats.under(feet, yaw).expect("sits");
        assert_eq!(own, place);
        assert!((board.high - 0.45).abs() < 1e-4);
        assert!((board.back - Sit::BEFORE).abs() < 1e-4);
        assert!(seats.under(feet, yaw + 0.5).is_none(), "looks elsewhere");
        assert!(
            seats.under(feet + Vec3::X * 0.3, yaw).is_none(),
            "beside it"
        );
        assert!(seats.under(feet - Vec3::Y * 2.0, yaw).is_none(), "below it");
        // Whoever the bench itself keeps off it a little sits in the middle of it too.
        let ahead = place.looks.extend(0.0).xzy();
        let (_, board) = seats.under(feet + ahead * 0.13, yaw).expect("sits");
        assert!((board.back - Sit::BEFORE - 0.13).abs() < 1e-4);
        assert!(seats.under(feet + ahead * 0.2, yaw).is_none(), "off it");
    }

    /// A push that is over at once gets nobody up again, and walking off does.
    #[test]
    fn a_push_gets_nobody_up() {
        let place = bench(1)[0].stood_before(2.0);
        let mut seated = Seated::default();
        let mut last = 0.0;
        for k in 0..120 {
            let pushed = if k > 40 && k % 30 < 3 { 0.2 } else { 0.0 };
            seated.go_on(1.0 / 60.0, Some(place), pushed);
            assert!(seated.through >= last, "{k}");
            last = seated.through;
        }
        assert!(last > 0.99);
        seated.go_on(1.0 / 60.0, Some(place), 0.5);
        assert!(seated.through < last);
    }

    /// They go down, stay, and are up again soon once they walk off.
    #[test]
    fn they_go_down_and_get_up() {
        let place = bench(1)[0].stood_before(2.0);
        let mut seated = Seated::default();
        for _ in 0..120 {
            seated.go_on(1.0 / 60.0, Some(place), 0.0);
        }
        assert!(seated.through > 0.99);
        let mut frames = 0;
        while seated.is_down() {
            seated.go_on(1.0 / 60.0, None, 1.5);
            frames += 1;
        }
        assert!(frames < 20, "{frames}");
        assert!(seated.place.is_none());
    }
}
