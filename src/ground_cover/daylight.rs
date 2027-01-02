//! How much daylight gets in under a roof (#2174).
//!
//! The game lights everything by one whole sky, and of what stands between
//! only the sun knows: it throws shadows, the sky does not. So a room was as
//! bright as the meadow before its door, seen from in there and through the
//! door alike, and every house with an inside looked like a shell. Here the
//! share of the sky each place under a roof sees is felt out, and what is
//! drawn there takes the sky's light by that share: the parts from the
//! shelter map's blue (`weathered.wesl`), the ground from the alpha of the
//! weight map's second layer (`splat.wesl`).
//!
//! **What is felt.** Every texel of the shelter map with a roof a person can
//! stand under. From the height of their head rays go out all round, level
//! ones and steep ones ([`ways`]). A way is open where nothing stands within
//! [`cfg::REACH_M`], or something the sky itself lights: the house across the
//! street sends light in as well. A window is open where its pane is not
//! solid, and so is a door: a door never is, as it moves.
//!
//! **Light goes round corners.** Each texel then takes half its light from
//! the ones beside it that no wall parts it from ([`settle`]), a few times
//! over. That is what makes a room brighter toward its door and evens out
//! what a few rays cannot tell.
//!
//! **Where nobody gets in** nothing is said ([`CLOSED`]): a texel in the
//! middle of a wall, and the hollow of a house that has no inside. The shader
//! passes over those, or the outside of such a house would take on its dark
//! wherever a wall runs close by a texel's middle.
//!
//! **What it costs.** Rays, in the time a frame can spare
//! ([`cfg::A_FRAME_MS`]), the places near the eye first and written as soon
//! as they are done ([`DaylightJob`]). Nothing afterwards: it is felt anew
//! only when the shelter is drawn anew. A region whose owner says that it is
//! indoors (`crate::indoors`) has its light from there, and a tunnel its own
//! daylight (`crate::terrain::tunnels`): neither is felt.

use bevy::platform::collections::HashMap;
use bevy::prelude::*;

use super::{GroundCover, mesh_height, replace, write_shelter_layer};
use crate::camera::{IsWorldCamera, Solids};
use crate::config::terrain::daylight as cfg;
use crate::state::LiveRoomRecord;
use crate::terrain::FinishedHeightMap;
use crate::water::WaterSurfaces;

/// What a texel says that nobody can stand in.
pub const CLOSED: f32 = -1.0;

/// The ways felt from a head: this many round, level, half up and steep.
const ROUND: usize = 8;
const UP_DEG: [f32; 3] = [7.0, 30.0, 58.0];
/// What the way straight up counts for.
const OVERHEAD: f32 = 4.0;

/// How far up at a time a way out of something solid is looked for (m).
const CLIMBS_M: f32 = 0.6;

/// How often light is handed on from texel to texel.
const ROUNDS: usize = 12;

/// The four texels beside one: their steps in X and Z.
const BESIDE: [[i32; 2]; 4] = [[1, 0], [0, 1], [-1, 0], [0, -1]];

/// What a texel under a roof has found out.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Felt {
    /// The share of the ways that lead to light.
    open: f32,
    /// Whether nothing stands between it and each of [`BESIDE`].
    joined: [bool; 4],
}

/// The ways one looks for light, each ring turned against the one under it.
fn ways() -> impl Iterator<Item = Dir3> {
    UP_DEG.into_iter().enumerate().flat_map(|(ring, up)| {
        let (up, level) = up.to_radians().sin_cos();
        (0..ROUND).filter_map(move |k| {
            let turn = (k as f32 + ring as f32 / 3.0) / ROUND as f32 * std::f32::consts::TAU;
            Dir3::new(Vec3::new(turn.sin() * level, up, turn.cos() * level)).ok()
        })
    })
}

