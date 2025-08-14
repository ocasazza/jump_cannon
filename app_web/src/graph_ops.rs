use std::sync::{Arc, Mutex};
use graph_core::Viewport3D;
use layouts_wgpu::{ForceDirectedGpu, LayoutAlgorithmGpu};
use crate::renderer::GraphRenderer;
use crate::state::{SharedAppState, UiState, SAMPLE_GRAPHS};

pub struct GraphOperations;

impl GraphOperations {
    pub async fn initialize_webgpu_async(
        window: Arc<winit::window::Window>,
        shared_state: Arc<Mutex<SharedAppState>>
    ) -> Result<(), Box<dyn std::error::Error>> {
        log::info!("Initializing WebGPU async");

        // Create the renderer using the existing GraphRenderer
        let mut renderer = GraphRenderer::new(window).await?;

        // Load default sample graph
        log::info!("Loading default sample graph...");
        let sample_file = SAMPLE_GRAPHS.get_file("toroidal_mesh.json")
            .ok_or("Default sample file not found")?;
        let sample_content = sample_file.contents_utf8()
            .ok_or("Sample file is not valid UTF-8")?;

        let graph = graph_core::io::load_graph_from_json(sample_content)?;
        let node_count = graph.node_count();
        let edge_count = graph.edge_count();
        log::info!("Loaded graph with {} nodes and {} edges", node_count, edge_count);

        // Initialize GPU layout
        let mut layout = ForceDirectedGpu::default();
        layout.init_gpu(
            renderer.device(),
            renderer.queue(),
            &graph,
            Viewport3D { center: glam::Vec3::ZERO, radius: 4.0 },
            node_count as u32
        );
        log::info!("GPU layout initialized successfully");

        // Initialize rendering pipelines
        renderer.init_pipelines(&graph);
        log::info!("Render pipelines initialized");

        // Run a few layout steps
        for i in 0..10 {
            layout.step_gpu(renderer.device(), renderer.queue(), 0.016);
            if i % 3 == 0 {
                log::info!("Layout step {} completed", i + 1);
            }
        }
        log::info!("GPU layout computation completed!");

        // Store everything in shared state
        if let Ok(mut state) = shared_state.lock() {
            state.renderer = Some(renderer);
            state.layout = Some(layout);
            state.graph = Some(graph);
            state.current_sample = "toroidal_mesh.json".to_string();
            state.initialized = true;
        }

        log::info!("Initialization complete!");
        Ok(())
    }

    pub fn load_sample_graph(
        filename: &str,
        ui_state: &mut UiState,
        shared_state: &Arc<Mutex<SharedAppState>>
    ) {
        ui_state.loading = true;
        ui_state.status_message = format!("Loading {}...", filename);

        // Find and load the sample file
        if let Some(file) = SAMPLE_GRAPHS.get_file(filename) {
            if let Some(content) = file.contents_utf8() {
                match graph_core::io::load_graph_from_json(content) {
                    Ok(graph) => {
                        let node_count = graph.node_count();
                        let edge_count = graph.edge_count();

                        // Update the shared state
                        if let Ok(mut state) = shared_state.lock() {
                            if let (Some(mut renderer), Some(mut layout)) = (state.renderer.take(), state.layout.take()) {
                                // Reinitialize layout with new graph
                                layout.init_gpu(
                                    renderer.device(),
                                    renderer.queue(),
                                    &graph,
                                    Viewport3D { center: glam::Vec3::ZERO, radius: 4.0 },
                                    node_count as u32
                                );

                                // Reinitialize render pipelines for new graph
                                renderer.init_pipelines(&graph);

                                // Run initial layout steps
                                for _ in 0..10 {
                                    layout.step_gpu(renderer.device(), renderer.queue(), 0.016);
                                }

                                state.graph = Some(graph);
                                state.layout = Some(layout);
                                state.renderer = Some(renderer);
                                state.current_sample = filename.to_string();
                            }
                        }

                        ui_state.status_message = format!("Loaded {} ({} nodes, {} edges)", filename, node_count, edge_count);
                        log::info!("Successfully loaded sample: {}", filename);
                    }
                    Err(e) => {
                        ui_state.status_message = format!("Error loading {}: {}", filename, e);
                        log::error!("Failed to parse sample file {}: {}", filename, e);
                    }
                }
            } else {
                ui_state.status_message = format!("Error: {} is not valid UTF-8", filename);
            }
        } else {
            ui_state.status_message = format!("Error: {} not found", filename);
        }

        ui_state.loading = false;
    }

    pub fn reset_layout(
        ui_state: &mut UiState,
        shared_state: &Arc<Mutex<SharedAppState>>
    ) {
        if let Ok(mut state) = shared_state.lock() {
            if let (Some(renderer), Some(mut layout), Some(graph)) =
                (state.renderer.take(), state.layout.take(), state.graph.as_ref()) {

                // Reinitialize layout
                layout.init_gpu(
                    renderer.device(),
                    renderer.queue(),
                    graph,
                    Viewport3D { center: glam::Vec3::ZERO, radius: 4.0 },
                    graph.node_count() as u32
                );

                state.layout = Some(layout);
                state.renderer = Some(renderer);

                ui_state.status_message = "Layout reset".to_string();
            }
        }
    }
}
