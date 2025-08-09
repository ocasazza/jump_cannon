use wgpu::{
    BindGroupLayout, Device, RenderPipeline, VertexAttribute, VertexBufferLayout,
    VertexFormat, VertexStepMode,
};

pub struct PipelineBuilder {
    device: wgpu::Device,
}

impl PipelineBuilder {
    pub fn new(device: wgpu::Device) -> Self {
        Self { device }
    }

    pub fn create_node_pipeline(
        &self,
        uniform_bind_group_layout: &BindGroupLayout,
        surface_format: wgpu::TextureFormat,
    ) -> RenderPipeline {
        let shader = self.device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("Node Shader"),
            source: wgpu::ShaderSource::Wgsl(include_str!("../shaders/node.wgsl").into()),
        });

        let pipeline_layout = self.device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("Node Pipeline Layout"),
            bind_group_layouts: &[uniform_bind_group_layout],
            push_constant_ranges: &[],
        });

        self.device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("Node Pipeline"),
            layout: Some(&pipeline_layout),
            cache: None,
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vs_main"),
                compilation_options: wgpu::PipelineCompilationOptions::default(),
                buffers: &[
                    // Vertex buffer (sphere geometry)
                    VertexBufferLayout {
                        array_stride: std::mem::size_of::<[f32; 8]>() as wgpu::BufferAddress,
                        step_mode: VertexStepMode::Vertex,
                        attributes: &[
                            VertexAttribute {
                                offset: 0,
                                shader_location: 0,
                                format: VertexFormat::Float32x3, // position
                            },
                            VertexAttribute {
                                offset: std::mem::size_of::<[f32; 3]>() as wgpu::BufferAddress,
                                shader_location: 1,
                                format: VertexFormat::Float32x3, // normal
                            },
                            VertexAttribute {
                                offset: std::mem::size_of::<[f32; 6]>() as wgpu::BufferAddress,
                                shader_location: 2,
                                format: VertexFormat::Float32x2, // uv
                            },
                        ],
                    },
                    // Instance buffer (node positions/colors)
                    VertexBufferLayout {
                        array_stride: std::mem::size_of::<[f32; 8]>() as wgpu::BufferAddress,
                        step_mode: VertexStepMode::Instance,
                        attributes: &[
                            VertexAttribute {
                                offset: 0,
                                shader_location: 3,
                                format: VertexFormat::Float32x3, // world_position
                            },
                            VertexAttribute {
                                offset: std::mem::size_of::<[f32; 3]>() as wgpu::BufferAddress,
                                shader_location: 4,
                                format: VertexFormat::Float32x4, // color
                            },
                            VertexAttribute {
                                offset: std::mem::size_of::<[f32; 7]>() as wgpu::BufferAddress,
                                shader_location: 5,
                                format: VertexFormat::Float32, // scale
                            },
                        ],
                    },
                ],
            },
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some("fs_main"),
                compilation_options: wgpu::PipelineCompilationOptions::default(),
                targets: &[Some(wgpu::ColorTargetState {
                    format: surface_format,
                    blend: Some(wgpu::BlendState::ALPHA_BLENDING),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
            }),
            primitive: wgpu::PrimitiveState {
                topology: wgpu::PrimitiveTopology::TriangleList,
                strip_index_format: None,
                front_face: wgpu::FrontFace::Ccw,
                cull_mode: Some(wgpu::Face::Back),
                polygon_mode: wgpu::PolygonMode::Fill,
                unclipped_depth: false,
                conservative: false,
            },
            depth_stencil: Some(wgpu::DepthStencilState {
                format: wgpu::TextureFormat::Depth32Float,
                depth_write_enabled: true,
                depth_compare: wgpu::CompareFunction::Less,
                stencil: wgpu::StencilState::default(),
                bias: wgpu::DepthBiasState::default(),
            }),
            multisample: wgpu::MultisampleState {
                count: 1,
                mask: !0,
                alpha_to_coverage_enabled: false,
            },
            multiview: None,
        })
    }

    pub fn create_edge_pipeline(
        &self,
        uniform_bind_group_layout: &BindGroupLayout,
        surface_format: wgpu::TextureFormat,
    ) -> RenderPipeline {
        let shader = self.device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("Edge Shader"),
            source: wgpu::ShaderSource::Wgsl(include_str!("../shaders/edge.wgsl").into()),
        });

        let pipeline_layout = self.device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("Edge Pipeline Layout"),
            bind_group_layouts: &[uniform_bind_group_layout],
            push_constant_ranges: &[],
        });

        self.device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("Edge Pipeline"),
            layout: Some(&pipeline_layout),
            cache: None,
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vs_main"),
                compilation_options: wgpu::PipelineCompilationOptions::default(),
                buffers: &[
                    // Vertex buffer (quad geometry)
                    VertexBufferLayout {
                        array_stride: std::mem::size_of::<[f32; 5]>() as wgpu::BufferAddress,
                        step_mode: VertexStepMode::Vertex,
                        attributes: &[
                            VertexAttribute {
                                offset: 0,
                                shader_location: 0,
                                format: VertexFormat::Float32x3, // position
                            },
                            VertexAttribute {
                                offset: std::mem::size_of::<[f32; 3]>() as wgpu::BufferAddress,
                                shader_location: 1,
                                format: VertexFormat::Float32x2, // uv
                            },
                        ],
                    },
                    // Instance buffer (edge data)
                    VertexBufferLayout {
                        array_stride: std::mem::size_of::<[f32; 11]>() as wgpu::BufferAddress,
                        step_mode: VertexStepMode::Instance,
                        attributes: &[
                            VertexAttribute {
                                offset: 0,
                                shader_location: 2,
                                format: VertexFormat::Float32x3, // start_pos
                            },
                            VertexAttribute {
                                offset: std::mem::size_of::<[f32; 3]>() as wgpu::BufferAddress,
                                shader_location: 3,
                                format: VertexFormat::Float32x3, // end_pos
                            },
                            VertexAttribute {
                                offset: std::mem::size_of::<[f32; 6]>() as wgpu::BufferAddress,
                                shader_location: 4,
                                format: VertexFormat::Float32x4, // color
                            },
                            VertexAttribute {
                                offset: std::mem::size_of::<[f32; 10]>() as wgpu::BufferAddress,
                                shader_location: 5,
                                format: VertexFormat::Float32, // width
                            },
                        ],
                    },
                ],
            },
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some("fs_main"),
                compilation_options: wgpu::PipelineCompilationOptions::default(),
                targets: &[Some(wgpu::ColorTargetState {
                    format: surface_format,
                    blend: Some(wgpu::BlendState::ALPHA_BLENDING),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
            }),
            primitive: wgpu::PrimitiveState {
                topology: wgpu::PrimitiveTopology::TriangleList,
                strip_index_format: None,
                front_face: wgpu::FrontFace::Ccw,
                cull_mode: None, // No culling for edges
                polygon_mode: wgpu::PolygonMode::Fill,
                unclipped_depth: false,
                conservative: false,
            },
            depth_stencil: Some(wgpu::DepthStencilState {
                format: wgpu::TextureFormat::Depth32Float,
                depth_write_enabled: false, // Edges behind nodes
                depth_compare: wgpu::CompareFunction::Less,
                stencil: wgpu::StencilState::default(),
                bias: wgpu::DepthBiasState::default(),
            }),
            multisample: wgpu::MultisampleState {
                count: 1,
                mask: !0,
                alpha_to_coverage_enabled: false,
            },
            multiview: None,
        })
    }
}

