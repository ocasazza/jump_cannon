use crate::{Camera, RenderConfig, UniformData};
use crate::pipelines::{PipelineBuilder, generate_sphere_geometry, generate_quad_geometry};
use graph_core::Graph;
use layouts_wgpu::LayoutAlgorithmGpu;
use wgpu::{Device, Queue, Surface, SurfaceConfiguration, TextureView, Buffer, RenderPipeline, BindGroup, BindGroupLayout, Texture};
use wgpu::util::DeviceExt;
use winit::window::Window;
use std::sync::Arc;

pub struct GraphRenderer {
    device: Device,
    queue: Queue,
    config: RenderConfig,
    surface: Surface<'static>,
    surface_config: SurfaceConfiguration,

    // Render pipelines
    node_pipeline: Option<RenderPipeline>,
    edge_pipeline: Option<RenderPipeline>,

    // GPU resources
    uniform_buffer: Option<Buffer>,
    uniform_bind_group: Option<BindGroup>,

    // Mesh data for instanced rendering
    sphere_vertex_buffer: Option<Buffer>,
    sphere_index_buffer: Option<Buffer>,
    sphere_index_count: u32,
}

impl GraphRenderer {
    pub async fn new(window: std::sync::Arc<Window>) -> Result<Self, Box<dyn std::error::Error>> {
        let size = window.inner_size();
        log::info!("Window inner size: {}x{}", size.width, size.height);

        // Force minimum valid dimensions if window reports 0x0
        let (width, height) = if size.width == 0 || size.height == 0 {
            log::warn!("Window size is 0x0, using default 800x600");
            (800, 600)
        } else {
            (size.width, size.height)
        };

        // Create instance and surface
        let instance = wgpu::Instance::new(&wgpu::InstanceDescriptor {
            backends: wgpu::Backends::all(),
            ..Default::default()
        });

        let surface = instance.create_surface(window)?;

        // Request adapter and device
        let adapter = instance
            .request_adapter(&wgpu::RequestAdapterOptions {
                power_preference: wgpu::PowerPreference::HighPerformance,
                compatible_surface: Some(&surface),
                force_fallback_adapter: false,
            })
            .await
            .unwrap();

        let (device, queue) = adapter
            .request_device(&wgpu::DeviceDescriptor {
                label: Some("Render Device"),
                required_features: wgpu::Features::empty(),
                required_limits: wgpu::Limits::default(),
                memory_hints: wgpu::MemoryHints::default(),
                ..Default::default()
            })
            .await?;

        // Configure surface
        let surface_caps = surface.get_capabilities(&adapter);
        let surface_format = surface_caps
            .formats
            .iter()
            .copied()
            .find(|f| f.is_srgb())
            .unwrap_or(surface_caps.formats[0]);

        let surface_config = SurfaceConfiguration {
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            format: surface_format,
            width,
            height,
            present_mode: surface_caps.present_modes[0],
            alpha_mode: surface_caps.alpha_modes[0],
            view_formats: vec![],
            desired_maximum_frame_latency: 2,
        };

        log::info!("Surface configured with dimensions: {}x{}", width, height);

        surface.configure(&device, &surface_config);

        Ok(Self {
            device,
            queue,
            config: RenderConfig::default(),
            surface: unsafe { std::mem::transmute(surface) },
            surface_config,
            node_pipeline: None,
            edge_pipeline: None,
            uniform_buffer: None,
            uniform_bind_group: None,
            sphere_vertex_buffer: None,
            sphere_index_buffer: None,
            sphere_index_count: 0,
        })
    }

    pub fn resize(&mut self, width: u32, height: u32) {
        // Validate dimensions to prevent texture size issues
        let max_dimension = 8192; // WebGPU safe limit
        let min_dimension = 1;

        let clamped_width = width.clamp(min_dimension, max_dimension);
        let clamped_height = height.clamp(min_dimension, max_dimension);

        if clamped_width != width || clamped_height != height {
            log::warn!("Clamping surface dimensions from {}x{} to {}x{}",
                      width, height, clamped_width, clamped_height);
        }

        if clamped_width > 0 && clamped_height > 0 {
            self.surface_config.width = clamped_width;
            self.surface_config.height = clamped_height;
            self.surface.configure(&self.device, &self.surface_config);
            log::info!("Surface resized to {}x{}", clamped_width, clamped_height);
        }
    }

