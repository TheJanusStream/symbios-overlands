//! What a visitor does to those who live here (#2173): waves at people and they wave
//! back, strokes an animal that lets itself be stroked, throws grain and the geese come
//! running.
//!
//! **A deed is all that is told to the others** ([`crate::protocol`]): who did what, and
//! where. What comes of it every machine works out for itself from that and from where
//! everybody stands, as it does with a deer that runs from somebody
//! ([`super::mover`]), and all of them come to much the same.
//!
//! A wave is no deed of its own: whoever's body waves, for a key or for a "hello" in the
//! chat, has waved.

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use bevy_symbios_avatar::{AvatarBody, Drive};
use symbios_avatar::Hold;
use symbios_avatar::animal::species;

use super::Dweller;
use super::round::{draw, share};
use super::seats::Seated;
use crate::player::emote::{Emote, EmoteRequest};
use crate::player::rigged::RiggedRoot;

/// Something a visitor does to those who live here.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Deed {
    /// Waves, or greets as their body does.
    Wave,
    /// Strokes whoever stands at the place.
    Stroke,
    /// Throws grain to the place.
    Feed,
}

impl Deed {
    /// What it is called where an agent asks for it.
    pub fn word(self) -> &'static str {
        match self {
            Deed::Wave => "wave",
            Deed::Stroke => "stroke",
            Deed::Feed => "feed",
        }
    }

    /// Its code on the wire; a wave goes there as the gesture it is.
    pub(crate) fn wire(self) -> u8 {
        match self {
            Deed::Wave => 1,
            Deed::Stroke => 2,
            Deed::Feed => 3,
        }
    }

    /// The deed of a code, if this build knows it.
    pub(crate) fn of_wire(code: u8) -> Option<Self> {
        [Deed::Wave, Deed::Stroke, Deed::Feed]
            .into_iter()
            .find(|deed| deed.wire() == code)
    }

    /// How long it goes on for those who live here (s).
    fn lasts(self) -> f32 {
        match self {
            Deed::Wave => 3.0,
            Deed::Stroke => STROKES,
            Deed::Feed => LIES,
        }
    }
}

/// How long one strokes an animal (s), and the share of it in which the hand goes out,
/// and in which it comes back.
pub(super) const STROKES: f32 = 3.4;
pub(super) const REACHES_OUT: f32 = 0.2;

/// How long grain lies before the last of it is eaten (s).
const LIES: f32 = 24.0;

/// How far from whoever did it a deed may be: a peer says where (m).
const REACHES: f32 = 6.0;

/// How near to the place of a stroke an animal stands that is meant by it (m).
const MEANT: f32 = 2.5;

/// How near one has to be to stroke an animal, and for each metre it is tall (m): a dog
/// that greets somebody stops two steps before them. It comes the rest of the way.
const BY: f32 = 2.1;
const BY_EACH: f32 = 0.5;

/// How near it then comes, and for each metre it is tall (m): half its own length and an
/// arm's; and how long a hand waits for it (s).
const COMES: f32 = 0.45;
const COMES_EACH: f32 = 0.62;
const WAITS: f32 = 2.5;

/// From how far off somebody is seen to wave, and a dog comes running (m).
const WAVED: f32 = 13.0;
const CALLED: f32 = 26.0;

/// From how far off grain is seen (m).
const SEEN: f32 = 16.0;

/// The most deeds that go on at once in a world, and of feeding, of one visitor.
const MOST: usize = 32;
const THROWS: usize = 3;

/// Somebody did something: told of every visitor, the player and the others.
#[derive(Message, Clone, Copy, Debug)]
pub struct Did {
    pub deed: Deed,
    /// The body of whoever did it, as the network knows it.
    pub by: Entity,
    pub at: Vec3,
}

/// A deed that goes on.
#[derive(Clone, Debug)]
pub(super) struct Made {
    /// Counts up over all of them.
    pub(super) number: u32,
    pub(super) deed: Deed,
    pub(super) by: Entity,
    pub(super) at: Vec3,
    pub(super) age: f32,
    /// Whom it is done to, if that is one of them.
    pub(super) to: Option<Entity>,
    /// How long it still waits for them (s).
    waits: f32,
    /// Who has come to eat, each with its place round the middle of it, and how much
    /// ground they take (m2).
    eat: Vec<(Entity, Vec2)>,
    ground: f32,
}

