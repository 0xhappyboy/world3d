use super::Edge;
/// An ordered sequence of edges forming a wire.
#[derive(Debug, Clone, Default)]
pub struct Wire {
    id: u64,
    edges: Vec<Edge>,
}
impl Wire {
    /// Create an empty wire with the given id.
    pub fn new(id: u64) -> Self {
        Self { id, edges: Vec::new() }
    }
    /// The wire id.
    pub fn id(&self) -> u64 {
        self.id
    }
    /// Append an edge to the wire.
    pub fn add_edge(&mut self, edge: Edge) {
        self.edges.push(edge);
    }
    /// All edges in order.
    pub fn edges(&self) -> &[Edge] {
        &self.edges
    }
    /// Number of edges in the wire.
    pub fn len(&self) -> usize {
        self.edges.len()
    }
    /// Whether the wire has no edges.
    pub fn is_empty(&self) -> bool {
        self.edges.is_empty()
    }
    /// Whether the wire is closed (last end == first start).
    pub fn is_closed(&self) -> bool {
        if self.edges.len() < 2 {
            return false;
        }
        let first = self.edges.first().unwrap().start().id();
        let last = self.edges.last().unwrap().end().id();
        first == last
    }
}