/// How high a head is that stands at `foot` under a roof whose top is at
/// `top`: over the floor, which may lie well over the ground on a plinth, or
/// on posts with no room to stand between them. `None` where it is solid all
/// the way. `hit` tells how far off something stands from a place, that way,
/// and nought inside of it.
fn head_over(
    foot: Vec3,
    top: f32,
    hit: &dyn Fn(Vec3, Dir3, f32) -> Option<f32>,
) -> Option<(Vec3, bool)> {
    let mut head = foot + Vec3::Y * cfg::HEAD_M;
    let mut climbing = false;
    while head.y < top - 0.25 {
        match hit(head, Dir3::Y, cfg::OVERHEAD_M) {
            Some(off) if off < 1e-3 => {
                head.y += CLIMBS_M;
                climbing = true;
            }
            // Out of it: as high over it as over any floor.
            _ if climbing => {
                let over = hit(head, Dir3::NEG_Y, CLIMBS_M).unwrap_or(CLIMBS_M);
                head.y += cfg::HEAD_M - over;
                climbing = false;
            }
            // Under a floor one cannot stand under, and there is a storey
            // over it.
            Some(off) if off < cfg::ROOM_M - cfg::HEAD_M && head.y + off + cfg::ROOM_M < top => {
                head.y += off + 0.02;
                climbing = true;
            }
            over => return Some((head, over.is_none())),
        }
    }
    None
}

/// Look for light from `foot` under the roof `top`. `lit` tells whether the
/// sky lights a place, `step` is a texel's width (m).
fn feel(
    foot: Vec3,
    top: f32,
    step: f32,
    hit: &dyn Fn(Vec3, Dir3, f32) -> Option<f32>,
    lit: &dyn Fn(Vec3) -> bool,
) -> Option<Felt> {
    let (head, overhead) = head_over(foot, top, hit)?;
    let mut light = if overhead { OVERHEAD } else { 0.0 };
    let mut all = OVERHEAD;
    for way in ways() {
        all += 1.0;
        light += match hit(head, way, cfg::REACH_M) {
            None => 1.0,
            Some(off) if lit(head + *way * (off - 0.05)) => cfg::A_LIT_WALL,
            Some(_) => 0.0,
        };
    }
    let joined = BESIDE.map(|[x, z]| {
        Dir3::new(Vec3::new(x as f32, 0.0, z as f32))
            .is_ok_and(|way| hit(head, way, step).is_none())
    });
    Some(Felt {
        open: light / all,
        joined,
    })
}

/// The daylight of each texel in `felt`, on a map `size` texels wide, where a
/// texel that is not in it lies under the open sky: 0 to 1 as it looks, or
/// [`CLOSED`].
fn settle(felt: &[(u32, Option<Felt>)], size: usize) -> Vec<(u32, f32)> {
    let places: HashMap<u32, usize> = felt
        .iter()
        .enumerate()
        .map(|(i, &(texel, _))| (texel, i))
        .collect();
    /// What lies beside a texel, past no wall.
    #[derive(Clone, Copy)]
    enum Beside {
        Wall,
        Sky,
        Place(usize),
    }
    let beside: Vec<[Beside; 4]> = felt
        .iter()
        .map(|&(texel, place)| {
            let Some(place) = place else {
                return [Beside::Wall; 4];
            };
            let (i, j) = (texel as usize % size, texel as usize / size);
            std::array::from_fn(|k| {
                let [x, z] = BESIDE[k];
                let (i, j) = (i as i32 + x, j as i32 + z);
                let on = 0..size as i32;
                if !place.joined[k] {
                    Beside::Wall
                } else if !on.contains(&i) || !on.contains(&j) {
                    Beside::Sky
                } else {
                    match places.get(&((j as usize * size + i as usize) as u32)) {
                        Some(&other) if felt[other].1.is_some() => Beside::Place(other),
                        Some(_) => Beside::Wall,
                        None => Beside::Sky,
                    }
                }
            })
        })
        .collect();

    // Light finds a way in where any texel of a hollow sees it.
    let mut reached: Vec<bool> = felt
        .iter()
        .zip(&beside)
        .map(|((_, place), beside)| {
            place.is_some_and(|place| place.open > 0.0)
                || beside.iter().any(|b| matches!(b, Beside::Sky))
        })
        .collect();
    let mut next: Vec<usize> = (0..felt.len()).filter(|&i| reached[i]).collect();
    while let Some(i) = next.pop() {
        for b in beside[i] {
            if let Beside::Place(other) = b
                && !std::mem::replace(&mut reached[other], true)
            {
                next.push(other);
            }
        }
    }

    let own: Vec<f32> = felt
        .iter()
        .map(|(_, place)| place.map_or(0.0, |place| place.open))
        .collect();
    let mut light = own.clone();
    for _ in 0..ROUNDS {
        light = beside
            .iter()
            .zip(&own)
            .map(|(beside, own)| {
                let (mut sum, mut met) = (0.0, 0.0);
                for b in beside {
                    let from = match *b {
                        Beside::Wall => continue,
                        Beside::Sky => 1.0,
                        Beside::Place(other) => light[other],
                    };
                    sum += from;
                    met += 1.0;
                }
                if met > 0.0 {
                    0.5 * own + 0.5 * sum / met
                } else {
                    *own
                }
            })
            .collect();
    }
    felt.iter()
        .enumerate()
        .map(|(i, &(texel, _))| {
            // An eye gets used to a room: a twentieth of the sky looks like a
            // fifth of it.
            let day = if reached[i] {
                light[i].clamp(0.0, 1.0).sqrt()
            } else {
                CLOSED
            };
            (texel, day)
        })
        .collect()
}

