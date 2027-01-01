//! Levels of detail that fade into each other (#2168).
//!
//! A tree far off is drawn as a picture of itself
//! ([`crate::world_builder::far_tree`]) and ground cover past its distance
//! not at all ([`crate::world_builder::draw_distance`]), and both used to
//! change in one frame, at one distance: a wood flickered from one into the
//! other as one walked by. Now each changes over a stretch of distance, its
//! [`Fade`]: what goes gives up as much of every pixel as what comes takes.
//!
//! # Our own, and not Bevy's
//!
//! Bevy's [`VisibilityRange`] has margins for this. But the shader they
//! compile reads the distances from a table that Bevy lays out as one entry
//! on WebGL2 and reads as 64, and the first pipeline that holds it quits the
//! client (#1358, still so in Bevy 0.20.1). So the range keeps its margins,
//! for they say from where to where a part is drawn at all, and everything
//! past that is ours:
//!
//! * The distances travel on the part itself, in its [`MeshTag`]
//!   ([`Fade::tag`]), which every instance has room for on every target. So
//!   each tree may have distances of its own, and parts that differ in
//!   nothing else still go to the graphics card as one.
//! * [`specialize`], which every material that fades calls in its own, takes
//!   Bevy's shader def out of the pipelines of the parts that fade and puts
//!   ours in (`fade_common.wesl`). A part that does not fade keeps the
//!   pipeline it had, which never leaves out a pixel and so costs what it
//!   did.
//!
//! **A range with margins on a part of any other material is that crash
//! again.** [`wear`] is the one way to put one on, and gives a part that is
//! drawn with anything else an abrupt range.
//!
//! # Blades
//!
//! Each blade of grass and each flower comes and goes at a distance of its own
//! (`grass.wesl`, `flower.wesl`), a tile of them being one part. They used to
//! grow and shrink as they did, and were seen to grow out of the ground as one
//! walked (#2169). Now they stand as tall as they are and their vertices say
//! how much of them there is ([`specialize_blades`]).
//!
//! # What does not fade
//!
//! The shadow of a solid part: Bevy does not tell a shadow map's pipelines
//! which parts fade, and a fragment in all of them would cost every wall one.
//! A trunk's is whole until the trunk is gone, and the far tree's lies in it.
//! Leaves are cut out of their cards in the shadow maps as well, by a fragment
//! that is run anyway, so theirs fade ([`shades`]).

use bevy::asset::uuid_handle;
use bevy::camera::visibility::VisibilityRange;
use bevy::mesh::MeshTag;
use bevy::pbr::MeshPipelineKey;
use bevy::prelude::*;
use bevy::render::render_resource::{FragmentState, RenderPipelineDescriptor};
use bevy::shader::{Shader, ShaderDefVal};

use crate::weathered::WeatheredMaterial;
use crate::wind::VegetationWindMaterial;
use crate::world_builder::far_tree::FarTreeMaterial;

/// `faded.wesl`: for a part whose material has no fragment of its own that
/// fades, and for every part's depth prepass. Under a fixed handle, because a
/// material's `specialize` has no asset server to ask.
const FADED: Handle<Shader> = uuid_handle!("6c0a6f5e-6a0b-4b0e-9a55-2f1d1c2b7d68");

/// Where it is loaded from by a material that always draws with it.
pub(crate) const SHADER_PATH: &str = "shaders/faded.wesl";

/// Bevy's def for a range with margins.
const BEVYS: &str = "VISIBILITY_RANGE_DITHER";

// Where a fade lies in a part's `MeshTag`; `fade_common.wesl` has the same.
const OVER_SHIFT: u32 = 1;
const OVER_MASK: u32 = 0xfff;
const OVER_M: f32 = 0.25;
const START_SHIFT: u32 = 13;
const START_MASK: u32 = 0x7f;
const COMES: u32 = 0x10_0000;

/// Every bit of a tag a fade takes.
const BITS: u32 = (OVER_MASK << OVER_SHIFT) | (START_MASK << START_SHIFT) | COMES;
const _: () = assert!(BITS & crate::weathered::MOVES == 0);