impl Made {
    /// Who has come to eat of it.
    pub(super) fn eaters(&self) -> impl Iterator<Item = Entity> + '_ {
        self.eat.iter().map(|(who, _)| *who)
    }

    /// Gives `who`, who is so tall, a place to eat at where nobody else stands.
    fn seats(&mut self, who: Entity, tall: f32) {
        // Turned on by the golden angle each time, and out by the ground each takes:
        // so they stand evenly round it, large ones among small.
        let own = (0.3 + 0.55 * tall).powi(2);
        let out = (self.ground + 0.6 * own).sqrt().min(5.0);
        let turn = self.eat.len() as f32 * 2.399_963 + self.at.x;
        self.ground += own;
        self.eat.push((who, Vec2::from_angle(turn) * out));
    }
}

/// What is being done to those who live here.
#[derive(Resource, Default)]
pub(crate) struct Deeds {
    all: Vec<Made>,
    made: u32,
}

/// What a deed has somebody do who lives here.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Asks {
    /// To wave back at somebody, or to come to them.
    Greets { number: u32, by: Entity },
    /// To hold still for somebody.
    Stroked { number: u32, by: Entity },
    /// To come and eat, with its own place at the grain.
    Eats { at: Vec2, middle: Vec2 },
}

/// What a kind makes of what is done to it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Likes {
    /// It waves back, or comes when it is called.
    pub(super) greets: bool,
    /// How far off it sees somebody wave (m).
    pub(super) sees: f32,
    pub(super) grain: bool,
}

impl Deeds {
    /// `by` strokes `to`, and has for two seconds.
    #[cfg(test)]
    pub(super) fn stroking(by: Entity, to: Entity) -> Self {
        let made = Made {
            number: 1,
            deed: Deed::Stroke,
            by,
            at: Vec3::ZERO,
            age: 2.0,
            to: Some(to),
            waits: 0.0,
            eat: Vec::new(),
            ground: 0.0,
        };
        Self {
            all: vec![made],
            made: 1,
        }
    }

    /// What `by` has done that is still to be seen.
    pub(super) fn by(&self, by: Entity) -> impl Iterator<Item = &Made> {
        self.all.iter().filter(move |made| made.by == by)
    }

    /// What they ask of `who`, the member of that number, who is at `here`; `seed` is
    /// that of their piece.
    pub(super) fn of(
        &self,
        who: Entity,
        (seed, member): (u64, usize),
        here: Vec3,
        likes: Likes,
    ) -> Option<Asks> {
        let stroked = self
            .all
            .iter()
            .find(|made| made.deed == Deed::Stroke && made.to == Some(who))
            .map(|made| Asks::Stroked {
                number: made.number,
                by: made.by,
            });
        if stroked.is_some() {
            return stroked;
        }
        if likes.grain
            && let Some(made) = self
                .all
                .iter()
                .filter(|made| made.deed == Deed::Feed && made.age > 0.5)
                .filter_map(|made| {
                    let (_, place) = made.eat.iter().find(|(eats, _)| *eats == who)?;
                    Some((made.at, *place))
                })
                .min_by(|a, b| a.0.distance(here).total_cmp(&b.0.distance(here)))
        {
            let (at, place) = made;
            return Some(Asks::Eats {
                at: at.xz() + place,
                middle: at.xz(),
            });
        }
        self.all
            .iter()
            .filter(|made| made.deed == Deed::Wave && likes.greets)
            .filter(|made| is_near(made.at, here, likes.sees))
            // Not all of them, and not all at once.
            .find(|made| {
                let of = |what: u64| share(seed, [42, u64::from(made.number), what]);
                let own = member as u64;
                of(2 * own) < 0.85 && made.age > 0.35 + 1.2 * of(2 * own + 1)
            })
            .map(|made| Asks::Greets {
                number: made.number,
                by: made.by,
            })
    }

