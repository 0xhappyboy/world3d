use crate::{bool::op::BoolOp, world::CartesianCoordinateSet};
pub mod difference;
pub mod intersect;
pub mod op;
pub mod union;
/// Apply a boolean operation to two coordinate sets, returning a new set.
pub fn apply(a: &CartesianCoordinateSet, b: &CartesianCoordinateSet, op: BoolOp) -> CartesianCoordinateSet {
    match op {
        BoolOp::Union => union::union(a, b),
        BoolOp::Intersect => intersect::intersect(a, b),
        BoolOp::Difference => difference::difference(a, b),
    }
}
