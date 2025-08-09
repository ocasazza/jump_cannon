use crate::Graph;
use glam::Vec3;

/// Type of layout algorithm - determines behavior and UI controls.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LayoutKind {
    /// Static layout computed once. No animation loop needed.
    Static,
    /// Dynamic layout that requires iterative updates.
    Dynamic,
}

/// 3D viewport bounds for initial node placement.
#[derive(Debug, Clone, Copy)]
pub struct Viewport3D {
    /// Center point of the viewport.
    pub center: Vec3,
    /// Radius/half-extent from center. Layout algorithms should place nodes within this bound.
    pub radius: f32,
}

impl Default for Viewport3D {
    fn default() -> Self {
        Self {
            center: Vec3::ZERO,
            radius: 100.0,
        }
    }
}

/// CPU-based layout algorithm trait.
///
/// This trait defines the interface for all CPU layout algorithms. It is kept separate
/// from GPU layout implementations to maintain clean separation of concerns.
///
/// Layout algorithms operate on the graph structure and external position buffers,
/// allowing the renderer to maintain ownership of position data.
pub trait LayoutAlgorithmCpu: Send + Sync {
    /// Human-readable name for the layout algorithm.
    fn name(&self) -> &'static str;

    /// Returns the type of this layout algorithm.
    fn kind(&self) -> LayoutKind {
        LayoutKind::Static
    }

    /// Initialize the layout algorithm with the given graph and viewport.
    ///
    /// This method should:
    /// - Precompute any needed state from the graph
    /// - Set initial positions in `out_positions` if this is a static layout
    /// - Prepare for iterative updates if this is a dynamic layout
    ///
    /// # Arguments
    /// * `graph` - The graph to layout
    /// * `viewport` - 3D bounds for initial placement
    /// * `out_positions` - Buffer to write initial positions (length = graph.node_count())
    fn init(&mut self, graph: &Graph, viewport: Viewport3D, out_positions: &mut [Vec3]);

    /// Perform one iteration/step of the layout algorithm.
    ///
    /// For static layouts, this should be a no-op and return false.
    /// For dynamic layouts, this should update positions and return true if the layout
    /// has changed and more steps are needed.
    ///
    /// # Arguments
    /// * `graph` - The graph being laid out
    /// * `dt` - Time delta in seconds since last step
    /// * `out_positions` - Position buffer to update (length = graph.node_count())
    ///
    /// # Returns
    /// * `true` if positions were changed and more steps are needed
    /// * `false` if layout is converged/complete
    fn step(&mut self, _graph: &Graph, _dt: f32, _out_positions: &mut [Vec3]) -> bool {
        // Default implementation for static layouts
        false
    }

    /// Check if the layout algorithm has converged (for dynamic layouts).
    ///
    /// This is called by the UI to determine when to stop animation.
    fn is_converged(&self) -> bool {
        true
    }

    /// Reset the layout algorithm to its initial state.
    ///
    /// This is called when the user requests a layout reset.
    fn reset(&mut self) {
        // Default implementation - no state to reset
    }

    /// Get layout-specific parameters that can be tweaked via UI.
    ///
    /// Returns a list of (name, current_value, min, max) tuples for numerical parameters.
    /// This allows the UI to generate sliders/controls dynamically.
    fn parameters(&self) -> Vec<(&'static str, f32, f32, f32)> {
        Vec::new()
    }

    /// Set a layout parameter by name.
    ///
    /// # Arguments
    /// * `name` - Parameter name from the `parameters()` list
    /// * `value` - New value to set
    ///
    /// # Returns
    /// * `true` if parameter was found and set
    /// * `false` if parameter name was not recognized
    fn set_parameter(&mut self, _name: &str, _value: f32) -> bool {
        false
    }
}
