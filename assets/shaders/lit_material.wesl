import bevy_pbr::render::mesh_view_bindings::view;

import bevy_pbr::render::pbr_types;
import bevy_pbr::render::pbr_functions;
import bevy_pbr::render::mesh_types::MESH_FLAGS_SHADOW_RECEIVER_BIT;

import bevy_eidolon::render::utils;
import bevy_eidolon::render::bindings::instance_uniforms;
import bevy_eidolon::render::io_types::{VertexOutput, Vertex};

struct CustomMaterialUniform {
    color: vec4<f32>,
};

@group(3) @binding(0) var<uniform> material: CustomMaterialUniform;
@group(3) @binding(1) var base_color_texture: texture_2d<f32>;
@group(3) @binding(2) var base_color_sampler: sampler;

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    let tex_color = textureSample(base_color_texture, base_color_sampler, in.uv);
    let batch = instance_uniforms[in.i_batch_id];
    let base_color = material.color * tex_color * batch.color;

    var pbr_input: pbr_types::PbrInput = pbr_types::pbr_input_new();

    pbr_input.material.base_color = base_color;
    pbr_input.material.perceptual_roughness = 0.5;
    pbr_input.material.metallic = 0.0;
    pbr_input.material.reflectance = vec3<f32>(0.5, 0.5, 0.5);

    pbr_input.material.emissive = vec4<f32>(0.0, 0.0, 0.0, 1.0);

    pbr_input.frag_coord = in.clip_position;
    pbr_input.world_position = in.world_position;

    pbr_input.flags = MESH_FLAGS_SHADOW_RECEIVER_BIT;
    pbr_input.is_orthographic = view.clip_from_view[3].w == 1.0;

    pbr_input.world_normal = pbr_functions::prepare_world_normal(
        in.world_normal,
        false,
        false
    );

    pbr_input.V = pbr_functions::calculate_view(
        in.world_position,
        pbr_input.is_orthographic
    );

    pbr_input.N = normalize(pbr_input.world_normal);

    var output_color = pbr_functions::apply_pbr_lighting(pbr_input);

    output_color = pbr_functions::main_pass_post_lighting_processing(
        pbr_input,
        output_color
    );

    return output_color;
}