/// The farthest a fade can be over (m).
pub(crate) const FARTHEST_M: f32 = OVER_MASK as f32 * OVER_M;

/// The far end of what comes and never goes again (m): past every camera's.
const NO_END_M: f32 = 1.0e6;

/// A change from one level of detail to the next, or to nothing, as one part
/// takes part in it. Made by [`Fade::goes`] and [`Fade::comes`], which hold
/// it to the steps a tag can say, so that the range, the tag and the shader
/// never differ.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) struct Fade {
    /// Where it is over, in [`OVER_M`].
    over: u32,
    /// Where it starts, as a share of that, in [`START_MASK`]ths.
    start: u32,
    /// Whether the part is the one that comes.
    comes: bool,
}

impl Fade {
    /// A part that is gone `over` metres from the camera, and starts to go
    /// `softness` of that distance before it.
    pub(crate) fn goes(over: f32, softness: f32) -> Self {
        let steps = START_MASK as f32;
        Self {
            over: ((over / OVER_M).round() as u32).clamp(1, OVER_MASK),
            start: ((1.0 - softness.clamp(0.0, 1.0)) * steps).round() as u32,
            comes: false,
        }
    }

    /// What takes the place of this one: it comes as this one goes.
    pub(crate) fn comes(self) -> Self {
        Self {
            comes: true,
            ..self
        }
    }

    /// Where it is over (m).
    pub(crate) fn over_m(self) -> f32 {
        self.over as f32 * OVER_M
    }

    /// Where it starts (m).
    pub(crate) fn start_m(self) -> f32 {
        self.over_m() * (self.start as f32 / START_MASK as f32)
    }

    /// Whether there is a stretch to it at all.
    fn is_soft(self) -> bool {
        self.start < START_MASK
    }

    /// Its bits of a part's [`MeshTag`]; none for a change at one distance,
    /// which the range does alone.
    fn tag(self) -> u32 {
        if !self.is_soft() {
            return 0;
        }
        self.over << OVER_SHIFT | self.start << START_SHIFT | if self.comes { COMES } else { 0 }
    }

    /// From where to where the part is drawn.
    fn range(self) -> VisibilityRange {
        let change = self.start_m()..self.over_m();
        let (start_margin, end_margin) = if self.comes {
            (change, NO_END_M..NO_END_M)
        } else {
            (0.0..0.0, change)
        };
        VisibilityRange {
            start_margin,
            end_margin,
            use_aabb: false,
        }
    }

    /// The range of a part drawn with a material that cannot fade: it is
    /// there, whole, until the change is over, or from then on.
    fn abrupt(self) -> VisibilityRange {
        if self.comes {
            VisibilityRange::abrupt(self.over_m(), NO_END_M)
        } else {
            VisibilityRange::abrupt(0.0, self.over_m())
        }
    }
}

/// Have `part` change as `fade` says, or be drawn at every distance. It
/// writes only what differs.
pub(crate) fn wear(part: &mut EntityWorldMut, fade: Option<Fade>) {
    let can = part.contains::<MeshMaterial3d<WeatheredMaterial>>()
        || part.contains::<MeshMaterial3d<VegetationWindMaterial>>()
        || part.contains::<MeshMaterial3d<FarTreeMaterial>>();
    let range = fade.map(|fade| if can { fade.range() } else { fade.abrupt() });
    match range {
        Some(range) if part.get::<VisibilityRange>() != Some(&range) => {
            part.insert(range);
        }
        None if part.contains::<VisibilityRange>() => {
            part.remove::<VisibilityRange>();
        }
        _ => {}
    }
    let bits = fade.filter(|_| can).map_or(0, Fade::tag);
    let now = part.get::<MeshTag>().map(|tag| tag.value);
    let wanted = now.unwrap_or(0) & !BITS | bits;
    if can && now.unwrap_or(0) != wanted {
        part.insert(MeshTag::new(wanted));
    }
}

