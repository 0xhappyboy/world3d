pub mod cartesian;
pub mod create;
pub mod topo_create;
use crate::topo::Solid;
use crate::unit::PhysicalUnit;
pub use cartesian::*;
pub use create::*;
use std::collections::HashMap;
/// A 3D object with dual representation: voxel + B-rep.
#[derive(Debug, Clone)]
pub struct Object3D {
    voxels: CartesianCoordinateSet,
    brep: Option<Solid>,
}
impl Object3D {
    /// Create from voxels only.
    pub fn from_voxels(voxels: CartesianCoordinateSet) -> Self {
        Self { voxels, brep: None }
    }
    /// Create from B-rep only.
    pub fn from_brep(brep: Solid) -> Self {
        Self { voxels: CartesianCoordinateSet::new(), brep: Some(brep) }
    }
    /// Create with both representations.
    pub fn new(voxels: CartesianCoordinateSet, brep: Solid) -> Self {
        Self { voxels, brep: Some(brep) }
    }
    /// Voxel data of this object.
    pub fn voxels(&self) -> &CartesianCoordinateSet {
        &self.voxels
    }
    /// Mutable voxel data.
    pub fn voxels_mut(&mut self) -> &mut CartesianCoordinateSet {
        &mut self.voxels
    }
    /// B-rep data of this object, if present.
    pub fn brep(&self) -> Option<&Solid> {
        self.brep.as_ref()
    }
    /// Mutable B-rep data, if present.
    pub fn brep_mut(&mut self) -> Option<&mut Solid> {
        self.brep.as_mut()
    }
    /// Set B-rep data.
    pub fn set_brep(&mut self, brep: Solid) {
        self.brep = Some(brep);
    }
    /// Whether this object has B-rep data.
    pub fn has_brep(&self) -> bool {
        self.brep.is_some()
    }
}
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
    /// Get an object by id.
    pub fn get(&self, id: &str) -> Option<&Object3D> {
        self.objects.get(id)
    }
    /// Get a mutable object by id.
    pub fn get_mut(&mut self, id: &str) -> Option<&mut Object3D> {
        self.objects.get_mut(id)
    }
    /// Remove an object by id.
    pub fn remove(&mut self, id: &str) -> Option<Object3D> {
        self.objects.remove(id)
    }
    /// Number of objects in the world.
    pub fn len(&self) -> usize {
        self.objects.len()
    }
    /// Whether the world is empty.
    pub fn is_empty(&self) -> bool {
        self.objects.is_empty()
    }
}
