# Jump Cannon - GPU Graph Renderer

A high-performance, cross-platform graph visualization tool built with Rust and wgpu, supporting both native and WebAssembly targets.

## Features

- **Cross-platform**: Native (Windows, macOS, Linux) and Web (WASM) support
- **GPU-accelerated**: Built with wgpu for high-performance rendering of 100K+ nodes
- **3D visualization**: Full 3D graph layouts and rendering
- **Multiple layouts**: Pluggable layout system with CPU and GPU implementations
- **Interactive**: Pan, zoom, hover, selection, and node dragging
- **Flexible data**: JSON import/export with customizable metadata

## Architecture

### Crates

- **`graph_core`**: Core graph data structures, JSON I/O, and layout trait definitions
- **`layouts_cpu`**: CPU-based layout algorithms (Grid3D implemented)
- **`layouts_wgpu`**: GPU-based layout algorithms (planned: force-directed)
- **`renderer_wgpu`**: wgpu-based 3D rendering engine (planned)
- **`app_native`**: Native application with winit + egui (planned)
- **`app_web`**: WebAssembly application (planned)

### Current Status

✅ **Foundation Complete**
- Graph model with efficient indexed storage
- JSON loader for sample data format
- Layout algorithm trait interface (clean separation)
- Grid3D layout implementation
- Position management system
- Working example with sample data

🚧 **In Progress**
- GPU force-directed layout algorithms
- 3D renderer with node/edge pipelines
- Interactive camera controls
- UI integration

📋 **Planned**
- Native and web applications
- Node/edge labels and styling
- Advanced interactivity (selection, dragging)
- Performance optimizations for 100K+ nodes

## Quick Start

### Native Example
```bash
# Run the basic example
cargo run --example load_and_layout

# Run tests
cargo test

# Check all crates
cargo check
```

### Web Application
First install trunk:
```bash
# Install trunk for WASM development
cargo install trunk
```

Then serve the web app:
```bash
# Start the development server
trunk serve

# Or build for production
trunk build --release
```

The web app will be available at `http://localhost:8080/` and includes:
- Interactive graph visualization with Canvas 2D
- Load sample graph button
- Reset layout functionality
- Responsive canvas that resizes with the window
- Real-time stats display

### Sample Output

```
Loaded graph with 36 nodes and 74 edges
Graph stats:
  Directed edges: 0
  Undirected edges: 74
  Max degree: 5
  Average degree: 4.11

Applied Grid 3D layout
First 5 node positions:
  n0_0: [-7.50, -7.50, -60.00]
  n0_1: [7.50, -7.50, -60.00]
  n0_2: [22.50, -7.50, -60.00]
  n0_3: [37.50, -7.50, -60.00]
  n0_4: [52.50, -7.50, -60.00]
```

## Layout Interface

The layout system is designed with clean separation between interface and implementation:

```rust
// Trait definition (in graph_core)
pub trait LayoutAlgorithmCpu: Send + Sync {
    fn name(&self) -> &'static str;
    fn kind(&self) -> LayoutKind;
    fn init(&mut self, graph: &Graph, viewport: Viewport3D, out_positions: &mut [Vec3]);
    fn step(&mut self, graph: &Graph, dt: f32, out_positions: &mut [Vec3]) -> bool;
    // ... additional methods
}

// Implementation (in layouts_cpu)
pub struct Grid3D { /* ... */ }
impl LayoutAlgorithmCpu for Grid3D { /* ... */ }
```

GPU layouts will have a similar interface in the `layouts_wgpu` crate, allowing the application to switch between CPU and GPU implementations seamlessly.

## Data Format

The tool supports JSON graphs with flexible metadata:

```json
{
  "nodes": [
    {"id": "n0_0", "meta": {"row": 0, "col": 0, "traffic": 0.1}}
  ],
  "edges": [
    {"source": "n0_0", "target": "n0_1", "meta": {"capacity": 1.0}}
  ]
}
```

## Next Steps

1. Implement GPU force-directed layout with compute shaders
2. Build 3D renderer with instanced node/edge pipelines
3. Add camera controls and interactivity
4. Create native and web applications
5. Performance testing with large graphs (100K+ nodes)


## Refs
- http://s2geometry.io/
- https://github.com/BurntSushi/fst
- https://rocksdb.org/
- https://typesense.org/
- https://duckdb.org/


## License

[To be determined]

# ToDo(s)

## AI workflow
- Write cline rules
- Architecture, development & administration docs

## Iterative Development
- add debug flags to the cli
- setup automated performancing profiling per GGL version
- release test results and coverage report per GGL version
- dashboard to track test results, coverage reports, and performance profiles over time


## Misc
- Move example files into main lib
```
can you move the @client/examples into the main lib?

Then make sure the tests example_tests run for the libs tests not the client's tests? The other crates should then import the examples from the main lib

Additionally, can you make sure all these .ggl files are moved into the same folder as the afformentioned examples folder but all in a nested sub-folder examples/features
```