/// Feeling the daylight, a little in every frame.
#[derive(Resource, Default)]
pub struct DaylightJob {
    /// The shelter was drawn anew: everything is to be felt again.
    wanted: bool,
    /// The texels still to be felt, each with its foot and its roof, the
    /// nearest to the eye last.
    todo: Vec<(u32, Vec3, f32)>,
    /// How many of them are left when the near ones are done.
    far: usize,
    felt: Vec<(u32, Option<Felt>)>,
    /// What the rays have taken so far (ms).
    rays_ms: f32,
    /// Whether the roofs near the eye have been drawn since the ground came:
    /// from then on the map says something, if only what stood there before.
    told: bool,
}

impl DaylightJob {
    /// The shelter was drawn anew, `first` for the first time on its ground.
    pub(super) fn start(&mut self, first: bool) {
        *self = Self {
            wanted: true,
            told: self.told && !first,
            ..Self::default()
        };
    }

    /// Whether the map tells the daylight near the eye.
    pub(super) fn tells(&self) -> bool {
        self.told
    }

    /// Whether some daylight is still to be felt: the render tool waits for
    /// it.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn pending(&self) -> bool {
        self.wanted || !self.todo.is_empty()
    }
}

/// The texels of `cover` somebody can stand in under a roof, the nearest to
/// `eye` last, and how many lie past [`cfg::NEAR_M`]. On `water` one stands
/// at its surface: under a house in a lake nobody walks on the bottom.
fn places(
    cover: &GroundCover,
    ground: &FinishedHeightMap,
    water: Option<&WaterSurfaces>,
    eye: Vec3,
) -> (Vec<(u32, Vec3, f32)>, usize) {
    let mut places: Vec<(f32, (u32, Vec3, f32))> = cover
        .shelter_map
        .roofs()
        .filter_map(|(texel, at, top)| {
            let mut foot = Vec3::new(at.x, mesh_height(&ground.0, at), at.y);
            if let Some((_, level)) = water.and_then(|water| water.still_at(foot)) {
                foot.y = foot.y.max(level);
            }
            let head = foot + Vec3::Y * cfg::HEAD_M;
            (top > foot.y + cfg::ROOM_M
                && (ground.tunnels().is_none() || ground.in_tunnel(head).is_none()))
            .then(|| (foot.distance_squared(eye), (texel, foot, top)))
        })
        .collect();
    places.sort_by(|a, b| b.0.total_cmp(&a.0));
    let far = places.partition_point(|(off, _)| *off > cfg::NEAR_M * cfg::NEAR_M);
    (places.into_iter().map(|(_, place)| place).collect(), far)
}

