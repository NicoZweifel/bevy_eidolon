import bevy_pbr::render::mesh_view_bindings::view;

import package::render::bindings::{material, instance_uniforms};
import package::render::utils;
import package::render::io_types::{VertexOutput, Vertex};

@vertex
fn vertex(vertex: Vertex) -> VertexOutput {
    var out: VertexOutput;
    var scale = vertex.i_pos_scale.w;
    var translation = vertex.i_pos_scale.xyz;

    let batch = instance_uniforms[vertex.i_batch_id];
    let final_matrix = utils::calc_instance_world_matrix(
       vertex.i_pos_scale,
       vertex.i_rotation,
       batch.world_from_local
    );

    let world_position = final_matrix * vec4<f32>(vertex.position, 1.0);

    out.world_position = world_position;
    out.clip_position = view.clip_from_world * world_position;

    @if(VERTEX_NORMALS)
    out.world_normal = normalize((final_matrix * vec4<f32>(vertex.normal, 0.0)).xyz);
    @else
    out.world_normal = vec3<f32>(0.0, 1.0, 0.0);

    @if(VERTEX_TANGENTS) {
        out.world_tangent = vec4<f32>(
            normalize((final_matrix * vec4<f32>(vertex.tangent.xyz, 0.0)).xyz),
            vertex.tangent.w
        );
    } @else {
        out.world_tangent = vec4<f32>(1.0, 0.0, 0.0, 1.0);
    }

    @if(VERTEX_UVS_A)
    out.uv = vertex.uv;
    @else
    out.uv = vec2<f32>(0.0);

    @if(VISIBILITY_RANGE_DITHER)
    out.visibility_range_dither = utils::get_visibility_range_dither_level(
        batch.visibility_range,
        final_matrix[3]
    );

    out.i_batch_id = vertex.i_batch_id;

    return out;
}
