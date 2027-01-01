//! "Renew this fire": the fires a world already holds, exchanged for the ones
//! the Catalogue places today ([`super::fire`]).
//!
//! A world's items are its owner's own copies, so new flames in the Catalogue
//! change nothing that stands: a fire placed last month still burns in soft
//! drops, or stands as three solid cones. This finds such a fire in an item's
//! tree and puts one of today's in its place - at its size, where it stood, in
//! its colour - and only when somebody asks (the World Editor's "This fire",
//! an agent's `renew-fire`).
//!
//! # What is known as an old fire
//!
//! - **Drops**: an emitter of the flame texture, as every kit's fires were,
//!   that names no flame book.
//! - **Tongues**: the solid flames of the northern pieces and the gold cups of
//!   the stone gateway, by the glow they alone were given; and the cones that
//!   burned at the places to find and in the games of a seeded world (#2171),
//!   by how they were made.
//! - **The Flame** of the play pieces, by its whole tree.
//!
//! Those standing together are one fire, and with them go the sparks and the
//! smoke that stood in them: today's brings its own. The light and the voice
//! they carried stay, as their owner set them, but for a wood fire's light,
//! which was the deep red of its coals and becomes firelight
//! ([`crate::making::light::firelight`]).

use std::sync::LazyLock;

use bevy::math::Vec3;

use super::fire::Fire;
use crate::items::play;
use crate::making::light::{FIRELIGHT, FLAMELIGHT, firelight};
use crate::measure;
use crate::pds::{
    Fp3, Generator, GeneratorKind, LightFlicker, LightSource, ParticleBlendMode, ParticleParams,
    RoomRecord, SovereignAudioConfig, SovereignTextureConfig,
};

/// The glows only a solid flame was given: colour and strength.
const TONGUES: [([f32; 3], f32); 4] = [
    ([1.0, 0.42, 0.06], 3.4),
    ([1.0, 0.20, 0.02], 2.6),
    ([1.0, 0.24, 0.02], 2.6),
    ([1.0, 0.42, 0.08], 4.5),
];

/// How strongly the cones glowed that burned in a seeded world, and of how many
/// sides they were.
const CONES: [f32; 3] = [3.0, 3.2, 2.4];
const CONE_SIDES: u32 = 7;

/// How far apart two parts of one fire stand at most, across (m), for each
/// metre the larger is high - and the least for a small one.
const APART: f32 = 0.35;
const APART_LEAST: f32 = 0.15;

/// How much higher today's flame is drawn than a solid one stood: it thins
/// toward a tip that comes and goes, where a cone was as high as it was.
const OVER_SOLID: f32 = 1.55;

/// The solid Flame of the play pieces and what stands for it now.
static PLAY: LazyLock<(Generator, Generator)> =
    LazyLock::new(|| (play::flame::solid_tree(), play::flame::tree()));

/// How many old fires `tree` holds.
pub(crate) fn old_fires(tree: &Generator) -> usize {
    if is_old_play_flame(tree) || drops(tree).is_some() {
        return 1 + inside(tree);
    }
    inside(tree)
}

/// How many old fires the items of `record` hold.
pub(crate) fn old_fires_of_world(record: &RoomRecord) -> usize {
    record.generators.values().map(old_fires).sum()
}

/// Renew every old fire of `record`. How many there were.
pub fn renew_world(record: &mut RoomRecord) -> usize {
    record.generators.values_mut().map(renew).sum()
}

fn inside(tree: &Generator) -> usize {
    fires_among(&tree.children).len() + tree.children.iter().map(inside).sum::<usize>()
}

