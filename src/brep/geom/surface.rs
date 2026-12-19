use super::Point3d;
/// A 3D surface.
#[derive(Debug, Clone)]
pub enum Surface {
    /// A plane defined by origin and normal.
    Plane { origin: Point3d, normal: Point3d },
    /// A cylinder defined by axis origin, axis direction, and radius.
    Cylinder { origin: Point3d, axis: Point3d, radius: f64 },
}
impl Surface {
    /// Evaluate a point on the surface at parameters (u, v).
    pub fn evaluate(&self, u: f64, v: f64) -> Point3d {
        match self {
            Surface::Plane { origin, normal } => {
                let x_axis = if normal.z.abs() < 0.9 { Point3d::new(0.0, 0.0, 1.0).cross(*normal) } else { Point3d::new(0.0, 1.0, 0.0).cross(*normal) };
                let y_axis = normal.cross(x_axis);
                Point3d::new(origin.x + x_axis.x * u + y_axis.x * v, origin.y + x_axis.y * u + y_axis.y * v, origin.z + x_axis.z * u + y_axis.z * v)
            }
            Surface::Cylinder { origin, axis, radius } => {
                let x_axis = if axis.z.abs() < 0.9 { Point3d::new(0.0, 0.0, 1.0).cross(*axis) } else { Point3d::new(0.0, 1.0, 0.0).cross(*axis) };
                let y_axis = axis.cross(x_axis);
                let angle = u;
                Point3d::new(origin.x + radius * (x_axis.x * angle.cos() + y_axis.x * angle.sin()), origin.y + radius * (x_axis.y * angle.cos() + y_axis.y * angle.sin()), origin.z + radius * (x_axis.z * angle.cos() + y_axis.z * angle.sin()) + v * axis.z)
            }
        }
    }
}
