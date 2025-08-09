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

    // Scale and position the sphere vertex
    let scaled_pos = vertex.position * instance.scale * uniforms.node_size;
    let world_pos = scaled_pos + instance.world_position;

    out.clip_position = uniforms.view_proj * vec4<f32>(world_pos, 1.0);
    out.world_pos = world_pos;
    out.normal = vertex.normal;
    out.color = instance.color;
    out.uv = vertex.uv;

    return out;
}

@fragment
fn fs_main(in: VertexOutput) -> @location(0) vec4<f32> {
    // Simple phong-like lighting
    let light_dir = normalize(vec3<f32>(1.0, 1.0, 1.0));
    let view_dir = normalize(uniforms.camera_pos - in.world_pos);
    let normal = normalize(in.normal);

    let ambient = 0.2;
    let diffuse = max(0.0, dot(normal, light_dir)) * 0.6;
    let specular = pow(max(0.0, dot(reflect(-light_dir, normal), view_dir)), 32.0) * 0.2;

    let lighting = ambient + diffuse + specular;

    return vec4<f32>(in.color.rgb * lighting, in.color.a);
}
