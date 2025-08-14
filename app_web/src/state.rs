use std::sync::{Arc, Mutex};
use include_dir::{include_dir, Dir};
use graph_core::Graph;
use layouts_wgpu::ForceDirectedGpu;
use crate::renderer::GraphRenderer;

// Embed sample graphs directory
pub static SAMPLE_GRAPHS: Dir = include_dir!("sample_graphs");

// Shared state for async initialization
#[derive(Default)]
pub struct SharedAppState {
    pub renderer: Option<GraphRenderer>,
    pub layout: Option<ForceDirectedGpu>,
    pub graph: Option<Graph>,
    pub initialized: bool,
    pub init_error: Option<String>,
    pub current_sample: String,
}

// UI state for egui
pub struct UiState {
    pub selected_sample: String,
    pub layout_algorithm: String,
    pub show_stats: bool,
    pub status_message: String,
    pub loading: bool,
    pub sample_files: Vec<String>,
    // Cached data to avoid mutex deadlock in UI
    pub cached_node_count: usize,
    pub cached_edge_count: usize,
    pub cached_layout_name: String,
}

impl Default for UiState {
    fn default() -> Self {
        // Collect sample files at startup
        let sample_files: Vec<String> = SAMPLE_GRAPHS
            .files()
            .filter_map(|f| {
                if f.path().extension().and_then(|ext| ext.to_str()) == Some("json") {
                    f.path().file_name().and_then(|name| name.to_str()).map(|s| s.to_string())
                } else {
                    None
                }
            })
            .collect();

        Self {
            selected_sample: "toroidal_mesh.json".to_string(),
            layout_algorithm: "GPU Force-Directed".to_string(),
            show_stats: true,
            status_message: "Ready".to_string(),
            loading: false,
            sample_files,
            cached_node_count: 0,
            cached_edge_count: 0,
            cached_layout_name: "Unknown".to_string(),
        }
    }
}

impl UiState {
    pub fn get_graph_stats(&self, shared_state: &Arc<Mutex<SharedAppState>>) -> (usize, usize, String) {
        if let Ok(state) = shared_state.lock() {
            if let Some(graph) = &state.graph {
                (
                    graph.node_count(),
                    graph.edge_count(),
                    self.layout_algorithm.clone()
                )
            } else {
                (0, 0, "None".to_string())
            }
        } else {
            (0, 0, "Error".to_string())
        }
    }
}