/// Make `descriptor`, a pipeline for parts that fade, leave out the samples
/// the other level takes; any other pipeline stays as it is. For a material's
/// own `specialize`. `knows` is whether its main pass's fragment asks
/// `fade_common.wesl` itself; where it does not, [`FADED`] takes its place.
pub(crate) fn specialize(
    descriptor: &mut RenderPipelineDescriptor,
    key: MeshPipelineKey,
    knows: bool,
) {
    let ours = if let Some(ours) = take_over(descriptor, key) {
        ours
    } else if shades(descriptor, key) {
        vec!["FADES".into()]
    } else {
        return;
    };
    if !is_prepass(descriptor) {
        if let Some(fragment) = &mut descriptor.fragment {
            fragment.shader_defs.extend(ours);
            if !knows {
                fragment.shader = FADED;
            }
        }
        return;
    }
    // A pass that draws more than the depth has colours to write, which ours
    // does not know. No camera here has one.
    if descriptor
        .fragment
        .as_ref()
        .is_some_and(|fragment| !fragment.targets.is_empty())
    {
        return;
    }
    // A solid part has no fragment here at all, and would stand in the depth
    // with pixels it leaves out later.
    let mut shader_defs = descriptor.vertex.shader_defs.clone();
    shader_defs.extend(ours);
    descriptor.fragment = Some(FragmentState {
        shader: FADED,
        shader_defs,
        ..default()
    });
}

/// Whether `descriptor` draws into a depth and nothing else: the camera's
/// prepass and the shadow maps.
fn is_prepass(descriptor: &RenderPipelineDescriptor) -> bool {
    let defs = &descriptor.vertex.shader_defs;
    defs.contains(&"PREPASS_PIPELINE".into())
}

/// Whether `descriptor` draws the sun's shadows of parts that a fragment is
/// run for anyway. Those of them that fade it finds by their tags.
fn shades(descriptor: &RenderPipelineDescriptor, key: MeshPipelineKey) -> bool {
    key.contains(MeshPipelineKey::UNCLIPPED_DEPTH_ORTHO)
        && is_prepass(descriptor)
        && descriptor.fragment.is_some()
}

/// [`specialize`] for a material whose fragment asks `fade_common.wesl` in
/// every pass that has one.
pub(crate) fn specialize_knowing(descriptor: &mut RenderPipelineDescriptor, key: MeshPipelineKey) {
    if let Some(ours) = take_over(descriptor, key)
        && let Some(fragment) = &mut descriptor.fragment
    {
        fragment.shader_defs.extend(ours);
    }
}

/// For the grass and the flowers, every pipeline of which draws with
/// `faded.wesl`: how much of a blade there is comes from its own vertices.
pub(crate) fn specialize_blades(descriptor: &mut RenderPipelineDescriptor) {
    let by_sample = by_sample(descriptor);
    if let Some(fragment) = &mut descriptor.fragment {
        fragment.shader_defs.push("FADES_BY_BLADE".into());
        if by_sample {
            fragment.shader_defs.push("FADES_BY_SAMPLE".into());
        }
    }
}

/// Whether `descriptor` has samples to share out within a pixel. A pipeline
/// that makes their mask from the alpha takes no second one.
fn by_sample(descriptor: &RenderPipelineDescriptor) -> bool {
    let samples = &descriptor.multisample;
    samples.count == 4 && !samples.alpha_to_coverage_enabled
}

/// Take Bevy's def out of `descriptor`, and say which of ours go in; `None`
/// for a pipeline of parts that do not fade.
fn take_over(
    descriptor: &mut RenderPipelineDescriptor,
    key: MeshPipelineKey,
) -> Option<Vec<ShaderDefVal>> {
    if !key.contains(MeshPipelineKey::VISIBILITY_RANGE_DITHER) {
        return None;
    }
    let bevys: ShaderDefVal = BEVYS.into();
    descriptor.vertex.shader_defs.retain(|def| *def != bevys);
    if let Some(fragment) = &mut descriptor.fragment {
        fragment.shader_defs.retain(|def| *def != bevys);
    }
    let mut ours: Vec<ShaderDefVal> = vec!["FADES".into()];
    if by_sample(descriptor) {
        ours.push("FADES_BY_SAMPLE".into());
    }
    Some(ours)
}

