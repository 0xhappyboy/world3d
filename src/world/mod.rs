pub mod cartesian;
pub mod create;
use crate::unit::PhysicalUnit;
pub use cartesian::*;
pub use create::*;
use std::collections::HashMap;
/// The single entry point of the discrete geometry world.
pub struct World {
    geometries: HashMap<String, CartesianCoordinateSet>,
    unit: PhysicalUnit,
    x: f64,
    y: f64,
    z: f64,
}
impl World {
    /// Create an empty world with the given unit and axis extents.
    pub fn new(unit: PhysicalUnit, x: f64, y: f64, z: f64) -> Self {
        Self { geometries: HashMap::new(), unit, x, y, z }
    }
    /// The world's physical unit.
    pub fn unit(&self) -> PhysicalUnit {
        self.unit
    }
    /// The world extent along X.
    pub fn x(&self) -> f64 {
        self.x
    }
    /// The world extent along Y.
    pub fn y(&self) -> f64 {
        self.y
    }
    /// The world extent along Z.
    pub fn z(&self) -> f64 {
        self.z
    }
    /// Insert a Cartesian coordinate set under the given id.
    pub fn insert(&mut self, id: String, set: CartesianCoordinateSet) -> Option<CartesianCoordinateSet> {
        self.geometries.insert(id, set)
    }
    /// Get a geometry by id.
    pub fn get(&self, id: &str) -> Option<&CartesianCoordinateSet> {
        self.geometries.get(id)
    }
    /// Remove a geometry by id.
    pub fn remove(&mut self, id: &str) -> Option<CartesianCoordinateSet> {
        self.geometries.remove(id)
    }
    /// Number of geometries in the world.
    pub fn len(&self) -> usize {
        self.geometries.len()
    }
    /// Whether the world is empty.
    pub fn is_empty(&self) -> bool {
        self.geometries.is_empty()
    }
}
