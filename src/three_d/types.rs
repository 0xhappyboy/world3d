use crate::{
    brep::Solid,
    three_d::{brep_to_voxels, voxels_to_brep},
    voxel::CartesianCoordinateSet,
    world::types::Object3DType,
};
/// A 3D object with dual representation: voxel + B-rep.
#[derive(Debug, Clone)]
pub struct Object3D {
    voxels: CartesianCoordinateSet,
    brep: Option<Solid>,
    object_type: Object3DType,
}
impl Object3D {
    /// Create from voxels only.
    pub fn from_voxels(voxels: CartesianCoordinateSet) -> Self {
        let brep = voxels_to_brep(&voxels);
        Self { voxels, brep: Some(brep), object_type: Object3DType::Voxel }
    }
    /// Create from B-rep only.
    pub fn from_brep(brep: Solid) -> Self {
        let voxels = brep_to_voxels(&brep);
        Self { voxels, brep: Some(brep), object_type: Object3DType::Topo }
    }
    /// Create with both representations.
    pub fn new(voxels: CartesianCoordinateSet, brep: Solid) -> Self {
        Self { voxels, brep: Some(brep), object_type: Object3DType::Voxel }
    }
    /// Voxel data of this object.
    pub fn voxels(&self) -> &CartesianCoordinateSet {
        &self.voxels
    }
    /// Mutable voxel data.
    pub fn voxels_mut(&mut self) -> &mut CartesianCoordinateSet {
        &mut self.voxels
    }
    /// Set voxel data.
    pub fn set_voxels(&mut self, voxels: CartesianCoordinateSet) {
        self.voxels = voxels;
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
    /// The object type tag.
    pub fn object_type(&self) -> Object3DType {
        self.object_type
    }
    /// Set the object type tag.
    pub fn set_object_type(&mut self, object_type: Object3DType) {
        self.object_type = object_type;
    }
    /// Convert this object to voxel representation.
    pub fn to_voxels(&mut self) {
        if let Some(brep) = self.brep.take() {
            self.voxels = brep_to_voxels(&brep);
        }
        self.object_type = Object3DType::Voxel;
    }
    /// Convert this object to topo representation.
    pub fn to_topo(&mut self) {
        self.brep = Some(voxels_to_brep(&self.voxels));
        self.object_type = Object3DType::Topo;
    }
}
