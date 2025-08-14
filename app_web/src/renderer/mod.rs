pub mod camera;
pub mod renderer;
pub mod pipelines;

pub use camera::Camera;
pub use renderer::GraphRenderer;

use glam::{Mat4, Vec3};

#[derive(Debug, Clone)]
pub struct RenderConfig {
    pub node_size: f32,
    pub edge_width: f32,
    pub node_color: [f32; 4],
    pub edge_color: [f32; 4],
    pub background_color: [f32; 4],
    pub enable_depth_test: bool,
    pub enable_msaa: bool,
}

impl Default for RenderConfig {
    fn default() -> Self {
        Self {
            node_size: 2.0,
            edge_width: 1.0,
            node_color: [0.4, 0.7, 1.0, 1.0],
            edge_color: [0.3, 0.3, 0.3, 1.0],
            background_color: [0.05, 0.05, 0.05, 1.0],
            enable_depth_test: true,
            enable_msaa: true,
        }
    }
}

#[repr(C)]
#[derive(Copy, Clone, bytemuck::Pod, bytemuck::Zeroable)]
pub struct UniformData {
    pub view_proj: [[f32; 4]; 4],
    pub camera_pos: [f32; 3],
    pub _padding: f32,
    pub node_size: f32,
    pub edge_width: f32,
    pub time: f32,
    pub _padding2: f32,
}

impl UniformData {
    pub fn new(view_proj: Mat4, camera_pos: Vec3, config: &RenderConfig, time: f32) -> Self {
        Self {
            view_proj: view_proj.to_cols_array_2d(),
            camera_pos: camera_pos.to_array(),
            _padding: 0.0,
            node_size: config.node_size,
            edge_width: config.edge_width,
            time,
            _padding2: 0.0,
        }
    }
}
