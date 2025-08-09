use glam::Vec3;
use graph_core::{Graph, LayoutAlgorithmCpu, LayoutKind, Viewport3D};

/// 3D grid layout algorithm.
///
/// Arranges nodes in a regular 3D grid pattern. Can use node metadata (row, col, layer)
/// if available, or automatically arrange nodes by index.
#[derive(Debug, Clone)]
pub struct Grid3D {
    /// Spacing between grid positions.
    spacing: f32,
    /// Number of nodes per dimension for automatic arrangement.
    /// If None, will be computed from node count.
    dimensions: Option<(u32, u32, u32)>,
    /// Whether to use metadata (row, col, layer) from nodes if available.
    use_metadata: bool,
}

impl Default for Grid3D {
    fn default() -> Self {
        Self {
            spacing: 10.0,
            dimensions: None,
            use_metadata: true,
        }
    }
}

impl Grid3D {
    /// Create a new Grid3D layout with default settings.
    pub fn new() -> Self {
        Self::default()
    }

    /// Set the spacing between grid positions.
    pub fn with_spacing(mut self, spacing: f32) -> Self {
        self.spacing = spacing;
        self
    }

    /// Set explicit grid dimensions (nx, ny, nz).
    /// If not set, dimensions will be computed automatically from node count.
    pub fn with_dimensions(mut self, nx: u32, ny: u32, nz: u32) -> Self {
        self.dimensions = Some((nx, ny, nz));
        self
    }

    /// Set whether to use metadata (row, col, layer) from nodes if available.
    /// If false, always uses automatic arrangement by index.
    pub fn with_use_metadata(mut self, use_metadata: bool) -> Self {
        self.use_metadata = use_metadata;
        self
    }

    /// Compute grid dimensions that best fit the given number of nodes.
    /// Tries to create roughly cubic dimensions.
    fn compute_dimensions(node_count: usize) -> (u32, u32, u32) {
        if node_count == 0 {
            return (1, 1, 1);
        }

        // Start with cube root and adjust to minimize unused space
        let cbrt = (node_count as f32).powf(1.0 / 3.0).ceil() as u32;

        // Try different factorizations around the cube root
        let mut best_dims = (cbrt, cbrt, cbrt);
        let mut best_waste = cbrt * cbrt * cbrt - node_count as u32;

        for nx in (cbrt.saturating_sub(2))..=(cbrt + 2) {
            if nx == 0 { continue; }

            for ny in (cbrt.saturating_sub(2))..=(cbrt + 2) {
                if ny == 0 { continue; }

                let nz = ((node_count as f32) / (nx * ny) as f32).ceil() as u32;
                if nz == 0 { continue; }

                let total = nx * ny * nz;
                if total >= node_count as u32 {
                    let waste = total - node_count as u32;
                    if waste < best_waste {
                        best_waste = waste;
                        best_dims = (nx, ny, nz);
                    }
                }
            }
        }

        best_dims
    }

    /// Extract grid coordinates from node metadata.
    /// Returns (row, col, layer) if all are present as numbers.
    fn get_metadata_coords(&self, node: &graph_core::Node) -> Option<(u32, u32, u32)> {
        if !self.use_metadata {
            return None;
        }

        let meta = node.meta.as_object()?;

        let row = meta.get("row")?.as_u64()? as u32;
        let col = meta.get("col")?.as_u64()? as u32;
        let layer = meta.get("layer")
            .and_then(|v| v.as_u64())
            .unwrap_or(0) as u32;

        Some((row, col, layer))
    }
}

