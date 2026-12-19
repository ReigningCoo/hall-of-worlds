// Whole cells in radiance's scene (`radiance/areas.rs`): each vertex's colour
// as it is, alpha included: the sky's cells (alpha 0.25) and glowing cells.

import bevy_sprite_render::mesh2d::vertex_output::VertexOutput;

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    @if(VERTEX_COLORS) {
        return in.color;
    }
    return vec4<f32>(0.0);
}