/// Exchange every old fire of `tree` for one of today's. How many there were.
pub fn renew(tree: &mut Generator) -> usize {
    if is_old_play_flame(tree) {
        let stood = tree.transform.clone();
        *tree = PLAY.1.clone();
        tree.transform = stood;
        return 1;
    }
    let mut renewed = 0;
    // An item that is a fire by itself keeps its root, which is where the
    // world has placed it.
    if let Some(params) = drops(tree) {
        let new = Fire::in_colour(hue(params), height(params)).at([0.0; 3], params.seed);
        tree.kind = new.kind;
        tree.children.extend(new.children);
        renewed += 1;
    }
    renewed + renew_inside(tree)
}

fn renew_inside(tree: &mut Generator) -> usize {
    let fires = fires_among(&tree.children);
    let renewed = fires.len();
    let mut gone = Vec::new();
    for fire in fires {
        let first = fire[0];
        let new = today(&tree.children, &fire, &mut gone);
        relight_coals(&mut tree.children, &new);
        tree.children[first] = new;
        gone.extend(fire.into_iter().skip(1));
    }
    gone.sort_unstable();
    gone.dedup();
    for i in gone.into_iter().rev() {
        tree.children.remove(i);
    }
    renewed + tree.children.iter_mut().map(renew_inside).sum::<usize>()
}

fn is_old_play_flame(tree: &Generator) -> bool {
    let old = &PLAY.0;
    tree.kind == old.kind && tree.children == old.children
}

/// `node`'s settings, if it is an emitter that names no flame book.
fn emitter(node: &Generator) -> Option<&ParticleParams> {
    match &node.kind {
        GeneratorKind::ParticleSystem(params) if params.fire.is_none() => Some(params),
        _ => None,
    }
}

/// An emitter of flame drops.
fn drops(node: &Generator) -> Option<&ParticleParams> {
    emitter(node).filter(|p| matches!(p.procedural_texture, SovereignTextureConfig::Flame(_)))
}

/// The colour of a seeded world's solid flame, if `node` is one.
fn cone(node: &Generator) -> Option<[f32; 3]> {
    let GeneratorKind::Cone {
        resolution: CONE_SIDES,
        common,
        ..
    } = &node.kind
    else {
        return None;
    };
    let m = &common.material;
    let near = |a: f32, b: f32| (a - b).abs() < 1e-3;
    let all = (0..3).all(|i| near(m.emission_color.0[i], m.base_color.0[i]));
    let glows = CONES.iter().any(|own| near(m.emission_strength.0, *own));
    (all && glows && !common.solid).then_some(m.emission_color.0)
}

/// Whether `node` is a solid flame.
fn is_tongue(node: &Generator) -> bool {
    if cone(node).is_some() {
        return true;
    }
    node.kind.material().is_some_and(|m| {
        TONGUES.iter().any(|(color, strength)| {
            (m.emission_strength.0 - strength).abs() < 1e-3
                && (0..3).all(|i| (m.emission_color.0[i] - color[i]).abs() < 1e-3)
        })
    })
}

/// How high a stream of flame drops reads (m): between the size of a drop,
/// which it cannot be lower than, and how far one flies before it is out.
fn height(params: &ParticleParams) -> f32 {
    let flies = 0.77 * params.speed_max.0 * params.lifetime_max.0;
    0.5 * (4.0 * params.start_size.0 + flies)
}

/// Where a part of a fire stands in its parent's frame: its foot, and how
/// high it is.
struct Part {
    foot: Vec3,
    high: f32,
    solid: bool,
}

fn part(node: &Generator) -> Option<Part> {
    // What an owner hung on a flame is not ours to move.
    if !node.children.is_empty() {
        return None;
    }
    if let Some(params) = drops(node) {
        let t = &node.transform;
        return Some(Part {
            foot: Vec3::from(t.translation.0),
            high: height(params) * t.scale.0[1].abs(),
            solid: false,
        });
    }
    if !is_tongue(node) {
        return None;
    }
    let bounds = measure::tree_bounds(node)?;
    let middle = bounds.center();
    Some(Part {
        foot: Vec3::new(middle.x, bounds.min.y, middle.z),
        high: bounds.size().y,
        solid: true,
    })
}

