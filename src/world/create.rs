use crate::voxel::{CartesianCoordinateSet, CartesianPoint};
use crate::world::{Object3D, World};
/// Unit cube: 1×1×1 voxel at the origin.
pub const UNIT_CUBE_MIN: CartesianPoint = CartesianPoint { x: 0, y: 0, z: 0 };
pub const UNIT_CUBE_MAX: CartesianPoint = CartesianPoint { x: 1, y: 1, z: 1 };
/// Default box: 10×10×10 voxels at the origin.
pub const DEFAULT_BOX_MIN: CartesianPoint = CartesianPoint { x: 0, y: 0, z: 0 };
pub const DEFAULT_BOX_MAX: CartesianPoint = CartesianPoint { x: 10, y: 10, z: 10 };
/// Large box: 100×100×100 voxels at the origin.
pub const LARGE_BOX_MIN: CartesianPoint = CartesianPoint { x: 0, y: 0, z: 0 };
pub const LARGE_BOX_MAX: CartesianPoint = CartesianPoint { x: 100, y: 100, z: 100 };
/// Flat plate: 10×10×1 voxels at the origin.
pub const PLATE_MIN: CartesianPoint = CartesianPoint { x: 0, y: 0, z: 0 };
pub const PLATE_MAX: CartesianPoint = CartesianPoint { x: 10, y: 10, z: 1 };
/// Tall column: 1×1×10 voxels at the origin.
pub const COLUMN_MIN: CartesianPoint = CartesianPoint { x: 0, y: 0, z: 0 };
pub const COLUMN_MAX: CartesianPoint = CartesianPoint { x: 1, y: 1, z: 10 };
impl World {
    /// Create an axis-aligned box geometry from integer-lattice bounds and insert it under `id`.
    pub fn create_box(&mut self, id: String, min: CartesianPoint, max: CartesianPoint) -> CartesianCoordinateSet {
        let mut set = CartesianCoordinateSet::new();
        if min.x < max.x && min.y < max.y && min.z < max.z {
            for x in min.x..max.x {
                for y in min.y..max.y {
                    for z in min.z..max.z {
                        set.insert(CartesianPoint::new(x, y, z));
                    }
                }
            }
        }
        self.insert(id, Object3D::from_voxels(set.clone()));
        set
    }
    /// Create the preset unit cube and insert it under `id`.
    pub fn create_unit_cube(&mut self, id: String) -> CartesianCoordinateSet {
        self.create_box(id, UNIT_CUBE_MIN, UNIT_CUBE_MAX)
    }
    /// Create the preset default box (10×10×10) and insert it under `id`.
    pub fn create_default_box(&mut self, id: String) -> CartesianCoordinateSet {
        self.create_box(id, DEFAULT_BOX_MIN, DEFAULT_BOX_MAX)
    }
    /// Create the preset large box (100×100×100) and insert it under `id`.
    pub fn create_large_box(&mut self, id: String) -> CartesianCoordinateSet {
        self.create_box(id, LARGE_BOX_MIN, LARGE_BOX_MAX)
    }
    /// Create the preset flat plate (10×10×1) and insert it under `id`.
    pub fn create_plate(&mut self, id: String) -> CartesianCoordinateSet {
        self.create_box(id, PLATE_MIN, PLATE_MAX)
    }
    /// Create the preset tall column (1×1×10) and insert it under `id`.
    pub fn create_column(&mut self, id: String) -> CartesianCoordinateSet {
        self.create_box(id, COLUMN_MIN, COLUMN_MAX)
    }
}