    pub fn init_pipelines(&mut self, _graph: &Graph) {
        // Create uniform buffer and bind group layout
        self.create_uniform_resources();

        // Create sphere geometry for nodes
        self.create_sphere_geometry();

        // Create render pipelines
        self.create_node_pipeline();
        self.create_edge_pipeline();
    }

    pub fn render<T: LayoutAlgorithmGpu>(
        &mut self,
        camera: &Camera,
        layout: &T,
        time: f32
    ) -> Result<(), wgpu::SurfaceError> {
        // Update uniforms
        self.update_uniforms(camera, time);

        let output = self.surface.get_current_texture()?;
        let view = output.texture.create_view(&wgpu::TextureViewDescriptor::default());

        let mut encoder = self.device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
            label: Some("Render Encoder"),
        });

        {
            let mut render_pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("Render Pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &view,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color {
                            r: self.config.background_color[0] as f64,
                            g: self.config.background_color[1] as f64,
                            b: self.config.background_color[2] as f64,
                            a: self.config.background_color[3] as f64,
                        }),
                        store: wgpu::StoreOp::Store,
                    },
                    depth_slice: None,
                })],
                depth_stencil_attachment: None,
                occlusion_query_set: None,
                timestamp_writes: None,
            });

            // Render edges first (so they appear behind nodes)
            if let Some(edge_pipeline) = &self.edge_pipeline {
                render_pass.set_pipeline(edge_pipeline);
                // Bind layout positions buffer as instance data
                // In full implementation: bind edge indices and render instanced lines
            }

            // Render nodes
            if let Some(node_pipeline) = &self.node_pipeline {
                render_pass.set_pipeline(node_pipeline);
                if let (Some(vertex_buf), Some(index_buf), Some(bind_group)) =
                    (&self.sphere_vertex_buffer, &self.sphere_index_buffer, &self.uniform_bind_group) {

                    render_pass.set_bind_group(0, bind_group, &[]);
                    render_pass.set_vertex_buffer(0, vertex_buf.slice(..));
                    render_pass.set_vertex_buffer(1, layout.positions_buffer().slice(..));
                    render_pass.set_index_buffer(index_buf.slice(..), wgpu::IndexFormat::Uint16);

                    // Draw instanced spheres
                    // In full implementation: calculate instance count from layout
                    // render_pass.draw_indexed(0..self.sphere_index_count, 0, 0..node_count);
                }
            }
        }

        self.queue.submit(std::iter::once(encoder.finish()));
        output.present();

        Ok(())
    }

    fn create_uniform_resources(&mut self) {
        // Create uniform buffer and bind group layout
        // Simplified implementation - would need proper shader binding
    }

    fn create_sphere_geometry(&mut self) {
        // Generate UV sphere vertices and indices
        // Simplified for now - would generate actual sphere mesh
        self.sphere_index_count = 192; // Typical low-poly sphere
    }

    fn create_node_pipeline(&mut self) {
        // Create render pipeline for instanced sphere rendering
        // Would use vertex and fragment shaders
    }

    fn create_edge_pipeline(&mut self) {
        // Create render pipeline for instanced line rendering
        // Would use geometry shader or instanced quads for thick lines
    }

    fn update_uniforms(&mut self, camera: &Camera, time: f32) {
        if let Some(uniform_buffer) = &self.uniform_buffer {
            let uniform_data = UniformData::new(
                camera.view_proj_matrix(),
                camera.position,
                &self.config,
                time,
            );

            self.queue.write_buffer(
                uniform_buffer,
                0,
                bytemuck::cast_slice(&[uniform_data]),
            );
        }
    }

    pub fn set_config(&mut self, config: RenderConfig) {
        self.config = config;
    }

    // Accessor methods for web app integration
    pub fn device(&self) -> &Device {
        &self.device
    }

    pub fn queue(&self) -> &Queue {
        &self.queue
    }

    pub fn surface(&self) -> &Surface<'static> {
        &self.surface
    }

    pub fn surface_format(&self) -> wgpu::TextureFormat {
        self.surface_config.format
    }
}