/// The old fires among `children`: the places of the parts of each.
fn fires_among(children: &[Generator]) -> Vec<Vec<usize>> {
    let mut fires: Vec<Vec<(usize, Part)>> = Vec::new();
    for (i, node) in children.iter().enumerate() {
        let Some(part) = part(node) else { continue };
        let beside = |other: &Part| {
            let high = part.high.max(other.high);
            let apart = (part.foot - other.foot).abs();
            apart.x.hypot(apart.z) < (high * APART).max(APART_LEAST) && apart.y < high
        };
        match fires
            .iter_mut()
            .find(|fire| fire.iter().any(|(_, other)| beside(other)))
        {
            Some(fire) => fire.push((i, part)),
            None => fires.push(vec![(i, part)]),
        }
    }
    fires
        .into_iter()
        .map(|fire| fire.into_iter().map(|(i, _)| i).collect())
        .collect()
}

/// What burns in the colour of `params`: the texture's as its drops tinted it.
fn hue(params: &ParticleParams) -> [f32; 3] {
    let tint = params.start_color.0;
    let own = match &params.procedural_texture {
        SovereignTextureConfig::Flame(flame) => flame.color_mid.0,
        _ => [1.0; 3],
    };
    let seen: [f32; 3] = std::array::from_fn(|i| (own[i] * tint[i]).max(0.0));
    let most = seen.iter().copied().fold(0.0, f32::max);
    if most > 0.0 {
        seen.map(|c| c / most)
    } else {
        FIRELIGHT
    }
}

/// Today's fire for the one whose parts are `fire` of `children`. The sparks
/// and the smoke that stood in it are added to `gone`.
fn today(children: &[Generator], fire: &[usize], gone: &mut Vec<usize>) -> Generator {
    let parts: Vec<Part> = fire.iter().filter_map(|&i| part(&children[i])).collect();
    let foot = parts.iter().map(|p| p.foot.y).fold(f32::MAX, f32::min);
    let top = parts
        .iter()
        .map(|p| p.foot.y + p.high)
        .fold(f32::MIN, f32::max);
    let solid = parts.iter().any(|p| p.solid);
    // The tallest part stands in the middle: a solid flame's lesser tongues
    // lean off to its sides.
    let middle = parts
        .iter()
        .max_by(|a, b| a.high.total_cmp(&b.high))
        .map_or(Vec3::ZERO, |p| p.foot);
    let high = (top - foot) * if solid { OVER_SOLID } else { 1.0 };

    let near = |node: &Generator| {
        let at = Vec3::from(node.transform.translation.0) - Vec3::new(middle.x, foot, middle.z);
        node.children.is_empty()
            && at.x.hypot(at.z) < (high * APART).max(APART_LEAST)
            && (-0.3 * high..1.6 * high).contains(&at.y)
    };
    let mut smoke: Option<f32> = None;
    let mut with: Vec<usize> = fire.to_vec();
    for (i, node) in children.iter().enumerate() {
        let Some(params) = emitter(node).filter(|_| near(node)) else {
            continue;
        };
        match (&params.procedural_texture, &params.blend_mode) {
            (SovereignTextureConfig::Spark(_), ParticleBlendMode::Additive) => {}
            (SovereignTextureConfig::Puff(_), ParticleBlendMode::Alpha) => {
                let thick = params.start_color.0[3];
                smoke = Some(smoke.unwrap_or(0.0).max(thick));
            }
            _ => continue,
        }
        with.push(i);
        gone.push(i);
    }

    let look = fire.iter().find_map(|&i| drops(&children[i]));
    let own = look
        .map(hue)
        .or_else(|| fire.iter().find_map(|&i| cone(&children[i])));
    let mut new = Fire::in_colour(own.unwrap_or(FIRELIGHT), high);
    if let Some(thick) = smoke {
        // Its puffs were fewer and stood apart, so each was thicker.
        new = new.smoky((thick * 0.55).clamp(0.12, 0.5));
    }
    // An emitter stood a hand over its coals, a solid flame in them.
    let sunk = if solid { 0.0 } else { 0.04 * high };
    let seed = look.map_or_else(
        || u64::from(middle.x.to_bits()) << 32 | u64::from(middle.z.to_bits()),
        |params| params.seed,
    );
    let mut new = new.at([middle.x, foot - sunk, middle.z], seed);
    for &i in &with {
        let node = &children[i];
        if new.light.is_none()
            && let Some(light) = &node.light
        {
            new.light = Some(LightSource {
                offset: Fp3([0.0, high * 0.35, 0.0]),
                color: warm(light),
                ..light.clone()
            });
        }
        if matches!(new.audio, SovereignAudioConfig::None) {
            new.audio = node.audio.clone();
        }
    }
    new
}

