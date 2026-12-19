use super::Wire;
use crate::geom::Surface;
/// A topological face referencing a surface and boundary wires.
#[derive(Debug, Clone)]
pub struct Face {
    id: u64,
    surface: Surface,
    outer_wire: Wire,
    inner_wires: Vec<Wire>,
}
impl Face {
    /// Create a face from an id, a surface, and an outer wire.
    pub fn new(id: u64, surface: Surface, outer_wire: Wire) -> Self {
        Self { id, surface, outer_wire, inner_wires: Vec::new() }
    }
    /// The face id.
    pub fn id(&self) -> u64 {
        self.id
    }
    /// The surface of this face.
    pub fn surface(&self) -> &Surface {
        &self.surface
    }
    /// The outer boundary wire.
    pub fn outer_wire(&self) -> &Wire {
        &self.outer_wire
    }
    /// Add an inner (hole) wire.
    pub fn add_inner_wire(&mut self, wire: Wire) {
        self.inner_wires.push(wire);
    }
    /// All inner wires.
    pub fn inner_wires(&self) -> &[Wire] {
        &self.inner_wires
    }
}
