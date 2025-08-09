use wasm_bindgen::prelude::*;
use winit::{
    application::ApplicationHandler,
    dpi::PhysicalSize,
    event::{Event, WindowEvent},
    event_loop::{ActiveEventLoop, ControlFlow, EventLoop},
    window::{Window, WindowId},
};
use std::sync::{Arc, Mutex};

use graph_core::{Graph, Viewport3D};
use layouts_wgpu::{ForceDirectedGpu, LayoutAlgorithmGpu};
use renderer_wgpu::{Camera, GraphRenderer};

#[cfg(target_arch = "wasm32")]
use wasm_bindgen::JsCast;

// Shared state for async initialization
#[derive(Default)]
struct SharedAppState {
    renderer: Option<GraphRenderer>,
    layout: Option<ForceDirectedGpu>,
    graph: Option<Graph>,
    initialized: bool,
    init_error: Option<String>,
}

struct GraphApp {
    window: Option<Arc<Window>>,
    shared_state: Arc<Mutex<SharedAppState>>,
    camera: Camera,
    time: f32,
    initialization_started: bool,
}

impl Default for GraphApp {
    fn default() -> Self {
        Self {
            window: None,
            shared_state: Arc::new(Mutex::new(SharedAppState::default())),
            camera: Camera::new(
                glam::Vec3::new(0.0, 0.0, 10.0),
                glam::Vec3::ZERO,
                glam::Vec3::Y,
                45.0,
                1.0,
                0.1,
                100.0,
            ),
            time: 0.0,
            initialization_started: false,
        }
    }
}

impl ApplicationHandler for GraphApp {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        log::info!("Application resumed");

        if self.window.is_none() {
            let window_attributes = Window::default_attributes()
                .with_title("Jump Cannon - GPU Graph Renderer")
                .with_inner_size(PhysicalSize::new(800, 600));

            let window = event_loop.create_window(window_attributes).unwrap();

            #[cfg(target_arch = "wasm32")]
            {
                use winit::platform::web::WindowExtWebSys;

                web_sys::window()
                    .and_then(|win| win.document())
                    .and_then(|doc| {
                        // Get the existing canvas from the HTML
                        let existing_canvas = doc.get_element_by_id("canvas")?;
                        let winit_canvas = web_sys::Element::from(window.canvas()?);

                        // Set dimensions on the winit canvas
                        winit_canvas.set_attribute("width", "800").ok()?;
                        winit_canvas.set_attribute("height", "600").ok()?;
                        winit_canvas.set_attribute("style", "width: 100%; height: 100%; display: block;").ok()?;

                        // Replace the existing canvas with the winit canvas
                        existing_canvas.parent_node()?.replace_child(&winit_canvas, &existing_canvas).ok()?;
                        Some(())
                    })
                    .expect("Couldn't setup canvas.");
            }

            self.window = Some(Arc::new(window));
        }

        if !self.initialization_started {
            log::info!("Starting WebGPU initialization...");
            self.initialization_started = true;

            // Start async initialization using the existing GraphRenderer
            let window = self.window.as_ref().unwrap().clone();
            let shared_state = self.shared_state.clone();

            wasm_bindgen_futures::spawn_local(async move {
                log::info!("WebGPU async initialization started");

                match GraphApp::initialize_webgpu_async(window, shared_state.clone()).await {
                    Ok(()) => {
                        log::info!("WebGPU initialization completed successfully!");
                    }
                    Err(e) => {
                        log::error!("WebGPU initialization failed: {:?}", e);
                        if let Ok(mut state) = shared_state.lock() {
                            state.init_error = Some(format!("{:?}", e));
                        }
                    }
                }
            });
        }
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _window_id: WindowId, event: WindowEvent) {
        match event {
            WindowEvent::CloseRequested => {
                log::info!("The close button was pressed; stopping");
                event_loop.exit();
            }
            WindowEvent::RedrawRequested => {
                self.render();
            }
            WindowEvent::Resized(physical_size) => {
                self.resize(physical_size);
            }
            _ => {}
        }
    }
}

