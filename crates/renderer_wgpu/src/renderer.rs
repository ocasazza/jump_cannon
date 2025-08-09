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
    uniform_bind_group_layout: Option<BindGroupLayout>,

    // Mesh data for instanced rendering
    sphere_vertex_buffer: Option<Buffer>,
    sphere_index_buffer: Option<Buffer>,
    sphere_index_count: u32,

    // Graph data
    node_count: u32,
    instance_buffer: Option<Buffer>,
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
            uniform_bind_group_layout: None,
            sphere_vertex_buffer: None,
            sphere_index_buffer: None,
            sphere_index_count: 0,
            node_count: 0,
            instance_buffer: None,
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

    pub fn init_pipelines(&mut self, graph: &Graph) {
        // Store node count for rendering
        self.node_count = graph.node_count() as u32;

        // Create uniform buffer and bind group layout
        self.create_uniform_resources();

        // Create sphere geometry for nodes
        self.create_sphere_geometry();

        // Create instance buffer for node rendering
        self.create_instance_buffer();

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
                if let (Some(vertex_buf), Some(index_buf), Some(instance_buf), Some(bind_group)) =
                    (&self.sphere_vertex_buffer, &self.sphere_index_buffer, &self.instance_buffer, &self.uniform_bind_group) {

                    render_pass.set_bind_group(0, bind_group, &[]);
                    render_pass.set_vertex_buffer(0, vertex_buf.slice(..));
                    render_pass.set_vertex_buffer(1, layout.positions_buffer().slice(..)); // GPU layout positions
                    render_pass.set_vertex_buffer(2, instance_buf.slice(..)); // Color/scale data
                    render_pass.set_index_buffer(index_buf.slice(..), wgpu::IndexFormat::Uint16);

                    // Draw instanced spheres for each node
                    if self.node_count > 0 {
                        render_pass.draw_indexed(0..self.sphere_index_count, 0, 0..self.node_count);
                        log::info!("Rendering {} nodes with {} indices using GPU layout positions", self.node_count, self.sphere_index_count);
                    }
                } else {
                    log::warn!("Missing rendering resources: vertex_buf={}, index_buf={}, instance_buf={}, bind_group={}",
                              self.sphere_vertex_buffer.is_some(),
                              self.sphere_index_buffer.is_some(),
                              self.instance_buffer.is_some(),
                              self.uniform_bind_group.is_some());
                }
            }
        }

        self.queue.submit(std::iter::once(encoder.finish()));
        output.present();

        Ok(())
    }

    fn create_uniform_resources(&mut self) {
        // Create uniform bind group layout
        let bind_group_layout = self.device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("Uniform Bind Group Layout"),
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::VERTEX | wgpu::ShaderStages::FRAGMENT,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            }],
        });

        // Create uniform buffer
        let uniform_buffer = self.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("Uniform Buffer"),
            size: std::mem::size_of::<UniformData>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });

        // Create bind group
        let uniform_bind_group = self.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("Uniform Bind Group"),
            layout: &bind_group_layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: uniform_buffer.as_entire_binding(),
            }],
        });

        self.uniform_buffer = Some(uniform_buffer);
        self.uniform_bind_group = Some(uniform_bind_group);

        // Store layout for pipeline creation
        self.uniform_bind_group_layout = Some(bind_group_layout);
    }

    fn create_sphere_geometry(&mut self) {
        let (vertices, indices) = generate_sphere_geometry(8); // Low-poly sphere
        self.sphere_index_count = indices.len() as u32;

        self.sphere_vertex_buffer = Some(self.device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("Sphere Vertex Buffer"),
            contents: bytemuck::cast_slice(&vertices),
            usage: wgpu::BufferUsages::VERTEX,
        }));

        self.sphere_index_buffer = Some(self.device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("Sphere Index Buffer"),
            contents: bytemuck::cast_slice(&indices),
            usage: wgpu::BufferUsages::INDEX,
        }));
    }

    fn create_instance_buffer(&mut self) {
        // Create instance buffer for node color/scale data (positions come from GPU layout)
        // Each instance: color (vec4) + scale (f32) = 5 floats per node
        let instance_data: Vec<[f32; 5]> = (0..self.node_count)
            .map(|i| {
                // Vary colors to make nodes more visible
                let hue = i as f32 / self.node_count as f32;
                let r = (hue * 2.0 * std::f32::consts::PI).sin() * 0.5 + 0.5;
                let g = ((hue + 0.33) * 2.0 * std::f32::consts::PI).sin() * 0.5 + 0.5;
                let b = ((hue + 0.66) * 2.0 * std::f32::consts::PI).sin() * 0.5 + 0.5;

                // color (4) + scale (1) = 5 floats total
                [r, g, b, 1.0, 5.0] // Bright colorful spheres with large scale 5.0
            })
            .collect();

        self.instance_buffer = Some(self.device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("Instance Buffer"),
            contents: bytemuck::cast_slice(&instance_data),
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
        }));

        log::info!("Created instance buffer with {} nodes", self.node_count);
    }

    fn create_node_pipeline(&mut self) {
        if let Some(bind_group_layout) = &self.uniform_bind_group_layout {
            let pipeline_builder = PipelineBuilder::new(self.device.clone());
            self.node_pipeline = Some(pipeline_builder.create_node_pipeline(
                bind_group_layout,
                self.surface_config.format,
            ));
        }
    }

    fn create_edge_pipeline(&mut self) {
        if let Some(bind_group_layout) = &self.uniform_bind_group_layout {
            let pipeline_builder = PipelineBuilder::new(self.device.clone());
            self.edge_pipeline = Some(pipeline_builder.create_edge_pipeline(
                bind_group_layout,
                self.surface_config.format,
            ));
        }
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
