// Vertex shader
struct Particle {
    @location(0) position: vec2<f32>,
    @location(1) color: vec4<f32>,
    @location(2) size: f32,
};

struct VertexOutput {
    @builtin(position) position: vec4<f32>,
    @location(0) color: vec4<f32>,
    @location(1) quad_pos: vec2<f32>, // Position within the quad for circle rendering
};

struct Uniforms {
    view_projection: mat4x4<f32>,
    screen_dimensions: vec2<f32>,
};

@group(0) @binding(0)
var<uniform> uniforms: Uniforms;

@vertex
fn vs_main(
    @builtin(vertex_index) vertex_index: u32,
    @builtin(instance_index) instance_index: u32,
    @location(0) position: vec2<f32>,
    @location(1) color: vec4<f32>,
    @location(2) size: f32,
) -> VertexOutput {
    // Define a quad using 6 vertices (2 triangles)
    var quad_positions = array<vec2<f32>, 6>(
        vec2<f32>(-0.5, -0.5),
        vec2<f32>(0.5, -0.5),
        vec2<f32>(0.5, 0.5),
        vec2<f32>(-0.5, -0.5),
        vec2<f32>(0.5, 0.5),
        vec2<f32>(-0.5, 0.5)
    );
    
    // Calculate position for this vertex of the quad
    let quad_pos = quad_positions[vertex_index];
    
    // Scale the quad by particle size and position it
    let world_pos = vec2<f32>(
        position.x + quad_pos.x * size,
        position.y + quad_pos.y * size
    );
    
    // Convert to clip space
    let clip_pos = vec2<f32>(
        world_pos.x / (uniforms.screen_dimensions.x * 0.5) - 1.0,
        -(world_pos.y / (uniforms.screen_dimensions.y * 0.5) - 1.0)
    );
    
    var output: VertexOutput;
    output.position = vec4<f32>(clip_pos, 0.0, 1.0);
    output.color = color;
    output.quad_pos = quad_pos; // For circle calculation in fragment shader
    
    return output;
}

// Fragment shader
@fragment
fn fs_main(in: VertexOutput) -> @location(0) vec4<f32> {
    // Calculate distance from center of quad
    let distance = length(in.quad_pos);
    
    // Discard pixels outside the circle
    if (distance > 0.5) {
        discard;
    }
    
    // Add a subtle lighting effect
    let light = 1.0 - distance * 0.5;
    
    // Return the color with lighting
    return vec4<f32>(in.color.rgb * light, in.color.a);
} 