impl LayoutAlgorithmCpu for Grid3D {
    fn name(&self) -> &'static str {
        "Grid 3D"
    }

    fn kind(&self) -> LayoutKind {
        LayoutKind::Static
    }

    fn init(&mut self, graph: &Graph, viewport: Viewport3D, out_positions: &mut [Vec3]) {
        let node_count = graph.node_count();
        if node_count == 0 || out_positions.len() != node_count {
            return;
        }

        // Determine grid dimensions
        let (nx, ny, nz) = self.dimensions.unwrap_or_else(|| {
            Self::compute_dimensions(node_count)
        });

        // Calculate actual spacing to fit within viewport
        let max_extent = ((nx - 1) as f32 * self.spacing)
            .max((ny - 1) as f32 * self.spacing)
            .max((nz - 1) as f32 * self.spacing);

        let scale_factor = if max_extent > 0.0 {
            (viewport.radius * 2.0) / max_extent
        } else {
            1.0
        }.min(1.0); // Don't scale up, only down if needed

        let actual_spacing = self.spacing * scale_factor;

        // Calculate grid center offset to center the grid around viewport.center
        let grid_center = Vec3::new(
            (nx - 1) as f32 * actual_spacing * 0.5,
            (ny - 1) as f32 * actual_spacing * 0.5,
            (nz - 1) as f32 * actual_spacing * 0.5,
        );

        // Position each node
        for (i, node) in graph.nodes.iter().enumerate() {
            let (gx, gy, gz) = if let Some((row, col, layer)) = self.get_metadata_coords(node) {
                // Use metadata coordinates
                (col, row, layer)
            } else {
                // Use automatic arrangement by index
                let idx = i as u32;
                let gx = idx % nx;
                let gy = (idx / nx) % ny;
                let gz = idx / (nx * ny);
                (gx, gy, gz)
            };

            let pos = Vec3::new(
                gx as f32 * actual_spacing,
                gy as f32 * actual_spacing,
                gz as f32 * actual_spacing,
            ) - grid_center + viewport.center;

            out_positions[i] = pos;
        }
    }

    fn parameters(&self) -> Vec<(&'static str, f32, f32, f32)> {
        vec![
            ("spacing", self.spacing, 1.0, 100.0),
        ]
    }

    fn set_parameter(&mut self, name: &str, value: f32) -> bool {
        match name {
            "spacing" => {
                self.spacing = value.max(0.1);
                true
            }
            _ => false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use graph_core::io::load_graph_from_json;

    #[test]
    fn test_grid3d_dimensions() {
        assert_eq!(Grid3D::compute_dimensions(0), (1, 1, 1));
        assert_eq!(Grid3D::compute_dimensions(1), (1, 1, 1));
        assert_eq!(Grid3D::compute_dimensions(8), (2, 2, 2));
        assert_eq!(Grid3D::compute_dimensions(27), (3, 3, 3));

        // Test non-perfect cube
        let dims = Grid3D::compute_dimensions(10);
        assert!(dims.0 * dims.1 * dims.2 >= 10);
    }

    #[test]
    fn test_grid3d_layout() {
        let json = r#"
        {
            "nodes": [
                {"id": "n0", "meta": {"row": 0, "col": 0}},
                {"id": "n1", "meta": {"row": 0, "col": 1}},
                {"id": "n2", "meta": {"row": 1, "col": 0}},
                {"id": "n3", "meta": {"row": 1, "col": 1}}
            ],
            "edges": []
        }
        "#;

        let graph = load_graph_from_json(json).expect("Failed to load test graph");
        let mut layout = Grid3D::new().with_spacing(10.0);
        let mut positions = vec![Vec3::ZERO; graph.node_count()];

        layout.init(&graph, Viewport3D::default(), &mut positions);

        // Check that positions are different and follow grid pattern
        assert_ne!(positions[0], positions[1]);
        assert_ne!(positions[0], positions[2]);
        assert_ne!(positions[0], positions[3]);

        // Check grid spacing (approximately)
        let spacing_x = (positions[1] - positions[0]).length();
        let spacing_y = (positions[2] - positions[0]).length();
        assert!((spacing_x - 10.0).abs() < 1.0);
        assert!((spacing_y - 10.0).abs() < 1.0);
    }
}