/// Feel for as long as a frame can spare, and draw what is done.
#[allow(clippy::too_many_arguments)] // Bevy system: each arg is a distinct resource/query.
pub(super) fn feel_the_daylight(
    mut job: ResMut<DaylightJob>,
    mut cover: ResMut<GroundCover>,
    ground: Option<Res<FinishedHeightMap>>,
    record: Option<Res<LiveRoomRecord>>,
    water: Option<Res<WaterSurfaces>>,
    solids: Solids,
    eye: Query<&GlobalTransform, IsWorldCamera>,
    mut images: ResMut<Assets<Image>>,
) {
    let Some(ground) = ground else {
        *job = DaylightJob::default();
        return;
    };
    if std::mem::take(&mut job.wanted) {
        let indoors = record.is_some_and(|record| record.0.environment.indoors.is_some());
        let eye = eye
            .iter()
            .next()
            .map_or(Vec3::ZERO, |eye| eye.translation());
        (job.todo, job.far) = if indoors {
            (Vec::new(), 0)
        } else {
            places(&cover, &ground, water.as_deref(), eye)
        };
        if job.todo.is_empty() {
            draw(&mut cover, &mut images, &ground, &[], true);
            job.told = true;
            return;
        }
    }
    if job.todo.is_empty() {
        return;
    }
    let began = bevy::platform::time::Instant::now();
    let step = cover.shelter_map.texel();
    let hit = |from: Vec3, way: Dir3, far: f32| solids.off(from, way, far);
    let lit = |at: Vec3| {
        cover.shelter_map.part_top_at(at.xz())
            < at.y + crate::config::terrain::ground_cover::SHELTER_CLEARANCE
    };
    let near_done = loop {
        let Some((texel, foot, top)) = job.todo.pop() else {
            break false;
        };
        let felt = feel(foot, top, step, &hit, &lit);
        job.felt.push((texel, felt));
        if job.todo.len() == job.far && job.far > 0 {
            break true;
        }
        if began.elapsed().as_secs_f32() * 1000.0 > cfg::A_FRAME_MS {
            break false;
        }
    };
    job.rays_ms += began.elapsed().as_secs_f32() * 1000.0;
    let done = job.todo.is_empty();
    if near_done || done {
        let day = settle(&job.felt, cover.shelter_map.size());
        draw(&mut cover, &mut images, &ground, &day, done);
        job.told = true;
    }
    if done {
        info!(
            "daylight under {} texels of roof, {:.1} ms of rays",
            job.felt.len(),
            job.rays_ms
        );
        *job = DaylightJob {
            told: true,
            ..default()
        };
    }
}

