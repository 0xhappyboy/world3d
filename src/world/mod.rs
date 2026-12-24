pub mod create;
pub mod getter;
pub mod iter;
pub mod presets;
pub mod transform;
pub mod types;
use crate::{three_d::Object3D, unit::PhysicalUnit};
use std::collections::HashMap;
/// The single entry point of the discrete geometry world.
pub struct World {
    objects: HashMap<String, Object3D>,
    unit: PhysicalUnit,
    x: f64,
    y: f64,
    z: f64,
}
impl World {
    /// Create an empty world with the given unit and axis extents.
    pub fn new(unit: PhysicalUnit, x: f64, y: f64, z: f64) -> Self {
        Self { objects: HashMap::new(), unit, x, y, z }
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
    /// Insert an object under the given id.
    pub fn insert(&mut self, id: String, object: Object3D) -> Option<Object3D> {
        self.objects.insert(id, object)
    }
    /// Remove an object by id.
    pub fn remove(&mut self, id: &str) -> Option<Object3D> {
        self.objects.remove(id)
    }
    pub(crate) fn objects_iter(&self) -> impl Iterator<Item = (&String, &Object3D)> {
        self.objects.iter()
    }
    pub(crate) fn objects_iter_mut(&mut self) -> impl Iterator<Item = (&String, &mut Object3D)> {
        self.objects.iter_mut()
    }
    pub(crate) fn objects_get(&self, id: &str) -> Option<&Object3D> {
        self.objects.get(id)
    }
    pub(crate) fn objects_get_mut(&mut self, id: &str) -> Option<&mut Object3D> {
        self.objects.get_mut(id)
    }
    pub(crate) fn objects_len(&self) -> usize {
        self.objects.len()
    }
    pub(crate) fn objects_is_empty(&self) -> bool {
        self.objects.is_empty()
    }
}
