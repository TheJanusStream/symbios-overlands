// A part whose level of detail fades (#2168), where its own material has no
// fragment that knows of it: `crate::fade` puts this one in its place, in the
// pipelines of the parts that fade and in no other.
//
// In the main pass it is Bevy's own `pbr.wesl` forward fragment, line for
// line, less the samples the other level takes (`fade_common.wesl`). In the
// camera's depth prepass it leaves out the same samples: a part that wrote
// its depth there and not its colour later would be a hole in the picture.
// And in the sun's shadow maps, so that the shadow changes as the thing does.
//
// The grass and the flowers (#2169, `FADES_BY_BLADE`) are drawn with it too: a
// tile of theirs is one part, and each blade in it comes and goes at a
// distance of its own. Their vertex shaders say how much of a blade there is
// in the alpha of its colour, which they have no other use for.

@if(PREPASS_PIPELINE)
import bevy_pbr::{
    prepass::io as prepass_io,
    render::pbr_prepass_functions::prepass_sample_color_and_alpha_discard,
};
@else
import bevy_pbr::{
    render::{
        pbr_types,
        pbr_functions::{alpha_discard, apply_pbr_lighting, main_pass_post_lighting_processing},
        pbr_fragment::pbr_input_from_standard_material,
        forward_io::VertexOutput,
    },
    decal::clustered::apply_decals,
};
import super::fade_common::{samples_drawn, samples_of};

// The samples the part takes. What is cut out of a card by its picture is
// left out first; a solid part's pass has no material to ask.
@if(PREPASS_PIPELINE)
fn stands(in: prepass_io::VertexOutput) -> u32 {
    let samples = samples_drawn(in.position.xy, in.instance_index);
    if samples == 0u {
        discard;
    }
    @if(MAY_DISCARD)
    prepass_sample_color_and_alpha_discard(in);
    return samples;
}

@if(PREPASS_PIPELINE && FADES_BY_SAMPLE)
@fragment
fn fragment(in: prepass_io::VertexOutput) -> @builtin(sample_mask) u32 {
    return stands(in);
}
// A device that cannot draw a shadow map's depth unclipped has it written.
@if(PREPASS_PIPELINE && UNCLIPPED_DEPTH_ORTHO_EMULATION)
@fragment
fn fragment(in: prepass_io::VertexOutput) -> @builtin(frag_depth) f32 {
    _ = stands(in);
    return in.unclipped_depth;
}
@if(PREPASS_PIPELINE && !FADES_BY_SAMPLE && !UNCLIPPED_DEPTH_ORTHO_EMULATION)
@fragment
fn fragment(in: prepass_io::VertexOutput) {
    _ = stands(in);
}

@if(!PREPASS_PIPELINE)
struct Drawn {
    @location(0) color: vec4<f32>,
    @if(FADES_BY_SAMPLE)
    @builtin(sample_mask) samples: u32,
}

@if(!PREPASS_PIPELINE)
@fragment
fn fragment(vertex_output: VertexOutput, @builtin(front_facing) is_front: bool) -> Drawn {
    var in = vertex_output;
    @if(FADES_BY_BLADE && VERTEX_COLORS)
    let samples = samples_of(in.position.xy, in.color.a);
    @if(FADES_BY_BLADE && VERTEX_COLORS) {
        in.color.a = 1.0;
    }
    @if(!(FADES_BY_BLADE && VERTEX_COLORS))
    let samples = samples_drawn(in.position.xy, in.instance_index);
    if samples == 0u {
        discard;
    }
    var pbr_input = pbr_input_from_standard_material(in, is_front);
    pbr_input.material.base_color = alpha_discard(
        pbr_input.material.flags,
        pbr_input.material.alpha_cutoff,
        pbr_input.material.base_color
    );
    apply_decals(&pbr_input);

    var out: Drawn;
    if (pbr_input.material.flags & pbr_types::STANDARD_MATERIAL_FLAGS_UNLIT_BIT) == 0u {
        out.color = apply_pbr_lighting(pbr_input);
    } else {
        out.color = pbr_input.material.base_color;
    }
    out.color = main_pass_post_lighting_processing(pbr_input, out.color);
    @if(FADES_BY_SAMPLE) {
        out.samples = samples;
    }
    return out;
}