// Geometry generation utilities
pub fn generate_sphere_geometry(subdivisions: u32) -> (Vec<[f32; 8]>, Vec<u16>) {
    let mut vertices = Vec::new();
    let mut indices = Vec::new();

    // Generate UV sphere with positions, normals, and UVs
    for i in 0..=subdivisions {
        let theta = i as f32 * std::f32::consts::PI / subdivisions as f32;
        for j in 0..=subdivisions {
            let phi = j as f32 * 2.0 * std::f32::consts::PI / subdivisions as f32;

            let x = theta.sin() * phi.cos();
            let y = theta.cos();
            let z = theta.sin() * phi.sin();

            let u = j as f32 / subdivisions as f32;
            let v = i as f32 / subdivisions as f32;

            vertices.push([x, y, z, x, y, z, u, v]); // pos, normal, uv
        }
    }

    // Generate indices
    for i in 0..subdivisions {
        for j in 0..subdivisions {
            let current = i * (subdivisions + 1) + j;
            let next = current + subdivisions + 1;

            indices.extend_from_slice(&[
                current as u16,
                next as u16,
                (current + 1) as u16,
                (current + 1) as u16,
                next as u16,
                (next + 1) as u16,
            ]);
        }
    }

    (vertices, indices)
}

pub fn generate_quad_geometry() -> (Vec<[f32; 5]>, Vec<u16>) {
    // Simple quad for edge rendering
    let vertices = vec![
        [-1.0, -1.0, 0.0, 0.0, 0.0], // bottom-left
        [1.0, -1.0, 0.0, 1.0, 0.0],  // bottom-right
        [1.0, 1.0, 0.0, 1.0, 1.0],   // top-right
        [-1.0, 1.0, 0.0, 0.0, 1.0],  // top-left
    ];

    let indices = vec![0, 1, 2, 0, 2, 3];

    (vertices, indices)
}
