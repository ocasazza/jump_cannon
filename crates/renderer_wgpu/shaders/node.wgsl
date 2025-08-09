struct VertexInput {
    @location(0) position: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) uv: vec2<f32>,
}

struct InstanceInput {
    @location(3) world_position: vec3<f32>,
    @location(4) color: vec4<f32>,
    @location(5) scale: f32,
}

struct VertexOutput {
    @builtin(position) clip_position: vec4<f32>,
    @location(0) world_pos: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) color: vec4<f32>,
    @location(3) uv: vec2<f32>,
}

struct Uniforms {
    view_proj: mat4x4<f32>,
    camera_pos: vec3<f32>,
    node_size: f32,
    edge_width: f32,
    time: f32,
}

@group(0) @binding(0) var<uniform> uniforms: Uniforms;

@vertex
fn vs_main(vertex: VertexInput, instance: InstanceInput) -> VertexOutput {
    var out: VertexOutput;

    // Use GPU layout positions with scaling that ensures visibility
    // Normalize the layout positions to a reasonable scale
    let layout_pos = instance.world_position * 0.5;  // Scale layout coordinates to fit camera view

    // Create visible sphere geometry
    let sphere_scale = 0.2;  // Fixed visible sphere size
    let scaled_pos = vertex.position * sphere_scale;
    let world_pos = scaled_pos + layout_pos;

    out.clip_position = uniforms.view_proj * vec4<f32>(world_pos, 1.0);
    out.world_pos = world_pos;
    out.normal = vertex.normal;
    out.color = instance.color;
    out.uv = vertex.uv;

    return out;
}

@fragment
fn fs_main(in: VertexOutput) -> @location(0) vec4<f32> {
    // Use instance colors to see if nodes are rendering
    return in.color;
}
