use crate::voxel::CartesianCoordinateSet;
/// Return the union of two coordinate sets.
pub fn union(a: &CartesianCoordinateSet, b: &CartesianCoordinateSet) -> CartesianCoordinateSet {
    let mut result = a.clone();
    result.union(b);
    result
}