/// Register [`FADED`], for whatever app draws parts that fade.
pub(crate) fn register(app: &mut App) {
    if let Some(mut shaders) = app.world_mut().get_resource_mut::<Assets<Shader>>() {
        // The handle is fixed, so there is always room for it.
        let _ = shaders.insert(
            FADED.id(),
            Shader::from_wesl(include_str!("../assets/shaders/faded.wesl"), SHADER_PATH),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::render::render_resource::ColorTargetState;

    const SHADER: &str = include_str!("../assets/shaders/fade_common.wesl");

    /// The tag's parts are written twice, in Rust and in WGSL.
    #[test]
    fn the_shader_reads_the_tag_as_it_is_written() {
        for line in [
            format!("const OVER_SHIFT: u32 = {OVER_SHIFT}u;"),
            format!("const OVER_MASK: u32 = {OVER_MASK:#x}u;"),
            format!("const OVER_M: f32 = {OVER_M};"),
            format!("const START_SHIFT: u32 = {START_SHIFT}u;"),
            format!("const START_MASK: u32 = {START_MASK:#x}u;"),
            format!("const COMES: u32 = {COMES:#x}u;"),
        ] {
            assert!(SHADER.contains(&line), "fade_common.wesl lacks `{line}`");
        }
    }

    /// What the shader draws by is what the cull goes by: a part the cull
    /// drops a metre early would be seen to go.
    #[test]
    fn the_range_and_the_tag_say_the_same() {
        for over in [0.3, 16.7, 50.0, 117.3, 400.0, 1_023.0, 5_000.0] {
            for softness in [0.0, 0.05, 0.35, 0.7, 1.0, 7.0] {
                let goes = Fade::goes(over, softness);
                assert!((goes.over_m() - over.min(FARTHEST_M)).abs() <= OVER_M);
                assert!(goes.start_m() <= goes.over_m());
                let comes = goes.comes();
                assert_eq!(goes.range().end_margin, comes.range().start_margin);
                assert!(!goes.range().use_aabb && !comes.range().use_aabb);
                if !goes.is_soft() {
                    assert!(goes.range().is_abrupt() && goes.tag() == 0);
                    continue;
                }
                let tag = goes.tag();
                assert_eq!(tag & !BITS, 0);
                let read = (tag >> OVER_SHIFT & OVER_MASK) as f32 * OVER_M;
                assert_eq!(read, goes.range().end_margin.end);
                let start = (tag >> START_SHIFT & START_MASK) as f32 / START_MASK as f32;
                assert_eq!(read * start, goes.range().end_margin.start);
                assert_eq!(comes.tag(), tag | COMES);
            }
        }
    }

    /// The samples of a pixel that the one that goes keeps and the one that
    /// comes takes: all of them, and none twice, the whole way.
    #[test]
    fn near_and_far_share_every_pixel_between_them() {
        for samples in [1.0f32, 4.0] {
            let all = (1u32 << samples as u32) - 1;
            for step in 0..=100 {
                let change = step as f32 / 100.0;
                let mut mean = 0.0;
                for speckle in 0..50 {
                    let speckle = speckle as f32 / 50.0;
                    let taken = (change * samples - speckle).ceil().clamp(0.0, samples) as u32;
                    let comes = (1u32 << taken) - 1;
                    let goes = all & !comes;
                    assert_eq!((goes | comes, goes & comes), (all, 0));
                    mean += taken as f32 / samples / 50.0;
                }
                assert!((mean - change).abs() < 0.03, "{mean} of {change}");
            }
        }
    }

    /// A range with margins goes only on a part whose material takes Bevy's
    /// shader out again: on any other it quits every WebGL2 client (#1358).
    #[test]
    fn only_a_part_that_can_fade_gets_margins() {
        let mut world = World::new();
        let fade = Some(Fade::goes(100.0, 0.35));
        let put = |world: &mut World, part: Entity, fade| {
            wear(&mut world.entity_mut(part), fade);
            let range = world.get::<VisibilityRange>(part).cloned();
            (range, world.get::<MeshTag>(part).map(|tag| tag.value))
        };
        let other = world
            .spawn(MeshMaterial3d::<StandardMaterial>(default()))
            .id();
        let (range, tag) = put(&mut world, other, fade);
        assert!(range == Some(VisibilityRange::abrupt(0.0, 100.0)));
        assert_eq!(tag, None);

        let wind = world
            .spawn(MeshMaterial3d::<VegetationWindMaterial>(default()))
            .id();
        let far = world
            .spawn(MeshMaterial3d::<FarTreeMaterial>(default()))
            .id();
        for part in [wind, far] {
            let (range, tag) = put(&mut world, part, fade);
            assert!(!range.expect("one").is_abrupt());
            assert_eq!(tag, fade.map(Fade::tag));
        }

        // A mark it carries already stays through all of it.
        let moves = world
            .spawn((
                MeshMaterial3d::<WeatheredMaterial>(default()),
                MeshTag::new(crate::weathered::MOVES),
            ))
            .id();
        let (_, tag) = put(&mut world, moves, fade);
        assert_eq!(tag, fade.map(|f| f.tag() | crate::weathered::MOVES));
        let (range, tag) = put(&mut world, moves, None);
        assert!(range.is_none());
        assert_eq!(tag, Some(crate::weathered::MOVES));
    }

    fn descriptor(prepass: bool, samples: u32, fragment: bool) -> RenderPipelineDescriptor {
        let mut defs: Vec<ShaderDefVal> = vec![BEVYS.into()];
        if prepass {
            defs.push("PREPASS_PIPELINE".into());
        }
        let mut descriptor = RenderPipelineDescriptor {
            fragment: fragment.then(|| FragmentState {
                shader_defs: defs.clone(),
                targets: (!prepass)
                    .then_some(None::<ColorTargetState>)
                    .into_iter()
                    .collect(),
                ..default()
            }),
            ..default()
        };
        descriptor.vertex.shader_defs = defs;
        descriptor.multisample.count = samples;
        descriptor
    }

    /// No pipeline of ours keeps Bevy's def, and a solid part leaves its
    /// pixels out of the depth prepass too, where Bevy gives it no fragment.
    #[test]
    fn bevy_s_own_fade_is_in_no_pipeline_of_ours() {
        let key = MeshPipelineKey::VISIBILITY_RANGE_DITHER;
        let has = |defs: &[ShaderDefVal], name: &'static str| defs.contains(&name.into());
        for (prepass, samples, fragment) in [
            (false, 1, true),
            (false, 4, true),
            (true, 4, true),
            (true, 4, false),
            (true, 1, false),
        ] {
            for knows in [true, false] {
                let mut it = descriptor(prepass, samples, fragment);
                specialize(&mut it, key, knows);
                assert!(!has(&it.vertex.shader_defs, BEVYS));
                let drawn = it.fragment.expect("it leaves pixels out");
                assert!(!has(&drawn.shader_defs, BEVYS));
                assert!(has(&drawn.shader_defs, "FADES"));
                assert_eq!(has(&drawn.shader_defs, "FADES_BY_SAMPLE"), samples == 4);
                assert_eq!(drawn.shader == FADED, prepass || !knows);
            }
            let mut it = descriptor(prepass, samples, fragment);
            specialize_knowing(&mut it, key);
            assert!(!has(&it.vertex.shader_defs, BEVYS));
            assert!(
                it.fragment
                    .is_none_or(|f| f.shader != FADED && !has(&f.shader_defs, BEVYS))
            );
        }
        // The sun's shadow of a card fades, a solid part's takes no fragment.
        let sun = MeshPipelineKey::UNCLIPPED_DEPTH_ORTHO;
        for card in [true, false] {
            let mut it = descriptor(true, 1, card);
            it.vertex.shader_defs.retain(|def| *def != BEVYS.into());
            specialize(&mut it, sun, true);
            assert_eq!(it.fragment.is_some_and(|f| f.shader == FADED), card);
        }
        // A part that does not fade keeps the pipeline it had.
        let mut it = descriptor(true, 4, false);
        specialize(&mut it, MeshPipelineKey::NONE, true);
        assert!(it.fragment.is_none());
    }
}
