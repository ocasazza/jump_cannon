use crate::traits::LayoutAlgorithmGpu;
use crate::{create_empty_storage_buffer, create_storage_buffer};
use bytemuck::{Pod, Zeroable};
use glam::Vec3;
use graph_core::{Graph, Viewport3D};
use wgpu::{BindGroup, BindGroupLayout, Buffer, ComputePipeline, Device, Queue};

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct SimParams {
    dt: f32,
    repulsion_force: f32,
    spring_force: f32,
    damping: f32,
    max_speed: f32,
    node_count: u32,
    _padding: [u32; 2],
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct EdgeData {
    src: u32,
    dst: u32,
    weight: f32,
    _padding: u32,
}

pub struct ForceDirectedGpu {
    positions_buffer: Option<Buffer>,
    velocities_buffer: Option<Buffer>,
    edges_buffer: Option<Buffer>,
    params_buffer: Option<Buffer>,
    force_pipeline: Option<ComputePipeline>,
    integrate_pipeline: Option<ComputePipeline>,
    bind_group: Option<BindGroup>,
    node_count: u32,
    params: SimParams,
}

impl Default for ForceDirectedGpu {
    fn default() -> Self {
        Self {
            positions_buffer: None,
            velocities_buffer: None,
            edges_buffer: None,
            params_buffer: None,
            force_pipeline: None,
            integrate_pipeline: None,
            bind_group: None,
            node_count: 0,
            params: SimParams {
                dt: 0.016,
                repulsion_force: 100.0,
                spring_force: 0.1,
                damping: 0.9,
                max_speed: 50.0,
                node_count: 0,
                _padding: [0; 2],
            },
        }
    }
}

impl LayoutAlgorithmGpu for ForceDirectedGpu {
    fn name(&self) -> &'static str {
        "Force Directed (GPU)"
    }

    fn init_gpu(&mut self, device: &Device, queue: &Queue, graph: &Graph, viewport: Viewport3D, node_count: u32) {
        self.node_count = node_count;
        self.params.node_count = node_count;

        // Create compute shader
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("Force Directed Shader"),
            source: wgpu::ShaderSource::Wgsl(include_str!("../shaders/force_directed.wgsl").into()),
        });

        // Initialize positions randomly within viewport
        let initial_positions: Vec<[f32; 3]> = (0..node_count)
            .map(|i| {
                let angle = (i as f32 / node_count as f32) * 2.0 * std::f32::consts::PI;
                let radius = viewport.radius * 0.5;
                let pos = viewport.center + Vec3::new(
                    angle.cos() * radius,
                    angle.sin() * radius,
                    0.0,
                );
                [pos.x, pos.y, pos.z]
            })
            .collect();

        // Create buffers
        self.positions_buffer = Some(create_storage_buffer(
            device,
            "Positions",
            &initial_positions,
            wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::VERTEX,
        ));

        let initial_velocities: Vec<[f32; 3]> = vec![[0.0, 0.0, 0.0]; node_count as usize];
        self.velocities_buffer = Some(create_storage_buffer(
            device,
            "Velocities",
            &initial_velocities,
            wgpu::BufferUsages::STORAGE,
        ));

        // Convert edges
        let edge_data: Vec<EdgeData> = graph.edges.iter().map(|e| EdgeData {
            src: e.a.0,
            dst: e.b.0,
            weight: e.weight,
            _padding: 0,
        }).collect();

        self.edges_buffer = Some(create_storage_buffer(
            device,
            "Edges",
            &edge_data,
            wgpu::BufferUsages::STORAGE,
        ));

        self.params_buffer = Some(create_storage_buffer(
            device,
            "Params",
            &[self.params],
            wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST,
        ));

        // Create pipelines and bind groups (simplified)
        // In a full implementation, these would use proper bind group layouts
        // and compute pipelines referencing the WGSL shaders
    }

    fn step_gpu(&mut self, _device: &Device, _queue: &Queue, dt: f32) -> bool {
        self.params.dt = dt;
        // In full implementation: dispatch compute shaders here
        true
    }

    fn positions_buffer(&self) -> &Buffer {
        self.positions_buffer.as_ref().expect("Not initialized")
    }

    fn velocities_buffer(&self) -> Option<&Buffer> {
        self.velocities_buffer.as_ref()
    }

    fn reset_gpu(&mut self, _queue: &Queue) {
        // Reinitialize buffers
    }

    fn parameters(&self) -> Vec<(&'static str, f32, f32, f32)> {
        vec![
            ("repulsion", self.params.repulsion_force, 1.0, 1000.0),
            ("spring", self.params.spring_force, 0.01, 1.0),
            ("damping", self.params.damping, 0.1, 1.0),
        ]
    }

    fn set_parameter(&mut self, name: &str, value: f32) -> bool {
        match name {
            "repulsion" => { self.params.repulsion_force = value; true }
            "spring" => { self.params.spring_force = value; true }
            "damping" => { self.params.damping = value; true }
            _ => false,
        }
    }
}
