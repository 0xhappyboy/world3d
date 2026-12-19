use crate::{geom::Curve, topo::Vertex};
/// A topological edge referencing a 3D curve and two vertices.
#[derive(Debug, Clone)]
pub struct Edge {
    id: u64,
    curve: Curve,
    start: Vertex,
    end: Vertex,
}
impl Edge {
    /// Create an edge from an id, a curve, and start/end vertices.
    pub fn new(id: u64, curve: Curve, start: Vertex, end: Vertex) -> Self {
        Self { id, curve, start, end }
    }
    /// The edge id.
    pub fn id(&self) -> u64 {
        self.id
    }
    /// The curve of this edge.
    pub fn curve(&self) -> &Curve {
        &self.curve
    }
    /// The start vertex.
    pub fn start(&self) -> Vertex {
        self.start
    }
    /// The end vertex.
    pub fn end(&self) -> Vertex {
        self.end
    }
    /// Whether this edge is degenerate (start == end).
    pub fn is_degenerate(&self) -> bool {
        self.start.id() == self.end.id()
    }
}
