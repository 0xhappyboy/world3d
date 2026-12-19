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
