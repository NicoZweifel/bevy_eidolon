import package::render::bindings::{material, instance_uniforms};
import package::render::io_types::VertexOutput;

@if(VISIBILITY_RANGE_DITHER)
import bevy_pbr::render::pbr_functions::visibility_range_dither;

@fragment
fn fragment(
    in: VertexOutput,
    @builtin(front_facing) is_front: bool,
) -> @location(0) vec4<f32> {

    @if(VISIBILITY_RANGE_DITHER)
    visibility_range_dither(in.clip_position, in.visibility_range_dither);

    let batch = instance_uniforms[in.i_batch_id];
    @if(MATERIAL_DEBUG)
    return material.debug_color;
    @else
    return batch.color;
}
