use std::sync::{Arc, Mutex};
use winit::{
    application::ApplicationHandler,
    dpi::PhysicalSize,
    event::WindowEvent,
    event_loop::ActiveEventLoop,
    window::{Window, WindowId},
};
use crate::renderer::Camera;
use crate::state::{SharedAppState, UiState};
use crate::graph_ops::GraphOperations;
use crate::ui;
use crate::egui_integration::EguiIntegration;

pub struct GraphApp {
    pub window: Option<Arc<Window>>,
    pub shared_state: Arc<Mutex<SharedAppState>>,
    pub camera: Camera,
    pub time: f32,
    pub initialization_started: bool,
    // egui integration
    pub egui_integration: Option<EguiIntegration>,
    // UI state
    pub ui_state: UiState,
}

impl Default for GraphApp {
    fn default() -> Self {
        Self {
            window: None,
            shared_state: Arc::new(Mutex::new(SharedAppState::default())),
            camera: Camera::new(
                glam::Vec3::new(0.0, 0.0, 5.0),
                glam::Vec3::ZERO,
                glam::Vec3::Y,
                45.0,
                1.0,
                0.1,
                100.0,
            ),
            time: 0.0,
            initialization_started: false,
            egui_integration: None,
            ui_state: UiState::default(),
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
                        let body = doc.body()?;
                        let winit_canvas = web_sys::Element::from(window.canvas()?);
                        winit_canvas.set_attribute("style", "width: 100%; height: 100%; display: block;").ok()?;
                        body.append_child(&winit_canvas).ok()?;
                        Some(())
                    })
                    .expect("Couldn't setup canvas.");
            }

            self.window = Some(Arc::new(window));
        }

        if !self.initialization_started {
            log::info!("Starting WebGPU and egui initialization...");
            self.initialization_started = true;
            let window = self.window.as_ref().unwrap().clone();
            let shared_state = self.shared_state.clone();
            wasm_bindgen_futures::spawn_local(async move {
                log::info!("WebGPU async initialization started");
                match GraphOperations::initialize_webgpu_async(window, shared_state.clone()).await {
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
        if let Some(egui_integration) = &mut self.egui_integration {
            egui_integration.handle_event(self.window.as_ref().unwrap(), &event);
        }

        match event {
            WindowEvent::CloseRequested => {
                log::info!("The close button was pressed; stopping");
                event_loop.exit();
            }
            WindowEvent::RedrawRequested => {
                self.render();
                // Request the next frame to keep the render loop active
                if let Some(window) = &self.window {
                    window.request_redraw();
                }
            }
            WindowEvent::Resized(physical_size) => {
                self.resize(physical_size);
            }
            _ => {}
        }
    }

}

impl GraphApp {
    pub fn resize(&mut self, new_size: PhysicalSize<u32>) {
        if new_size.width > 0 && new_size.height > 0 {
            // Update camera aspect ratio
            self.camera.set_aspect_ratio(new_size.width as f32 / new_size.height as f32);

            // Resize the renderer if available
            if let Ok(mut state) = self.shared_state.lock() {
                if let Some(renderer) = &mut state.renderer {
                    renderer.resize(new_size.width, new_size.height);
                }
            }

            // Initialize egui integration if needed (separate from the renderer lock)
            if self.egui_integration.is_none() {
                if let Ok(state) = self.shared_state.lock() {
                    if let Some(renderer) = &state.renderer {
                        log::info!("Initializing egui integration...");
                        self.egui_integration = Some(EguiIntegration::new(
                            renderer.device(),
                            renderer.surface_format(),
                            self.window.as_ref().unwrap().as_ref(),
                        ));
                        log::info!("Egui integration initialized successfully!");
                    }
                }
            }
        }
    }

    pub fn render(&mut self) {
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

        // Update time
        self.time += 0.016;

        // Run the UI using the simplified pattern
        let mut sample_to_load: Option<String> = None;
        let mut should_reset_layout = false;

        // Handle UI interactions (moved after UI rendering to avoid borrowing issues)

        // Render 3D scene
        let mut state_guard = match self.shared_state.lock() {
            Ok(guard) => guard,
            Err(_) => return,
        };

        let has_renderer = state_guard.renderer.is_some();
        let has_layout = state_guard.layout.is_some();

        if !has_renderer || !has_layout {
            return;
        }

        // Initialize egui if we have a renderer but no egui integration yet
        if self.egui_integration.is_none() {
            // We need to temporarily take the renderer to initialize egui
            let renderer = match state_guard.renderer.take() {
                Some(r) => r,
                None => return,
            };

            // Initialize egui directly here to avoid borrowing issues
            if self.egui_integration.is_none() {
                log::info!("Initializing egui integration...");
                let mut egui_integration = EguiIntegration::new(
                    renderer.device(),
                    renderer.surface_format(),
                    self.window.as_ref().unwrap().as_ref(),
                );

                // Upload initial textures (especially font atlas)
                log::info!("About to upload initial egui textures...");
                egui_integration.upload_initial_textures(renderer.device(), renderer.queue());
                log::info!("Initial egui textures uploaded successfully!");

                self.egui_integration = Some(egui_integration);
                log::info!("Egui integration initialized successfully!");
            }

            // Put the renderer back
            state_guard.renderer = Some(renderer);
        }

        // Take temporary ownership
        let mut renderer = match state_guard.renderer.take() {
            Some(r) => r,
            None => return,
        };

        let layout = match state_guard.layout.take() {
            Some(l) => l,
            None => {
                state_guard.renderer = Some(renderer);
                return;
            }
        };

        // Actually render the scene + UI using the new simplified pattern
        let render_result = if let Some(egui_integration) = &mut self.egui_integration {
            // Get surface texture
            let output = match renderer.surface().get_current_texture() {
                Ok(output) => output,
                Err(e) => {
                    log::warn!("Failed to get surface texture: {:?}", e);
                    state_guard.renderer = Some(renderer);
                    state_guard.layout = Some(layout);
                    return;
                }
            };

            let view = output.texture.create_view(&wgpu::TextureViewDescriptor::default());

            // Create command encoder
            let mut encoder = renderer.device().create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("Render Encoder"),
            });

            // Prepare screen descriptor with verified pixels_per_point
            let surface_config = renderer.surface_config();
            let pixels_per_point = self.window.as_ref().unwrap().scale_factor() as f32;
            log::info!("Screen descriptor: size={}x{}, pixels_per_point={}",
                surface_config.width, surface_config.height, pixels_per_point);

            let screen_descriptor = egui_wgpu::ScreenDescriptor {
                size_in_pixels: [surface_config.width, surface_config.height],
                pixels_per_point,
            };

            // 3D rendering pass
            {
                let mut render_pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                    label: Some("3D Render Pass"),
                    color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                        view: &view,
                        resolve_target: None,
                        ops: wgpu::Operations {
                            load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                            store: wgpu::StoreOp::Store,
                        },
                    })],
                    depth_stencil_attachment: None,
                    occlusion_query_set: None,
                    timestamp_writes: None,
                });

                // Render 3D content
                renderer.render_3d_content(&mut render_pass, &self.camera, &layout, self.time);
            }

            // Extract the data we need from shared state before the UI closure to avoid deadlock
            let (node_count, edge_count, layout_name) = {
                if let Ok(state) = self.shared_state.try_lock() {
                    let node_count = state.graph.as_ref().map(|g| g.node_count()).unwrap_or(0);
                    let edge_count = state.graph.as_ref().map(|g| g.edge_count()).unwrap_or(0);
                    let layout_name = "GPU Force-Directed".to_string();
                    (node_count, edge_count, layout_name)
                } else {
                    (0, 0, "Unknown".to_string())
                }
            };

            // Store the extracted data in ui_state temporarily for the UI
            self.ui_state.cached_node_count = node_count;
            self.ui_state.cached_edge_count = edge_count;
            self.ui_state.cached_layout_name = layout_name;

            // Use the draw method to render UI
            egui_integration.draw(
                renderer.device(),
                renderer.queue(),
                &mut encoder,
                self.window.as_ref().unwrap(),
                &view,
                screen_descriptor,
                |ctx| {
                    let (sample, reset) = ui::build_ui_with_cached_data(ctx, &mut self.ui_state);
                    if let Some(s) = sample {
                        sample_to_load = Some(s.to_string());
                    }
                    should_reset_layout = reset;
                },
            );

            // Submit commands
            renderer.queue().submit(std::iter::once(encoder.finish()));
            output.present();

            Ok(())
        } else {
            log::warn!("Skipping render: egui resources not ready");
            Ok(())
        };

        // Put both back
        state_guard.renderer = Some(renderer);
        state_guard.layout = Some(layout);

        // Handle UI interactions after rendering
        if let Some(sample) = sample_to_load {
            GraphOperations::load_sample_graph(&sample, &mut self.ui_state, &self.shared_state);
        }
        if should_reset_layout {
            GraphOperations::reset_layout(&mut self.ui_state, &self.shared_state);
        }

        // Handle render result
        match render_result {
            Ok(()) => {
                // Successful render - egui UI state is being processed above
            }
            Err(wgpu::SurfaceError::Lost) => {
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
