use crate::geom::Point3d;
/// A topological vertex referencing a 3D point.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Vertex {
    id: u64,
    point: Point3d,
}
impl Vertex {
    /// Create a vertex from an id and a point.
    pub fn new(id: u64, point: Point3d) -> Self {
        Self { id, point }
    }
    /// The vertex id.
    pub fn id(&self) -> u64 {
        self.id
    }
    /// The 3D point of this vertex.
    pub fn point(&self) -> Point3d {
        self.point
    }
    /// Update the point of this vertex.
    pub fn set_point(&mut self, point: Point3d) {
        self.point = point;
    }
}
