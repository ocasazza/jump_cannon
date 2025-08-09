use indexmap::IndexMap;
use serde_json::Value as JsonValue;

#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub struct NodeId(pub u32);

impl NodeId {
    #[inline]
    pub fn index(self) -> usize {
        self.0 as usize
    }
}

#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub struct EdgeId(pub u32);

impl EdgeId {
    #[inline]
    pub fn index(self) -> usize {
        self.0 as usize
    }
}

#[derive(Debug, Clone)]
pub struct Node {
    pub id: NodeId,
    /// Original external identifier (e.g., "n0_0") from JSON.
    pub name: String,
    /// Arbitrary metadata from JSON. Keep flexible to avoid locking schema.
    pub meta: JsonValue,
}

#[derive(Debug, Clone)]
pub struct Edge {
    pub id: EdgeId,
    pub a: NodeId,
    pub b: NodeId,
    /// Directedness of the edge. Defaults to false unless specified in meta as {"directed": true}.
    pub directed: bool,
    /// Optional weight. Defaults to 1.0. If JSON has "weight" or "capacity", we use that.
    pub weight: f32,
    /// Arbitrary metadata from JSON. Keep flexible to avoid locking schema.
    pub meta: JsonValue,
}

#[derive(Debug, Default, Clone)]
pub struct Graph {
    pub nodes: Vec<Node>,
    pub edges: Vec<Edge>,
    /// Map external string IDs to dense NodeId indices.
    name_to_id: IndexMap<String, NodeId>,
}

#[derive(Debug, thiserror::Error)]
pub enum GraphBuildError {
    #[error("JSON parsing error: {0}")]
    Json(#[from] serde_json::Error),
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
    #[error("Duplicate node id in input: {0}")]
    DuplicateNodeId(String),
    #[error("Edge references unknown node id: {0}")]
    MissingNode(String),
    #[error("Invalid format: {0}")]
    InvalidFormat(&'static str),
}

#[derive(Debug, Clone)]
pub struct GraphStats {
    pub node_count: usize,
    pub edge_count: usize,
    pub directed_count: usize,
    pub undirected_count: usize,
    pub max_degree: usize,
    pub avg_degree: f32,
}

impl Graph {
    pub fn node_count(&self) -> usize {
        self.nodes.len()
    }
    pub fn edge_count(&self) -> usize {
        self.edges.len()
    }
    pub fn node_id_by_name(&self, name: &str) -> Option<NodeId> {
        self.name_to_id.get(name).copied()
    }
    pub fn node_name(&self, id: NodeId) -> &str {
        &self.nodes[id.index()].name
    }

    pub fn from_json_value(root: serde_json::Value) -> Result<Self, GraphBuildError> {
        let obj = root.as_object().ok_or(GraphBuildError::InvalidFormat("root must be an object"))?;

        let nodes_val = obj.get("nodes").ok_or(GraphBuildError::InvalidFormat("'nodes' missing"))?;
        let edges_val = obj.get("edges").ok_or(GraphBuildError::InvalidFormat("'edges' missing"))?;

        let nodes_arr = nodes_val
            .as_array()
            .ok_or(GraphBuildError::InvalidFormat("'nodes' must be an array"))?;
        let edges_arr = edges_val
            .as_array()
            .ok_or(GraphBuildError::InvalidFormat("'edges' must be an array"))?;

        let mut name_to_id: IndexMap<String, NodeId> = IndexMap::with_capacity(nodes_arr.len());
        let mut nodes: Vec<Node> = Vec::with_capacity(nodes_arr.len());

        for (i, n) in nodes_arr.iter().enumerate() {
            let nobj = n
                .as_object()
                .ok_or(GraphBuildError::InvalidFormat("node must be an object"))?;
            let id_str = nobj
                .get("id")
                .and_then(|v| v.as_str())
                .ok_or(GraphBuildError::InvalidFormat("node.id must be a string"))?
                .to_string();

            if name_to_id.contains_key(&id_str) {
                return Err(GraphBuildError::DuplicateNodeId(id_str));
            }

            let meta = nobj.get("meta").cloned().unwrap_or(serde_json::json!({}));

            let id = NodeId(i as u32);
            name_to_id.insert(id_str.clone(), id);
            nodes.push(Node {
                id,
                name: id_str,
                meta,
            });
        }

        let mut edges: Vec<Edge> = Vec::with_capacity(edges_arr.len());
        for (ei, e) in edges_arr.iter().enumerate() {
            let eobj = e
                .as_object()
                .ok_or(GraphBuildError::InvalidFormat("edge must be an object"))?;

            let source = eobj
                .get("source")
                .and_then(|v| v.as_str())
                .ok_or(GraphBuildError::InvalidFormat("edge.source must be a string"))?;
            let target = eobj
                .get("target")
                .and_then(|v| v.as_str())
                .ok_or(GraphBuildError::InvalidFormat("edge.target must be a string"))?;

            let a = name_to_id
                .get(source)
                .copied()
                .ok_or_else(|| GraphBuildError::MissingNode(source.to_string()))?;
            let b = name_to_id
                .get(target)
                .copied()
                .ok_or_else(|| GraphBuildError::MissingNode(target.to_string()))?;

            let meta = eobj.get("meta").cloned().unwrap_or(serde_json::json!({}));

            // Prefer "weight", else fall back to "capacity", else 1.0
            let weight = eobj
                .get("weight")
                .and_then(|v| v.as_f64())
                .or_else(|| meta.get("weight").and_then(|v| v.as_f64()))
                .or_else(|| meta.get("capacity").and_then(|v| v.as_f64()))
                .unwrap_or(1.0) as f32;

            // Directed if explicitly set in meta or edge object; otherwise default to false.
            let directed = eobj
                .get("directed")
                .and_then(|v| v.as_bool())
                .or_else(|| meta.get("directed").and_then(|v| v.as_bool()))
                .unwrap_or(false);

            edges.push(Edge {
                id: EdgeId(ei as u32),
                a,
                b,
                directed,
                weight,
                meta,
            });
        }

        Ok(Graph {
            nodes,
            edges,
            name_to_id,
        })
    }

    pub fn stats(&self) -> GraphStats {
        let mut degree: Vec<usize> = vec![0; self.node_count()];
        let mut directed_count = 0usize;
        let mut undirected_count = 0usize;

        for e in &self.edges {
            if e.directed {
                directed_count += 1;
                degree[e.a.index()] += 1;
                degree[e.b.index()] += 1; // count target as incident for undirected-like degree
            } else {
                undirected_count += 1;
                degree[e.a.index()] += 1;
                degree[e.b.index()] += 1;
            }
        }

        let max_degree = degree.iter().copied().max().unwrap_or(0);
        let avg_degree = if degree.is_empty() {
            0.0
        } else {
            (degree.iter().sum::<usize>() as f32) / (degree.len() as f32)
        };

        GraphStats {
            node_count: self.node_count(),
            edge_count: self.edge_count(),
            directed_count,
            undirected_count,
            max_degree,
            avg_degree,
        }
    }
}