    /// Ends all of them: whoever they were done to lives in another world.
    pub(super) fn end(&mut self) {
        self.all.clear();
    }

    /// Whether `by` may do `deed` now, or is at it still.
    fn is_free(&self, by: Entity, deed: Deed) -> bool {
        let theirs = |made: &&Made| made.by == by && made.deed == deed;
        let most = if deed == Deed::Feed { THROWS } else { 1 };
        self.all.len() < MOST && self.all.iter().filter(theirs).count() < most
    }

    /// Whether nothing goes on.
    pub(super) fn is_quiet(&self) -> bool {
        self.all.is_empty()
    }

    /// What the hands of `by` are at: what they did last.
    pub(super) fn of_hands(&self, by: Entity) -> Option<&Made> {
        self.all
            .iter()
            .filter(|made| made.by == by && made.deed != Deed::Wave)
            .min_by(|a, b| a.age.total_cmp(&b.age))
    }

    /// The feeding that goes on, each with its number and the place.
    pub(super) fn thrown(&self) -> impl Iterator<Item = &Made> {
        self.all.iter().filter(|made| made.deed == Deed::Feed)
    }
}

/// Whether `here` is less than `far` from `at`, and about as high.
fn is_near(at: Vec3, here: Vec3, far: f32) -> bool {
    (at.y - here.y).abs() < 6.0 && at.xz().distance(here.xz()) < far
}

/// How near an animal comes to be stroked that is so tall (m). A horse carries its head
/// farther before it than a dog does, and as high as one's own.
pub(super) fn comes_to(tall: f32) -> f32 {
    COMES + COMES_EACH * tall + 0.45 * (tall - 0.9).max(0.0)
}

/// How one of `who`, as their habit has it, takes what is done to them.
pub(super) fn likes_of(habit: &super::Habit) -> Likes {
    Likes {
        greets: habit.talks > 0.0 || habit.greets,
        sees: if habit.greets { CALLED } else { WAVED },
        grain: habit.grain,
    }
}

/// Takes in what was done, and lets go of what is over.
pub(super) fn gather(
    time: Res<Time>,
    mut deeds: ResMut<Deeds>,
    mut did: MessageReader<Did>,
    emotes: Option<MessageReader<EmoteRequest>>,
    bodies: Query<&GlobalTransform>,
    dwellers: Query<(Entity, &Dweller)>,
) {
    let dt = time.delta_secs();
    for made in &mut deeds.all {
        // How much too far off the animal is for a hand to reach it.
        let short = made.to.map_or(0.0, |to| {
            let stands = bodies.get(made.by).map(GlobalTransform::translation);
            stands.and_then(|at| Ok((at, dwellers.get(to)?))).map_or(
                0.0,
                |(stands, (_, dweller))| {
                    stands.xz().distance(dweller.stands().xz()) - comes_to(dweller.tall)
                },
            )
        });
        // A hand goes out once it is there, and comes back when one of them goes.
        if made.age <= 0.0 && short > 0.3 && made.waits > 0.0 {
            made.waits -= dt;
        } else {
            made.age += dt;
        }
        let back = (1.0 - REACHES_OUT) * STROKES;
        if short > 0.8 && 0.0 < made.age && made.age < back {
            made.age = (STROKES - made.age).max(back);
        }
        if made.deed == Deed::Feed && made.age < 0.8 * LIES {
            let mut come: Vec<_> = dwellers
                .iter()
                .filter(|(_, dweller)| dweller.home.round.habit().grain)
                .filter(|(_, dweller)| is_near(made.at, dweller.stands(), SEEN))
                .filter(|(who, _)| made.eat.iter().all(|(eats, _)| eats != who))
                .map(|(who, dweller)| ((dweller.seed, dweller.member), who, dweller.tall))
                .collect();
            // In the same order for everybody who sees them.
            come.sort_by_key(|(own, ..)| *own);
            for (_, who, tall) in come {
                made.seats(who, tall);
            }
        }
    }
    deeds.all.retain(|made| made.age < made.deed.lasts());
    let waves = emotes.into_iter().flat_map(|mut emotes| {
        emotes
            .read()
            .filter(|request| request.emote == Some(Emote::Greeting))
            .map(|request| (Deed::Wave, request.chassis, None))
            .collect::<Vec<_>>()
    });
    let done = did.read().filter(|did| did.deed != Deed::Wave);
    let done: Vec<_> = waves
        .chain(done.map(|did| (did.deed, did.by, Some(did.at))))
        .collect();
    for (deed, by, at) in done {
        let Ok(stands) = bodies.get(by).map(GlobalTransform::translation) else {
            continue;
        };
        let at = at.unwrap_or(stands);
        // A peer says where: no farther off than an arm throws.
        let fits = at.is_finite() && at.distance(stands) < REACHES;
        if !fits || !deeds.is_free(by, deed) {
            continue;
        }
        let to = (deed == Deed::Stroke)
            .then(|| {
                dwellers
                    .iter()
                    .filter(|(_, dweller)| dweller.home.round.habit().gentle && dweller.is_about())
                    .map(|(entity, dweller)| (entity, dweller.stands().distance(at)))
                    .filter(|(_, far)| *far < MEANT)
                    .min_by(|a, b| a.1.total_cmp(&b.1))
                    .map(|(entity, _)| entity)
            })
            .flatten();
        // Nobody strokes the air.
        if deed == Deed::Stroke && to.is_none() {
            continue;
        }
        deeds.made += 1;
        let number = deeds.made;
        deeds.all.push(Made {
            number,
            deed,
            by,
            at,
            age: 0.0,
            to,
            waits: WAITS,
            eat: Vec::new(),
            ground: 0.0,
        });
    }
}

