use crate::world::CartesianCoordinateSet;
/// Return the difference `a - b`.
pub fn difference(a: &CartesianCoordinateSet, b: &CartesianCoordinateSet) -> CartesianCoordinateSet {
    let mut result = a.clone();
    result.difference(b);
    result
}
