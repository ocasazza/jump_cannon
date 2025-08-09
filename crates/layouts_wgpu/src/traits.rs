use graph_core::{Graph, Viewport3D};
use wgpu::{Buffer, Device, Queue};

/// GPU-based layout algorithm trait.
///
/// This trait defines the interface for GPU layout algorithms using WGPU compute shaders.
/// Unlike CPU layouts, GPU layouts maintain their own position and velocity buffers on the GPU.
pub trait LayoutAlgorithmGpu {
    /// Human-readable name for the layout algorithm.
    fn name(&self) -> &'static str;

    /// Initialize the GPU layout algorithm with the given graph and viewport.
    ///
    /// This should create all necessary GPU buffers and bind groups.
    fn init_gpu(&mut self, device: &Device, queue: &Queue, graph: &Graph, viewport: Viewport3D, node_count: u32);

    /// Perform one iteration/step of the layout algorithm on the GPU.
    ///
    /// Returns true if the layout has changed and more steps are needed.
    fn step_gpu(&mut self, device: &Device, queue: &Queue, dt: f32) -> bool;

    /// Get the authoritative positions buffer on the GPU.
    ///
    /// This buffer contains the current node positions and can be bound directly
    /// to rendering pipelines.
    fn positions_buffer(&self) -> &Buffer;

    /// Get the velocities buffer if available.
    ///
    /// Some algorithms (like force-directed) maintain velocities, others don't.
    fn velocities_buffer(&self) -> Option<&Buffer> {
        None
    }

    /// Reset the layout algorithm to its initial state.
    fn reset_gpu(&mut self, queue: &Queue);

    /// Get layout-specific parameters that can be tweaked via UI.
    fn parameters(&self) -> Vec<(&'static str, f32, f32, f32)> {
        Vec::new()
    }

    /// Set a layout parameter by name.
    fn set_parameter(&mut self, _name: &str, _value: f32) -> bool {
        false
    }

    /// Check if the layout algorithm has converged.
    fn is_converged(&self) -> bool {
        false
    }
}
