use crate::voxel::CartesianCoordinateSet;
/// Return the intersection of two coordinate sets.
pub fn intersect(a: &CartesianCoordinateSet, b: &CartesianCoordinateSet) -> CartesianCoordinateSet {
    let mut result = a.clone();
    result.intersect(b);
    result
}
