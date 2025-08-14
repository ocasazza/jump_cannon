use egui::Context;
use egui_wgpu::wgpu::{Device, TextureFormat};
use egui_wgpu::Renderer;
use egui_winit::State;
use winit::event::WindowEvent;
use winit::window::Window;
use std::cell::Cell;

pub struct EguiIntegration {
    pub context: Context,
    pub state: State,
    pub renderer: Renderer,
}

impl EguiIntegration {
    pub fn new(
        device: &Device,
        output_color_format: TextureFormat,
        window: &Window,
    ) -> EguiIntegration {
        let egui_context = Context::default();
        let id = egui_context.viewport_id();

        let egui_state = State::new(egui_context.clone(), id, window, None, None, None);

        let egui_renderer = Renderer::new(
            device,
            output_color_format,
            None, // depth format
            1,    // msaa samples
            true, // enable anti-aliasing
        );

        EguiIntegration {
            context: egui_context,
            state: egui_state,
            renderer: egui_renderer,
        }
    }

    pub fn handle_input(&mut self, window: &Window, event: &WindowEvent) {
        let _ = self.state.on_window_event(window, event);
    }

    // Simplified draw method that exactly matches the working example
    pub fn draw<F>(
        &mut self,
        device: &Device,
        queue: &wgpu::Queue,
        encoder: &mut wgpu::CommandEncoder,
        window: &Window,
        window_surface_view: &wgpu::TextureView,
        screen_descriptor: egui_wgpu::ScreenDescriptor,
        run_ui: F,
    ) where
        F: FnOnce(&Context),
    {
        let raw_input = self.state.take_egui_input(window);

        // Use Cell to work around the FnMut vs FnOnce issue
        let run_ui = Cell::new(Some(run_ui));
        let full_output = self.context.run(raw_input, |_ui| {
            if let Some(f) = run_ui.take() {
                f(&self.context);
            }
        });

        self.state
            .handle_platform_output(window, full_output.platform_output);

        let tris = self
            .context
            .tessellate(full_output.shapes, full_output.pixels_per_point);
        for (id, image_delta) in &full_output.textures_delta.set {
            self.renderer
                .update_texture(device, queue, *id, image_delta);
        }
        self.renderer
            .update_buffers(device, queue, encoder, &tris, &screen_descriptor);

        // Use a scoped block to ensure the render pass is dropped before we continue
        {
            let mut rpass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: window_surface_view,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Load,
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                label: Some("egui main render pass"),
                timestamp_writes: None,
                occlusion_query_set: None,
            });
            self.renderer.render(&mut rpass, &tris, &screen_descriptor);
        } // render pass is dropped here

        for x in &full_output.textures_delta.free {
            self.renderer.free_texture(x)
        }
    }

    // Legacy methods for compatibility with existing code
    pub fn handle_event(&mut self, window: &Window, event: &WindowEvent) {
        self.handle_input(window, event);
    }

    pub fn upload_initial_textures(&mut self, _device: &Device, _queue: &wgpu::Queue) {
        // This method is no longer needed with the new implementation
        // Font textures are automatically uploaded when needed
    }

    // Getters for compatibility
    pub fn egui_ctx(&self) -> &Context {
        &self.context
    }

    pub fn egui_state(&mut self) -> &mut State {
        &mut self.state
    }
}