/// What the player could do where they stand.
#[derive(Clone, Debug, PartialEq)]
pub struct Offer {
    pub deed: Deed,
    /// Whom to, as the record calls them.
    pub who: String,
    /// Where it is done.
    pub at: Vec3,
}

/// Those who live here, for whoever asks what could be done to them.
#[derive(SystemParam)]
pub struct Company<'w, 's> {
    dwellers: Query<'w, 's, &'static Dweller>,
    deeds: Option<Res<'w, Deeds>>,
}

impl Company<'_, '_> {
    /// What `by` could do, who stands at `feet` and looks along `ahead`: each deed at
    /// most once, the nearest to hand first, and none they are at still; `hands` is
    /// whether their body has any free ([`has_hands`]).
    pub fn offers(&self, by: Entity, feet: Vec3, ahead: Vec2, hands: bool) -> Vec<Offer> {
        let mut all = Vec::new();
        let about: Vec<(&Dweller, Vec2, f32)> = self
            .dwellers
            .iter()
            .filter(|dweller| dweller.is_about())
            .filter_map(|dweller| {
                let stands = dweller.stands();
                let off = stands.xz() - feet.xz();
                let level = (stands.y - feet.y).abs() < 2.5;
                level.then_some((dweller, off, off.length()))
            })
            .collect();
        let nearest = |fits: &dyn Fn(&Dweller, Vec2, f32) -> bool| {
            about
                .iter()
                .filter(|(dweller, off, far)| fits(dweller, *off, *far))
                .min_by(|a, b| a.2.total_cmp(&b.2))
        };
        let before =
            |off: Vec2, far: f32, least: f32| far < 0.3 || off.dot(ahead) / far.max(1e-3) > least;
        let offer = |deed: Deed, dweller: &Dweller, at: Vec3| Offer {
            deed,
            who: dweller.who.to_string(),
            at,
        };
        if hands
            && let Some((dweller, ..)) = nearest(&|dweller, off, far| {
                let near = BY + BY_EACH * dweller.tall;
                dweller.home.round.habit().gentle && far < near && before(off, far, 0.2)
            })
        {
            all.push(offer(Deed::Stroke, dweller, dweller.stands()));
        }
        if hands
            && let Some((dweller, off, far)) = nearest(&|dweller, off, far| {
                dweller.home.round.habit().grain && far < 8.0 && before(off, far, 0.0)
            })
        {
            // Between the two, and not before one's own feet.
            let way = off.normalize_or(ahead);
            let at = feet.xz() + way * (0.6 * far).clamp(2.0, 3.6);
            all.push(offer(Deed::Feed, dweller, at.extend(feet.y).xzy()));
        }
        if let Some((dweller, ..)) = nearest(&|dweller, off, far| {
            let habit = dweller.home.round.habit();
            habit.talks > 0.0 && far < 6.0 && before(off, far, 0.5)
        }) {
            all.push(offer(Deed::Wave, dweller, dweller.stands()));
        }
        if let Some(deeds) = &self.deeds {
            all.retain(|offer| deeds.is_free(by, offer.deed));
        }
        all
    }

