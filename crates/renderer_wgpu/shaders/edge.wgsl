struct VertexInput {
    @location(0) position: vec3<f32>,
    @location(1) uv: vec2<f32>,
}

struct InstanceInput {
    @location(2) start_pos: vec3<f32>,
    @location(3) end_pos: vec3<f32>,
    @location(4) color: vec4<f32>,
    @location(5) width: f32,
}

struct VertexOutput {
    @builtin(position) clip_position: vec4<f32>,
    @location(0) color: vec4<f32>,
    @location(1) uv: vec2<f32>,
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

    // Calculate edge direction and perpendicular for width
    let edge_dir = normalize(instance.end_pos - instance.start_pos);
    let view_dir = normalize(uniforms.camera_pos - instance.start_pos);
    let right = normalize(cross(edge_dir, view_dir));

    // Interpolate between start and end based on vertex position
    let t = vertex.position.x * 0.5 + 0.5; // Map [-1,1] to [0,1]
    let center_pos = mix(instance.start_pos, instance.end_pos, t);

    // Add width offset
    let width_offset = right * vertex.position.y * instance.width * uniforms.edge_width;
    let world_pos = center_pos + width_offset;

    out.clip_position = uniforms.view_proj * vec4<f32>(world_pos, 1.0);
    out.color = instance.color;
    out.uv = vertex.uv;

    return out;
}

@fragment
fn fs_main(in: VertexOutput) -> @location(0) vec4<f32> {
    // Simple fade at edges for antialiasing
    let fade = 1.0 - abs(in.uv.y * 2.0 - 1.0);
    return vec4<f32>(in.color.rgb, in.color.a * fade);
}
