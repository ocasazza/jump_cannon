struct SimParams {
    dt: f32,
    repulsion_force: f32,
    spring_force: f32,
    damping: f32,
    max_speed: f32,
    node_count: u32,
}

struct EdgeData {
    src: u32,
    dst: u32,
    weight: f32,
}

@group(0) @binding(0) var<storage, read_write> positions: array<vec3<f32>>;
@group(0) @binding(1) var<storage, read_write> velocities: array<vec3<f32>>;
@group(0) @binding(2) var<storage, read> edges: array<EdgeData>;
@group(0) @binding(3) var<uniform> params: SimParams;

@compute @workgroup_size(64)
fn compute_forces(@builtin(global_invocation_id) global_id: vec3<u32>) {
    let index = global_id.x;
    if (index >= params.node_count) {
        return;
    }

    let pos = positions[index];
    var force = vec3<f32>(0.0);

    // Repulsion forces from all other nodes
    for (var i = 0u; i < params.node_count; i++) {
        if (i == index) { continue; }

        let diff = pos - positions[i];
        let dist_sq = dot(diff, diff);
        let dist = sqrt(max(dist_sq, 0.01));

        force += normalize(diff) * params.repulsion_force / dist_sq;
    }

    // Spring forces from connected edges
    for (var i = 0u; i < arrayLength(&edges); i++) {
        let edge = edges[i];
        var other_idx: u32;

        if (edge.src == index) {
            other_idx = edge.dst;
        } else if (edge.dst == index) {
            other_idx = edge.src;
        } else {
            continue;
        }

        let diff = positions[other_idx] - pos;
        let dist = length(diff);
        let spring_length = 50.0; // Ideal spring length

        force += normalize(diff) * params.spring_force * (dist - spring_length) * edge.weight;
    }

    // Update velocity with damping
    velocities[index] = velocities[index] * params.damping + force * params.dt;

    // Clamp velocity
    let speed = length(velocities[index]);
    if (speed > params.max_speed) {
        velocities[index] = velocities[index] * (params.max_speed / speed);
    }
}

@compute @workgroup_size(64)
fn integrate(@builtin(global_invocation_id) global_id: vec3<u32>) {
    let index = global_id.x;
    if (index >= params.node_count) {
        return;
    }

    positions[index] += velocities[index] * params.dt;
}