    /// Whether any of them has a voice to be heard by.
    pub fn is_heard(&self) -> bool {
        use gen_jobs::voice::{Say, manner};
        let speaks = |dweller: &Dweller| manner(&dweller.who, Say::Idle).is_some();
        self.dwellers.iter().any(speaks)
    }
}

/// Whether a visitor's `body` has hands, and nothing else to do with them: not while it
/// swims or sits, nor while an editor holds its pose.
pub fn has_hands(body: &AvatarBody, drive: &Drive, seated: Option<&Seated>) -> bool {
    body.avatar.rig.build.is_some()
        && !drive.swimming
        && drive.hold == Hold::None
        && !seated.is_some_and(Seated::is_down)
}

/// Has the player do `offer`: told to those who live here and, by what reads [`Did`], to
/// the others.
pub fn does(
    offer: &Offer,
    by: Entity,
    did: &mut MessageWriter<Did>,
    emotes: &mut MessageWriter<EmoteRequest>,
) {
    if offer.deed == Deed::Wave
        && let Some(request) = crate::player::emote::request_for(by, "hello")
    {
        emotes.write(request);
    }
    did.write(Did {
        deed: offer.deed,
        by,
        at: offer.at,
    });
}

/// Whether those of `family` come for grain.
pub(super) fn eats_grain(family: species::Family) -> bool {
    use species::Family::*;
    matches!(
        family,
        Waterfowl | Fowl | Crows | Songbirds | Parrots | Pigs | Hares | Rodents | Deer
    )
}

/// One grain that was thrown.
#[derive(Component)]
pub(super) struct Grain {
    from: Vec3,
    to: Vec3,
    age: f32,
    /// When it is eaten (s).
    until: f32,
}

/// How many grains a hand holds, how long they fly (s) and how large one is drawn (m).
const GRAINS: u64 = 26;
const FLIES: f32 = 0.55;
const LARGE: f32 = 0.014;

/// How high a grain lies that was thrown by somebody at the height of `by`: on a bridge
/// or a paved `floor`, where there is one not far over them, or else on water, or on the
/// `ground`.
fn lies_at(ground: f32, floats: Option<f32>, floor: Option<f32>, by: f32) -> f32 {
    let floor = floor.filter(|floor| (floor - ground).abs() > 0.3 && *floor < by + 1.0);
    [floats, floor].into_iter().flatten().fold(ground, f32::max)
}

