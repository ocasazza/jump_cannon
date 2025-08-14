use winit::{
    event_loop::{ControlFlow, EventLoop},
};

mod state;
mod ui;
mod graph_ops;
mod app;
mod egui_integration;
mod renderer;

use app::GraphApp;

#[cfg(target_arch = "wasm32")]
use wasm_bindgen::prelude::wasm_bindgen;

#[cfg_attr(target_arch = "wasm32", wasm_bindgen(start))]
pub fn run() {
    cfg_if::cfg_if! {
        if #[cfg(target_arch = "wasm32")] {
            std::panic::set_hook(Box::new(console_error_panic_hook::hook));
            console_log::init_with_level(log::Level::Info).expect("Couldn't initialize logger");
        } else {
            env_logger::init();
        }
    }

    log::info!("Starting Jump Cannon Graph Renderer with egui");

    let event_loop = EventLoop::new().unwrap();
    event_loop.set_control_flow(ControlFlow::Poll);

    let mut app = GraphApp::default();
    event_loop.run_app(&mut app).unwrap();
}

pub fn main() {
    run();
}
