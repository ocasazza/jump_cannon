use graph_core::{io::load_graph_from_file, LayoutAlgorithmCpu, Positions, Viewport3D};
use layouts_cpu::Grid3D;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Load the sample graph
    let graph = load_graph_from_file("sample_graphs/toroidal_mesh.json")?;

    println!("Loaded graph with {} nodes and {} edges",
             graph.node_count(), graph.edge_count());

    // Print some stats
    let stats = graph.stats();
    println!("Graph stats:");
    println!("  Directed edges: {}", stats.directed_count);
    println!("  Undirected edges: {}", stats.undirected_count);
    println!("  Max degree: {}", stats.max_degree);
    println!("  Average degree: {:.2}", stats.avg_degree);

    // Apply Grid3D layout
    let mut layout = Grid3D::new().with_spacing(15.0);
    let mut positions = Positions::new(graph.node_count());

    layout.init(&graph, Viewport3D::default(), positions.as_mut_slice());

    println!("\nApplied {} layout", layout.name());

    // Print first few positions
    println!("First 5 node positions:");
    for i in 0..5.min(graph.node_count()) {
        if let Some(pos) = positions.get(i) {
            println!("  {}: [{:.2}, {:.2}, {:.2}]",
                     graph.node_name(graph_core::NodeId(i as u32)),
                     pos.x, pos.y, pos.z);
        }
    }

    // Check bounding box
    if let Some((min, max)) = positions.bounding_box() {
        println!("\nBounding box:");
        println!("  Min: [{:.2}, {:.2}, {:.2}]", min.x, min.y, min.z);
        println!("  Max: [{:.2}, {:.2}, {:.2}]", max.x, max.y, max.z);
    }

    Ok(())
}