/// Throws the grain and lets it be eaten.
#[allow(clippy::too_many_arguments)]
pub(super) fn throw(
    mut commands: Commands,
    time: Res<Time>,
    deeds: Res<Deeds>,
    land: Option<Res<crate::terrain::FinishedHeightMap>>,
    water: Option<Res<crate::water::WaterSurfaces>>,
    bodies: Query<(&ChildOf, &GlobalTransform, &AvatarBody), With<RiggedRoot>>,
    dwellers: Query<&Dweller>,
    mut meshes: Option<ResMut<Assets<Mesh>>>,
    mut materials: Option<ResMut<Assets<StandardMaterial>>>,
    mut drawn: Local<Option<(Handle<Mesh>, Handle<StandardMaterial>)>>,
    mut last: Local<u32>,
    mut grains: Query<(Entity, &mut Grain, &mut Transform)>,
) {
    let dt = time.delta_secs();
    for (entity, mut grain, mut at) in &mut grains {
        grain.age += dt;
        if grain.age > grain.until {
            commands.entity(entity).despawn();
            continue;
        }
        let along = ((grain.age - HAND) / FLIES).clamp(0.0, 1.0);
        let mut place = grain.from.lerp(grain.to, along);
        place.y += 4.0 * 0.45 * along * (1.0 - along);
        at.set_if_neq(at.with_translation(place));
    }
    let (Some(meshes), Some(materials), Some(land)) = (&mut meshes, &mut materials, land) else {
        return;
    };
    for made in deeds.thrown().filter(|made| made.number > *last) {
        let Some((_, root, body)) = bodies
            .iter()
            .find(|(child_of, ..)| child_of.parent() == made.by)
        else {
            continue;
        };
        let feet = root.translation();
        // What they stand on here, those know whom it is thrown to.
        let ways = dwellers
            .iter()
            .filter(|dweller| dweller.home.round.habit().grain)
            .map(|dweller| (dweller.stands().distance_squared(made.at), dweller))
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|(_, dweller)| &dweller.home.ways);
        let (mesh, material) = drawn.get_or_insert_with(|| {
            (
                meshes.add(Sphere::new(1.0).mesh().uv(6, 4)),
                materials.add(StandardMaterial {
                    base_color: Color::srgb(0.86, 0.68, 0.32),
                    perceptual_roughness: 0.8,
                    ..default()
                }),
            )
        });
        let seed = u64::from(made.number) ^ u64::from(made.at.x.to_bits());
        let tall = body.avatar.rig.extent() * root.scale().y;
        let hand = feet + (made.at - feet).normalize_or_zero() * 0.3 * tall + Vec3::Y * 0.64 * tall;
        for k in 0..GRAINS {
            let of = |what: u64| (draw(seed, [43, k, what]) >> 40) as f32 / (1u64 << 24) as f32;
            let off = Vec2::from_angle(std::f32::consts::TAU * of(0)) * 0.85 * of(1).sqrt();
            let place = made.at.xz() + off;
            let ground = land.world_height_at(place.x, place.y);
            let floats = water
                .as_ref()
                .and_then(|water| water.still_at(Vec3::new(place.x, ground, place.y)))
                .map(|(_, level)| level);
            let floor = ways.and_then(|ways| ways.floor_at(place));
            let lies = lies_at(ground, floats, floor, feet.y);
            let to = Vec3::new(place.x, lies + 0.5 * LARGE, place.y);
            let size = LARGE * Vec3::new(1.0, 0.7, 1.5) * (0.8 + 0.5 * of(2));
            commands.spawn((
                Grain {
                    from: hand,
                    to,
                    age: -0.12 * of(4),
                    until: 3.0 + (LIES - 3.0) * of(3),
                },
                Mesh3d(mesh.clone()),
                MeshMaterial3d(material.clone()),
                Transform::from_translation(hand)
                    .with_rotation(Quat::from_rotation_y(6.0 * of(5)))
                    .with_scale(size),
                crate::world_builder::RoomEntity,
            ));
        }
    }
    *last = (*last).max(deeds.made);
}

/// When the hand that throws lets go (s).
pub(super) const HAND: f32 = 0.45;

#[cfg(test)]
mod tests {
    use super::*;

    fn deeds(all: &[(Deed, Vec3, f32)]) -> Deeds {
        let by = Entity::PLACEHOLDER;
        let made = |(k, (deed, at, age)): (usize, &(Deed, Vec3, f32))| Made {
            number: k as u32 + 1,
            deed: *deed,
            by,
            at: *at,
            age: *age,
            to: None,
            waits: 0.0,
            eat: Vec::new(),
            ground: 0.0,
        };
        Deeds {
            all: all.iter().enumerate().map(made).collect(),
            made: all.len() as u32,
        }
    }

    const GOOSE: Likes = Likes {
        greets: false,
        sees: WAVED,
        grain: true,
    };
    const PERSON: Likes = Likes {
        greets: true,
        sees: WAVED,
        grain: false,
    };

