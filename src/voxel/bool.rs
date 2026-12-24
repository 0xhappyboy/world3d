use crate::voxel::CartesianCoordinateSet;
/// Boolean operation kind.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BoolOp {
    /// Union: points present in either set.
    Union,
    /// Intersection: points present in both sets.
    Intersect,
    /// Difference: points in `a` but not in `b`.
    Difference,
}
/// Return the union of two coordinate sets.
pub fn union(a: &CartesianCoordinateSet, b: &CartesianCoordinateSet) -> CartesianCoordinateSet {
    let mut result = a.clone();
    result.union(b);
    result
}
/// Apply a boolean operation to two coordinate sets, returning a new set.
pub fn apply(a: &CartesianCoordinateSet, b: &CartesianCoordinateSet, op: BoolOp) -> CartesianCoordinateSet {
    match op {
        BoolOp::Union => union(a, b),
        BoolOp::Intersect => intersect(a, b),
        BoolOp::Difference => difference(a, b),
    }
}
/// Return the intersection of two coordinate sets.
pub fn intersect(a: &CartesianCoordinateSet, b: &CartesianCoordinateSet) -> CartesianCoordinateSet {
    let mut result = a.clone();
    result.intersect(b);
    result
}
/// Return the difference `a - b`.
pub fn difference(a: &CartesianCoordinateSet, b: &CartesianCoordinateSet) -> CartesianCoordinateSet {
    let mut result = a.clone();
    result.difference(b);
    result
}