/// Lay `day` on the map and on the ground's. `all` says that there is no
/// other roof.
fn draw(
    cover: &mut ResMut<GroundCover>,
    images: &mut Assets<Image>,
    ground: &FinishedHeightMap,
    day: &[(u32, f32)],
    all: bool,
) {
    let mut daylight = if all {
        vec![1.0; cover.daylight.len()]
    } else {
        cover.daylight.clone()
    };
    for &(texel, day) in day {
        if let Some(at) = daylight.get_mut(texel as usize) {
            *at = day;
        }
    }
    if daylight == cover.daylight {
        return;
    }
    cover.daylight = daylight;
    replace(
        images,
        &cover.shelter,
        cover.shelter_map.image(&cover.daylight),
    );
    write_shelter_layer(images, cover, &ground.0);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A room 8 m by 6 m and 3 m high, its floor on the ground, its walls
    /// 0.3 m thick, with a doorway 1.2 m wide and 2.2 m high in the middle of
    /// its front at -Z - or none - told ray by ray in steps of 2 cm.
    fn room(door: bool) -> impl Fn(Vec3, Dir3, f32) -> Option<f32> {
        move |from, way, far| {
            let solid = |p: Vec3| {
                let out = p.x.abs() < 4.3 && p.z.abs() < 3.3 && (0.0..3.3).contains(&p.y);
                let hollow = p.x.abs() < 4.0 && p.z.abs() < 3.0 && p.y < 3.0;
                let way_in = door && p.x.abs() < 0.6 && p.z < -2.9 && p.y < 2.2;
                out && !hollow && !way_in
            };
            (0..=(far / 0.02) as usize)
                .map(|k| k as f32 * 0.02)
                .find(|&off| solid(from + *way * off))
        }
    }

    /// Every texel of a map 16 m across that lies under that room's roof.
    fn felt(door: bool) -> Vec<(u32, Option<Felt>)> {
        let hit = room(door);
        (0..256u32)
            .filter_map(|texel| {
                let at = Vec3::new((texel % 16) as f32 - 7.5, 0.0, (texel / 16) as f32 - 7.5);
                let under = at.x.abs() < 4.3 && at.z.abs() < 3.3;
                let lit = |p: Vec3| p.x.abs() > 4.3 || p.z.abs() > 3.3;
                under.then(|| (texel, feel(at, 3.3, 1.0, &hit, &lit)))
            })
            .collect()
    }

    fn at(day: &[(u32, f32)], x: f32, z: f32) -> f32 {
        let texel = (z + 7.5).round() as u32 * 16 + (x + 7.5).round() as u32;
        day.iter()
            .find(|(t, _)| *t == texel)
            .expect("under the roof")
            .1
    }

    /// A room with a door is dim, and the dimmer the further in.
    #[test]
    fn a_room_is_brighter_by_its_door() {
        let day = settle(&felt(true), 16);
        let (door, middle, back) = (at(&day, 0.5, -2.5), at(&day, 0.5, 0.5), at(&day, 3.5, 2.5));
        assert!(door > middle && middle > back, "{door} {middle} {back}");
        assert!((0.3..0.8).contains(&door), "{door}");
        assert!((0.02..0.35).contains(&back), "{back}");
    }

    /// The hollow of a house without a door says nothing, or its dark would
    /// come through its walls.
    #[test]
    fn a_house_nobody_gets_into_is_closed() {
        assert!(
            settle(&felt(false), 16)
                .iter()
                .all(|(_, day)| *day == CLOSED)
        );
    }

    /// Under a roof on posts it is nearly as bright as before it.
    #[test]
    fn a_roof_on_posts_takes_little() {
        let roof = |from: Vec3, way: Dir3, _: f32| {
            let off = (3.0 - from.y) / way.y.max(1e-6);
            let at = from + *way * off;
            (at.x.abs() < 3.0 && at.z.abs() < 3.0).then_some(off)
        };
        let under = |p: Vec3| p.x.abs() > 3.0 || p.z.abs() > 3.0;
        let felt = feel(Vec3::ZERO, 3.2, 1.0, &roof, &under).expect("one stands there");
        let day = settle(&[(40, Some(felt))], 16)[0].1;
        assert!((0.7..0.97).contains(&day), "{day}");
    }

    /// Something solid from each of `solid`'s feet to its head, as wide as
    /// the world, told up and down.
    fn layers(solid: &[[f32; 2]]) -> impl Fn(Vec3, Dir3, f32) -> Option<f32> + '_ {
        move |from, way, far| {
            solid
                .iter()
                .filter_map(|&[low, high]| {
                    let off = if way.y > 0.0 {
                        (high > from.y).then_some(low - from.y)
                    } else {
                        (low < from.y).then_some(from.y - high)
                    };
                    off.map(|off| off.max(0.0))
                })
                .filter(|&off| off <= far)
                .min_by(f32::total_cmp)
        }
    }

    /// On a plinth a head is over the plinth's floor, and inside a solid
    /// block nowhere.
    #[test]
    fn a_head_is_over_the_floor() {
        let on = |solid: &[[f32; 2]]| {
            head_over(Vec3::ZERO, 6.0, &layers(solid)).map(|(head, sky)| (head.y, sky))
        };
        assert_eq!(on(&[[5.7, 6.0]]), Some((cfg::HEAD_M, false)));
        let (head, sky) = on(&[[-1.0, 2.0], [5.7, 6.0]]).expect("over the plinth");
        assert!(!sky && (head - 2.0 - cfg::HEAD_M).abs() < 1e-3, "{head}");
        assert_eq!(on(&[[-1.0, 6.0]]), None);
    }

    /// In a house on posts a head is in the house where nobody can stand
    /// between them, and between them where one can; and under a low awning
    /// with nothing on it one is under the awning.
    #[test]
    fn a_house_on_posts_is_felt_in_the_house() {
        let on = |solid: &[[f32; 2]], top: f32| {
            let (head, _) = head_over(Vec3::ZERO, top, &layers(solid)).expect("one stands there");
            head.y
        };
        let house = |floor: f32| [[floor - 0.2, floor], [floor + 2.6, floor + 2.9]];
        let low = on(&house(1.8), 4.7);
        assert!((low - 1.8 - cfg::HEAD_M).abs() < 1e-3, "{low}");
        assert_eq!(on(&house(3.0), 5.9), cfg::HEAD_M);
        assert_eq!(on(&[[1.8, 2.0]], 2.0), cfg::HEAD_M);
    }
}