    /// Geese and hens come to the grain, each to a place of its own; people do not, nor
    /// does a goose that was not about.
    #[test]
    fn geese_come_to_the_grain() {
        let grain = Vec3::new(5.0, 1.0, 0.0);
        let mut deeds = deeds(&[(Deed::Feed, grain, 2.0)]);
        let mut all = World::new();
        let eaters: Vec<(Entity, f32)> = (0..12)
            .map(|k| (all.spawn_empty().id(), if k < 6 { 0.9 } else { 0.4 }))
            .collect();
        for (who, tall) in &eaters {
            deeds.all[0].seats(*who, *tall);
        }
        let asks = |who: Entity, likes| deeds.of(who, (3, 0), Vec3::Y, likes);
        let mut places = Vec::new();
        for (who, tall) in &eaters {
            let Some(Asks::Eats { at, middle }) = asks(*who, GOOSE) else {
                panic!("one does not come");
            };
            assert!(middle == grain.xz() && at.distance(middle) < 3.0);
            places.push((at, tall));
        }
        for (k, (a, tall)) in places.iter().enumerate() {
            for (b, other) in &places[k + 1..] {
                let own = 0.3 * (*tall + *other);
                assert!(a.distance(*b) > own, "{} of {own}", a.distance(*b));
            }
        }
        assert_eq!(asks(eaters[0].0, PERSON), None);
        assert_eq!(asks(all.spawn_empty().id(), GOOSE), None);
    }

    /// Most of those who see somebody wave, wave back, and not all in one moment.
    #[test]
    fn people_wave_back_one_after_the_other() {
        let back = |age: f32| {
            let deeds = deeds(&[(Deed::Wave, Vec3::ZERO, age)]);
            (0..200)
                .filter(|seed| {
                    let here = Vec3::new(4.0, 0.0, 0.0);
                    deeds
                        .of(Entity::PLACEHOLDER, (*seed, 2), here, PERSON)
                        .is_some()
                })
                .count()
        };
        assert_eq!(back(0.2), 0);
        let (some, all) = (back(0.8), back(2.9));
        assert!(
            (40..100).contains(&some) && (150..190).contains(&all),
            "{some} {all}"
        );
    }

    /// One stroke at a time and three handfuls of grain; another visitor is free, and
    /// all of it ends with the world.
    #[test]
    fn a_visitor_has_two_hands() {
        let mut deeds = deeds(&[
            (Deed::Stroke, Vec3::ZERO, 1.0),
            (Deed::Feed, Vec3::ZERO, 2.0),
            (Deed::Feed, Vec3::ZERO, 1.0),
        ]);
        let (one, other) = (Entity::PLACEHOLDER, Entity::from_raw_u32(7).unwrap());
        assert!(!deeds.is_free(one, Deed::Stroke) && deeds.is_free(other, Deed::Stroke));
        assert!(deeds.is_free(one, Deed::Feed) && deeds.is_free(one, Deed::Wave));
        let third = Made {
            number: 4,
            ..deeds.all[1].clone()
        };
        deeds.all.push(third);
        assert!(!deeds.is_free(one, Deed::Feed));
        deeds.end();
        assert!(deeds.is_quiet() && deeds.is_free(one, Deed::Stroke));
    }

    /// Grain lies on the bridge and not in the river under it, on the river where there
    /// is no bridge, and on the ground however high whoever threw it has jumped.
    #[test]
    fn grain_lies_on_what_there_is() {
        let lies = |floats, floor, by| lies_at(1.0, floats, floor, by);
        assert_eq!(lies(None, None, 1.0), 1.0);
        assert_eq!(lies(None, Some(1.1), 2.4), 1.0);
        assert_eq!(lies(Some(3.0), Some(5.0), 5.0), 5.0);
        assert_eq!(lies(Some(3.0), None, 5.0), 3.0);
        // Under the bridge, and on a river's bed.
        assert_eq!(lies(None, Some(5.0), 1.0), 1.0);
        assert_eq!(lies(Some(0.4), None, 1.0), 1.0);
    }

    /// What goes over the wire comes back as what it was, and nothing else does.
    #[test]
    fn a_deed_is_itself_again_over_the_wire() {
        for deed in [Deed::Wave, Deed::Stroke, Deed::Feed] {
            assert_eq!(Deed::of_wire(deed.wire()), Some(deed));
        }
        assert_eq!(Deed::of_wire(0), None);
        assert_eq!(Deed::of_wire(77), None);
    }
}
