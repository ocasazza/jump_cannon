use glam::Vec3;

/// Container for node positions, separate from the graph structure.
///
/// This allows layout algorithms and renderers to work with positions
/// independently from the graph topology.
#[derive(Debug, Clone)]
pub struct Positions {
    /// Position for each node. Index corresponds to NodeId.index().
    positions: Vec<Vec3>,
}

impl Positions {
    /// Create a new Positions container with the given capacity.
    pub fn new(capacity: usize) -> Self {
        Self {
            positions: vec![Vec3::ZERO; capacity],
        }
    }

    /// Create a new Positions container from a slice of positions.
    pub fn from_slice(positions: &[Vec3]) -> Self {
        Self {
            positions: positions.to_vec(),
        }
    }

    /// Get the number of positions.
    pub fn len(&self) -> usize {
        self.positions.len()
    }

    /// Check if the container is empty.
    pub fn is_empty(&self) -> bool {
        self.positions.is_empty()
    }

    /// Get a position by index.
    pub fn get(&self, index: usize) -> Option<Vec3> {
        self.positions.get(index).copied()
    }

    /// Set a position by index.
    pub fn set(&mut self, index: usize, position: Vec3) {
        if let Some(pos) = self.positions.get_mut(index) {
            *pos = position;
        }
    }

    /// Get a reference to the underlying position slice.
    pub fn as_slice(&self) -> &[Vec3] {
        &self.positions
    }

    /// Get a mutable reference to the underlying position slice.
    pub fn as_mut_slice(&mut self) -> &mut [Vec3] {
        &mut self.positions
    }

    /// Resize the container to hold the given number of positions.
    /// New positions are initialized to Vec3::ZERO.
    pub fn resize(&mut self, new_len: usize) {
        self.positions.resize(new_len, Vec3::ZERO);
    }

    /// Clear all positions, resetting them to Vec3::ZERO.
    pub fn clear(&mut self) {
        self.positions.fill(Vec3::ZERO);
    }

    /// Initialize positions randomly within the given bounds.
    ///
    /// # Arguments
    /// * `center` - Center point of the random distribution
    /// * `radius` - Maximum distance from center for random positions
    pub fn randomize(&mut self, center: Vec3, radius: f32) {
        use std::f32::consts::PI;

        for (i, pos) in self.positions.iter_mut().enumerate() {
            // Simple pseudo-random based on index to ensure deterministic results
            let seed = (i as f32 * 12.9898 + 78.233).sin() * 43758.5453;
            let u = (seed.fract() + 1.0) * 0.5; // [0,1]

            let seed2 = ((i as f32 + 1.0) * 15.7531 + 91.144).sin() * 43758.5453;
            let v = (seed2.fract() + 1.0) * 0.5; // [0,1]

            let seed3 = ((i as f32 + 2.0) * 18.2847 + 63.927).sin() * 43758.5453;
            let w = (seed3.fract() + 1.0) * 0.5; // [0,1]

            // Convert to spherical coordinates, then to cartesian
            let theta = 2.0 * PI * u; // azimuth
            let phi = (2.0 * v - 1.0).acos(); // polar angle
            let r = w.powf(1.0/3.0) * radius; // cube root for uniform distribution in sphere

            let x = r * phi.sin() * theta.cos();
            let y = r * phi.sin() * theta.sin();
            let z = r * phi.cos();

            *pos = center + Vec3::new(x, y, z);
        }
    }

    /// Calculate the bounding box of all positions.
    ///
    /// Returns (min, max) corners of the bounding box, or None if empty.
    pub fn bounding_box(&self) -> Option<(Vec3, Vec3)> {
        if self.positions.is_empty() {
            return None;
        }

        let mut min = self.positions[0];
        let mut max = self.positions[0];

        for &pos in &self.positions[1..] {
            min = min.min(pos);
            max = max.max(pos);
        }

        Some((min, max))
    }

    /// Calculate the center point of all positions.
    pub fn center(&self) -> Vec3 {
        if self.positions.is_empty() {
            return Vec3::ZERO;
        }

        let sum = self.positions.iter().fold(Vec3::ZERO, |acc, &pos| acc + pos);
        sum / self.positions.len() as f32
    }
}

impl Default for Positions {
    fn default() -> Self {
        Self::new(0)
    }
}
