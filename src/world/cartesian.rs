use std::collections::HashSet;
/// A point (or vector) in 3D Cartesian integer-lattice space.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct CartesianPoint {
    pub x: i64,
    pub y: i64,
    pub z: i64,
}
impl CartesianPoint {
    /// Create a new point.
    pub fn new(x: i64, y: i64, z: i64) -> Self {
        Self { x, y, z }
    }
    /// The origin (0, 0, 0).
    pub fn origin() -> Self {
        Self::new(0, 0, 0)
    }
    /// Add two points component-wise.
    pub fn add(self, other: Self) -> Self {
        Self::new(self.x + other.x, self.y + other.y, self.z + other.z)
    }
    /// Subtract two points component-wise.
    pub fn sub(self, other: Self) -> Self {
        Self::new(self.x - other.x, self.y - other.y, self.z - other.z)
    }
    /// Negate the point component-wise.
    pub fn neg(self) -> Self {
        Self::new(-self.x, -self.y, -self.z)
    }
    /// Scale by an integer factor.
    pub fn scale(self, k: i64) -> Self {
        Self::new(self.x * k, self.y * k, self.z * k)
    }
    /// Dot product.
    pub fn dot(self, other: Self) -> i64 {
        self.x * other.x + self.y * other.y + self.z * other.z
    }
    /// Cross product.
    pub fn cross(self, other: Self) -> Self {
        Self::new(self.y * other.z - self.z * other.y, self.z * other.x - self.x * other.z, self.x * other.y - self.y * other.x)
    }
    /// Squared Euclidean length.
    pub fn length_squared(self) -> i64 {
        self.dot(self)
    }
    /// Euclidean length as f64.
    pub fn length(self) -> f64 {
        (self.length_squared() as f64).sqrt()
    }
    /// Squared Euclidean distance to another point.
    pub fn distance_squared(self, other: Self) -> i64 {
        self.sub(other).length_squared()
    }
    /// Euclidean distance to another point as f64.
    pub fn distance(self, other: Self) -> f64 {
        self.sub(other).length()
    }
    /// Manhattan (L1) distance to another point.
    pub fn manhattan_distance(self, other: Self) -> i64 {
        (self.x - other.x).abs() + (self.y - other.y).abs() + (self.z - other.z).abs()
    }
    /// Chebyshev (L∞) distance to another point.
    pub fn chebyshev_distance(self, other: Self) -> i64 {
        (self.x - other.x).abs().max((self.y - other.y).abs()).max((self.z - other.z).abs())
    }
    /// Component-wise equality.
    pub fn equals(self, other: Self) -> bool {
        self == other
    }
    /// Component-wise minimum.
    pub fn min(self, other: Self) -> Self {
        Self::new(self.x.min(other.x), self.y.min(other.y), self.z.min(other.z))
    }
    /// Component-wise maximum.
    pub fn max(self, other: Self) -> Self {
        Self::new(self.x.max(other.x), self.y.max(other.y), self.z.max(other.z))
    }
    /// Component-wise absolute value.
    pub fn abs(self) -> Self {
        Self::new(self.x.abs(), self.y.abs(), self.z.abs())
    }
}
/// A container of 3D Cartesian integer-lattice points.
#[derive(Debug, Clone, Default)]
pub struct CartesianCoordinateSet {
    points: HashSet<CartesianPoint>,
}
impl CartesianCoordinateSet {
    /// Create an empty set.
    pub fn new() -> Self {
        Self { points: HashSet::new() }
    }
    /// Insert a point. Returns true if it was newly inserted.
    pub fn insert(&mut self, p: CartesianPoint) -> bool {
        self.points.insert(p)
    }
    /// Remove a point. Returns true if it was present.
    pub fn remove(&mut self, p: &CartesianPoint) -> bool {
        self.points.remove(p)
    }
    /// Whether the set contains a point.
    pub fn contains(&self, p: &CartesianPoint) -> bool {
        self.points.contains(p)
    }
    /// Number of points in the set.
    pub fn len(&self) -> usize {
        self.points.len()
    }
    /// Whether the set is empty.
    pub fn is_empty(&self) -> bool {
        self.points.is_empty()
    }
    /// Iterate over all points.
    pub fn iter(&self) -> impl Iterator<Item = &CartesianPoint> {
        self.points.iter()
    }
    /// Union with another set (in place).
    pub fn union(&mut self, other: &CartesianCoordinateSet) {
        self.points.extend(other.points.iter().copied());
    }
    /// Intersection with another set (in place).
    pub fn intersect(&mut self, other: &CartesianCoordinateSet) {
        self.points.retain(|p| other.points.contains(p));
    }
    /// Difference with another set (in place): remove points present in `other`.
    pub fn difference(&mut self, other: &CartesianCoordinateSet) {
        self.points.retain(|p| !other.points.contains(p));
    }
    /// Whether every point in this set is also in `other`.
    pub fn is_subset_of(&self, other: &CartesianCoordinateSet) -> bool {
        self.points.iter().all(|p| other.points.contains(p))
    }
    /// Axis-aligned bounding box of the set, as `(min, max)`.
    pub fn bounds(&self) -> Option<(CartesianPoint, CartesianPoint)> {
        let mut iter = self.points.iter();
        let first = *iter.next()?;
        let mut min = first;
        let mut max = first;
        for &p in iter {
            min = min.min(p);
            max = max.max(p);
        }
        Some((min, max))
    }
    /// Centroid of the set as f64 coordinates.
    pub fn centroid(&self) -> Option<(f64, f64, f64)> {
        if self.points.is_empty() {
            return None;
        }
        let mut sx = 0i64;
        let mut sy = 0i64;
        let mut sz = 0i64;
        for p in &self.points {
            sx += p.x;
            sy += p.y;
            sz += p.z;
        }
        let n = self.points.len() as f64;
        Some((sx as f64 / n, sy as f64 / n, sz as f64 / n))
    }
    /// Translate every point by `offset` (in place).
    pub fn translate(&mut self, offset: CartesianPoint) {
        self.points = self.points.iter().map(|&p| p.add(offset)).collect();
    }
    /// Scale every point by an integer factor (in place).
    pub fn scale(&mut self, k: i64) {
        self.points = self.points.iter().map(|&p| p.scale(k)).collect();
    }
}
