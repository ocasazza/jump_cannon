use crate::{Graph, GraphBuildError};
use std::fs;
use std::path::Path;

/// Load a graph from a JSON file.
///
/// # Arguments
/// * `path` - Path to the JSON file
///
/// # Returns
/// * `Ok(Graph)` if successful
/// * `Err(GraphBuildError)` if loading or parsing fails
pub fn load_graph_from_file<P: AsRef<Path>>(path: P) -> Result<Graph, GraphBuildError> {
    let content = fs::read_to_string(path)?;
    load_graph_from_json(&content)
}

/// Load a graph from a JSON string.
///
/// # Arguments
/// * `json_str` - JSON string containing the graph data
///
/// # Returns
/// * `Ok(Graph)` if successful
/// * `Err(GraphBuildError)` if parsing fails
pub fn load_graph_from_json(json_str: &str) -> Result<Graph, GraphBuildError> {
    let value: serde_json::Value = serde_json::from_str(json_str)?;
    Graph::from_json_value(value)
}

/// Save a graph to a JSON file.
///
/// Note: This saves only the graph structure. Node positions are stored separately
/// and should be saved using the layout or renderer systems.
///
/// # Arguments
/// * `graph` - The graph to save
/// * `path` - Path where to save the JSON file
///
/// # Returns
/// * `Ok(())` if successful
/// * `Err(GraphBuildError)` if saving fails
pub fn save_graph_to_file<P: AsRef<Path>>(graph: &Graph, path: P) -> Result<(), GraphBuildError> {
    let json_str = save_graph_to_json(graph)?;
    fs::write(path, json_str)?;
    Ok(())
}

/// Convert a graph to a JSON string.
///
/// # Arguments
/// * `graph` - The graph to convert
///
/// # Returns
/// * `Ok(String)` containing the JSON representation
/// * `Err(GraphBuildError)` if serialization fails
pub fn save_graph_to_json(graph: &Graph) -> Result<String, GraphBuildError> {
    let mut nodes = Vec::new();
    let mut edges = Vec::new();

    // Convert nodes back to JSON format
    for node in &graph.nodes {
        let mut node_obj = serde_json::Map::new();
        node_obj.insert("id".to_string(), serde_json::Value::String(node.name.clone()));
        node_obj.insert("meta".to_string(), node.meta.clone());
        nodes.push(serde_json::Value::Object(node_obj));
    }

    // Convert edges back to JSON format
    for edge in &graph.edges {
        let mut edge_obj = serde_json::Map::new();
        edge_obj.insert(
            "source".to_string(),
            serde_json::Value::String(graph.node_name(edge.a).to_string()),
        );
        edge_obj.insert(
            "target".to_string(),
            serde_json::Value::String(graph.node_name(edge.b).to_string()),
        );

        // Add directed flag if true
        if edge.directed {
            edge_obj.insert("directed".to_string(), serde_json::Value::Bool(true));
        }

        // Add weight if not default
        if (edge.weight - 1.0).abs() > f32::EPSILON {
            edge_obj.insert("weight".to_string(), serde_json::Value::Number(
                serde_json::Number::from_f64(edge.weight as f64).unwrap_or_else(|| serde_json::Number::from(1))
            ));
        }

        edge_obj.insert("meta".to_string(), edge.meta.clone());
        edges.push(serde_json::Value::Object(edge_obj));
    }

    let mut root = serde_json::Map::new();
    root.insert("nodes".to_string(), serde_json::Value::Array(nodes));
    root.insert("edges".to_string(), serde_json::Value::Array(edges));

    let json_value = serde_json::Value::Object(root);
    Ok(serde_json::to_string_pretty(&json_value)?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_round_trip_simple_graph() {
        let json = r#"
        {
            "nodes": [
                {"id": "a", "meta": {"value": 1}},
                {"id": "b", "meta": {"value": 2}}
            ],
            "edges": [
                {"source": "a", "target": "b", "meta": {"weight": 1.5}}
            ]
        }
        "#;

        let graph = load_graph_from_json(json).expect("Failed to load graph");
        assert_eq!(graph.node_count(), 2);
        assert_eq!(graph.edge_count(), 1);

        let json_out = save_graph_to_json(&graph).expect("Failed to save graph");
        let graph2 = load_graph_from_json(&json_out).expect("Failed to reload graph");

        assert_eq!(graph.node_count(), graph2.node_count());
        assert_eq!(graph.edge_count(), graph2.edge_count());
    }
}