impl GraphApp {
    async fn initialize_webgpu_async(
        window: Arc<Window>,
        shared_state: Arc<Mutex<SharedAppState>>
    ) -> Result<(), Box<dyn std::error::Error>> {
        log::info!("Initializing WebGPU async");

        // Create the renderer using the existing GraphRenderer
        let mut renderer = GraphRenderer::new(window).await?;

        // Load and process graph
        log::info!("Loading sample graph...");
        let sample_json = include_str!("../toroidal_mesh.json");
        let graph = graph_core::io::load_graph_from_json(sample_json)?;
        let node_count = graph.node_count();
        let edge_count = graph.edge_count();
        log::info!("Loaded graph with {} nodes and {} edges", node_count, edge_count);

        // Initialize GPU layout
        let mut layout = ForceDirectedGpu::default();
        layout.init_gpu(
            renderer.device(),
            renderer.queue(),
            &graph,
            Viewport3D::default(),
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
            state.initialized = true;
        }

        log::info!("Initialization complete!");
        Ok(())
    }

    fn resize(&mut self, new_size: PhysicalSize<u32>) {
        if new_size.width > 0 && new_size.height > 0 {
            // Update camera aspect ratio
            self.camera = Camera::new(
                glam::Vec3::new(0.0, 0.0, 10.0),
                glam::Vec3::ZERO,
                glam::Vec3::Y,
                45.0,
                new_size.width as f32 / new_size.height as f32,
                0.1,
                100.0,
            );

            // Resize the renderer if available
            if let Ok(mut state) = self.shared_state.lock() {
                if let Some(renderer) = &mut state.renderer {
                    renderer.resize(new_size.width, new_size.height);
                }
            }
        }
    }

    fn render(&mut self) {
        // Check if initialization is complete
        let (initialized, error) = {
            if let Ok(state) = self.shared_state.lock() {
                (state.initialized, state.init_error.clone())
            } else {
                (false, None)
            }
        };

        // Check for initialization errors
        if let Some(error) = error {
            log::error!("Initialization failed: {}", error);
            return;
        }

        if !initialized {
            // Still initializing, request another frame
            if let Some(window) = &self.window {
                window.request_redraw();
            }
            return;
        }

        // Update time (more conservatively)
        self.time += 0.016; // ~60 FPS

        // Check if we can render by taking ownership temporarily
        let mut state_guard = match self.shared_state.lock() {
            Ok(guard) => guard,
            Err(_) => return,
        };

        // Check if both renderer and layout exist
        let has_renderer = state_guard.renderer.is_some();
        let has_layout = state_guard.layout.is_some();

        if !has_renderer || !has_layout {
            return;
        }

        // Take temporary ownership to avoid borrow conflicts
        let mut renderer = match state_guard.renderer.take() {
            Some(r) => r,
            None => return,
        };

        let layout = match state_guard.layout.take() {
            Some(l) => l,
            None => {
                // Put the renderer back
                state_guard.renderer = Some(renderer);
                return;
            }
        };

        // Now we can render without borrow conflicts
        let render_result = renderer.render(&self.camera, &layout, self.time);

        // Put both back
        state_guard.renderer = Some(renderer);
        state_guard.layout = Some(layout);

        // Handle render result
        match render_result {
            Ok(()) => {
                // Successful render
            }
            Err(wgpu::SurfaceError::Lost) => {
                // Reconfigure the surface if lost
                log::warn!("Surface lost, attempting to resize");
                let size = self.window.as_ref().unwrap().inner_size();
                if let Some(ref mut renderer) = state_guard.renderer {
                    renderer.resize(size.width, size.height);
                }
            }
            Err(wgpu::SurfaceError::OutOfMemory) => {
                log::error!("Out of memory!");
            }
            Err(e) => {
                log::warn!("Render error: {:?}", e);
            }
        }
    }
}

#[cfg_attr(target_arch = "wasm32", wasm_bindgen(start))]
pub fn run() {
    // Set up logging
    cfg_if::cfg_if! {
        if #[cfg(target_arch = "wasm32")] {
            std::panic::set_hook(Box::new(console_error_panic_hook::hook));
            console_log::init_with_level(log::Level::Info).expect("Couldn't initialize logger");
        } else {
            env_logger::init();
        }
    }

    log::info!("Starting Jump Cannon Graph Renderer");

    let event_loop = EventLoop::new().unwrap();
    event_loop.set_control_flow(ControlFlow::Poll);

    let mut app = GraphApp::default();

    event_loop.run_app(&mut app).unwrap();
}

// Keep the old main function for compatibility, but it just calls run()
pub fn main() {
    run();
}
