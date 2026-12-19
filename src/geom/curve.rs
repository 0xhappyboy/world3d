use super::Point3d;
/// A 3D curve.
#[derive(Debug, Clone)]
pub enum Curve {
    /// A straight line segment.
    Line { start: Point3d, end: Point3d },
    /// A circular arc.
    Arc { center: Point3d, radius: f64, start_angle: f64, end_angle: f64 },
}
impl Curve {
    /// Evaluate a point on the curve at parameter t in [0, 1].
    pub fn evaluate(&self, t: f64) -> Point3d {
        match self {
            Curve::Line { start, end } => Point3d::new(start.x + (end.x - start.x) * t, start.y + (end.y - start.y) * t, start.z + (end.z - start.z) * t),
            Curve::Arc { center, radius, start_angle, end_angle } => {
                let angle = start_angle + (end_angle - start_angle) * t;
                Point3d::new(center.x + radius * angle.cos(), center.y + radius * angle.sin(), center.z)
            }
        }
    }
}