/// `light`'s colour, a wood fire's as the fire over the coals throws it.
fn warm(light: &LightSource) -> Fp3 {
    if !matches!(light.flicker, Some(LightFlicker::Flicker { .. })) {
        return light.color;
    }
    // A fire's light is broad, a small flame's is a point.
    let burning = if light.size.0 > 0.1 {
        FIRELIGHT
    } else {
        FLAMELIGHT
    };
    Fp3(firelight(light.color.0, burning))
}

/// Give the coals that light the ground under `fire` its colour: the light of
/// a brazier hangs on its coals, not on its flames.
fn relight_coals(children: &mut [Generator], fire: &Generator) {
    let at = Vec3::from(fire.transform.translation.0);
    for node in children {
        let off = Vec3::from(node.transform.translation.0) - at;
        if off.length() < 0.8
            && let Some(light) = &mut node.light
        {
            light.color = warm(light);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ENTRIES;
    use crate::items::util::{assemble, boss, glow, limb};
    use crate::making::Emitter;
    use crate::making::light::{Lamp, lit};
    use crate::pds::{
        EmitterShape, Fp, Fp4, SovereignFlameConfig, SovereignPuffConfig, SovereignSparkConfig,
    };

    /// An emitter as the kits had them, `size` of drop.
    fn old(sprite: SovereignTextureConfig, at: [f32; 3], blend: ParticleBlendMode) -> Generator {
        Emitter {
            shape: EmitterShape::Cone {
                half_angle: Fp(0.3),
                height: Fp(0.25),
            },
            rate: 18.0,
            burst: 0,
            max: 80,
            life: (0.5, 1.2),
            speed: (0.6, 1.4),
            gravity: -0.1,
            accel: [0.0, 0.3, 0.0],
            drag: 0.3,
            size: (0.32, 0.0),
            start_color: [1.0, 0.72, 0.24, 0.6],
            end_color: [0.8, 0.2, 0.05, 0.0],
            blend,
            sprite,
        }
        .at(at, 7)
    }

    fn flame_drops(at: [f32; 3]) -> Generator {
        old(
            SovereignTextureConfig::Flame(SovereignFlameConfig::default()),
            at,
            ParticleBlendMode::Additive,
        )
    }

    fn coals(at: [f32; 3], lamp: Lamp) -> Generator {
        lit(
            boss([0.2, 0.1, 0.2], [6, 10], at, glow([1.0, 0.28, 0.03], 3.0)),
            lamp,
        )
    }

    fn look(node: &Generator) -> &crate::pds::FireLook {
        match &node.kind {
            GeneratorKind::ParticleSystem(params) => params.fire.as_deref().expect("a look"),
            other => panic!("{other:?}"),
        }
    }

    /// A brazier's drops, sparks and smoke become one fire at its size, its
    /// coals light the ground orange, and what is no part of it stays.
    #[test]
    fn a_brazier_of_drops_becomes_one_fire() {
        let far = old(
            SovereignTextureConfig::Puff(SovereignPuffConfig::default()),
            [4.0, 3.0, 0.0],
            ParticleBlendMode::Alpha,
        );
        let mut red = coals([0.0, 1.5, 0.0], Lamp::Fire { over: 1.5 });
        red.light.as_mut().expect("lit").color = Fp3([1.0, 0.28, 0.03]);
        let mut tree = assemble(vec![
            boss([0.4; 3], [6, 10], [0.0, 1.0, 0.0], glow([0.0; 3], 0.0)),
            red,
            flame_drops([0.0, 1.6, 0.0]),
            old(
                SovereignTextureConfig::Spark(SovereignSparkConfig::default()),
                [0.0, 1.7, 0.0],
                ParticleBlendMode::Additive,
            ),
            old(
                SovereignTextureConfig::Puff(SovereignPuffConfig::default()),
                [0.0, 2.6, 0.0],
                ParticleBlendMode::Alpha,
            ),
            far.clone(),
        ]);
        let stood = tree.children[1].transform.translation.0;
        assert_eq!(old_fires(&tree), 1);
        assert_eq!(renew(&mut tree), 1);
        assert_eq!(tree.children.len(), 3, "coals, fire, the far smoke");
        assert_eq!(
            tree.children[0].light.as_ref().expect("lit").color.0,
            FIRELIGHT
        );
        let fire = &tree.children[1];
        assert_eq!(look(fire).book, crate::pds::FireBookName::Tongues);
        let high = look(fire).size.0[1];
        assert!((1.1..1.5).contains(&high), "{high}");
        let foot = fire.transform.translation.0;
        assert!((foot[1] - stood[1]).abs() < 0.2, "{foot:?} {stood:?}");
        assert!(matches!(&tree.children[2].kind, k if *k == far.kind));
        assert_eq!(old_fires(&tree), 0);
        let once = tree.clone();
        assert_eq!(renew(&mut tree), 0);
        assert_eq!(tree, once, "renewed twice is renewed once");
    }

    /// Three solid tongues with a light and a voice become one node with both.
    #[test]
    fn solid_tongues_become_one_fire_with_their_light() {
        let tongue = |x: f32, high: f32, color: [f32; 3], strength: f32| {
            limb(
                &[
                    [x, 2.0, 0.0, 0.08],
                    [x * 1.4, 2.0 + high * 0.3, 0.0, 0.10],
                    [x, 2.0 + high, 0.0, 0.01],
                ],
                [8, 4],
                glow(color, strength),
            )
        };
        let mut core = lit(
            tongue(0.0, 0.9, [1.0, 0.42, 0.06], 3.4),
            Lamp::Fire { over: 2.0 },
        );
        let reach = core.light.as_ref().expect("lit").range;
        core.light.as_mut().expect("lit").color = Fp3([1.0, 0.42, 0.06]);
        let mut tree = assemble(vec![
            boss([0.4; 3], [6, 10], [0.0, 1.5, 0.0], glow([0.0; 3], 0.0)),
            core,
            tongue(0.12, 0.6, [1.0, 0.20, 0.02], 2.6),
            tongue(-0.12, 0.7, [1.0, 0.24, 0.02], 2.6),
        ]);
        assert_eq!(renew(&mut tree), 1);
        assert_eq!(tree.children.len(), 1);
        let light = tree.children[0].light.as_ref().expect("still lit");
        assert_eq!(light.color.0, FIRELIGHT);
        assert_eq!(light.range, reach);
        let high = look(&tree.children[0]).size.0[1];
        assert!((1.0..1.5).contains(&high), "{high}");
    }

    /// A camp fire and a green bowl of a seeded world, as both were (#2171): each
    /// becomes one fire in its own colour with the light it had.
    #[test]
    fn a_seeded_worlds_cones_become_fires_of_their_colour() {
        let cone = |radius: f32, high: f32, at: [f32; 3], hue: [f32; 3], strength: f32| {
            let material = crate::pds::SovereignMaterialSettings {
                base_color: Fp3(hue),
                emission_color: Fp3(hue),
                emission_strength: Fp(strength),
                roughness: Fp(0.4),
                ..Default::default()
            };
            let kind = GeneratorKind::Cone {
                radius: Fp(radius),
                height: Fp(high),
                resolution: 7,
                common: crate::pds::PrimCommon {
                    solid: false,
                    material,
                    ..Default::default()
                },
            };
            crate::making::prim(kind, at, crate::making::id_quat())
        };
        let wood = [1.0, 0.45, 0.1];
        let fire = lit(
            cone(0.26, 0.75, [0.0, 0.5, 0.0], wood, 3.0),
            Lamp::Fire { over: 1.4 },
        );
        let green = [0.3, 1.0, 0.45];
        let bowl = lit(
            cone(0.42, 1.5, [9.0, 2.05, 0.0], green, 3.2),
            Lamp::Fire { over: 2.0 },
        );
        let mut tree = assemble(vec![
            boss([0.4; 3], [6, 10], [4.0, 1.5, 0.0], glow([0.0; 3], 0.0)),
            fire,
            bowl,
            cone(0.24, 0.9, [9.28, 1.72, 0.1], green, 2.4),
            cone(0.2, 0.75, [8.75, 1.66, -0.12], green, 2.4),
        ]);
        assert_eq!(renew(&mut tree), 2);
        assert_eq!(old_fires(&tree), 0);
        let of = |body: [f32; 3]| {
            tree.children.iter().find(|node| {
                matches!(&node.kind, GeneratorKind::ParticleSystem(p)
                    if p.fire.as_ref().is_some_and(|look| look.body.0 == body))
            })
        };
        let green = of(green).expect("it burns green still");
        let wood = of(crate::pds::FireLook::default().body.0).expect("a wood fire");
        assert!(green.light.is_some() && wood.light.is_some());
    }

    /// Two torches beside a door stay two, and a flame its owner made blue
    /// stays blue.
    #[test]
    fn fires_apart_stay_apart_and_keep_their_colour() {
        let mut blue = flame_drops([2.0, 1.0, 0.0]);
        if let GeneratorKind::ParticleSystem(params) = &mut blue.kind {
            params.start_color = Fp4([1.0; 4]);
            if let SovereignTextureConfig::Flame(flame) = &mut params.procedural_texture {
                flame.color_mid = Fp3([0.1, 0.4, 1.0]);
            }
        }
        let mut tree = assemble(vec![
            boss([0.4; 3], [6, 10], [0.0; 3], glow([0.0; 3], 0.0)),
            flame_drops([-2.0, 1.0, 0.0]),
            blue,
        ]);
        assert_eq!(renew(&mut tree), 2);
        let body = look(&tree.children[1]).body.0;
        assert!(body[2] > 0.9 && body[0] < 0.2, "{body:?}");
        assert!(look(&tree.children[0]).body.0[0] > 0.9);
    }

    /// The play pieces' Flame is exchanged whole and keeps where it stood.
    #[test]
    fn the_solid_flame_of_a_game_is_renewed_where_it_stands() {
        let mut tree = play::flame::solid_tree();
        tree.transform.scale = Fp3([2.0; 3]);
        assert_eq!(old_fires(&tree), 1);
        assert_eq!(renew(&mut tree), 1);
        assert_eq!(tree.transform.scale, Fp3([2.0; 3]));
        assert_eq!(tree.children, play::flame::tree().children);
        assert_eq!(old_fires(&tree), 0);
    }

    /// **Everything the Catalogue places burns as fires do today**: no theme
    /// kept a flame of its own.
    #[test]
    fn no_catalogue_item_holds_an_old_fire() {
        for entry in ENTRIES {
            let tree = entry.build("did:plc:fire");
            assert_eq!(old_fires(&tree), 0, "{}", entry.slug());
        }
    }
}
