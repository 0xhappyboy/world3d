use crate::{
    brep::{Curve, Edge, Face, Point3d, Shell, Solid, Surface, Vertex, Wire},
    voxel::{CartesianCoordinateSet, CartesianPoint},
    world::{Object3D, World},
};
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
    /// Create a box solid from min/max corners and insert it under `id`.
    pub fn create_box_solid(&mut self, id: String, min: Point3d, max: Point3d) -> Solid {
        let v0 = Vertex::new(1, min);
        let v1 = Vertex::new(2, Point3d::new(max.x, min.y, min.z));
        let v2 = Vertex::new(3, Point3d::new(max.x, max.y, min.z));
        let v3 = Vertex::new(4, Point3d::new(min.x, max.y, min.z));
        let v4 = Vertex::new(5, Point3d::new(min.x, min.y, max.z));
        let v5 = Vertex::new(6, Point3d::new(max.x, min.y, max.z));
        let v6 = Vertex::new(7, max);
        let v7 = Vertex::new(8, Point3d::new(min.x, max.y, max.z));
        let e0 = Edge::new(1, Curve::Line { start: v0.point(), end: v1.point() }, v0, v1);
        let e1 = Edge::new(2, Curve::Line { start: v1.point(), end: v2.point() }, v1, v2);
        let e2 = Edge::new(3, Curve::Line { start: v2.point(), end: v3.point() }, v2, v3);
        let e3 = Edge::new(4, Curve::Line { start: v3.point(), end: v0.point() }, v3, v0);
        let e4 = Edge::new(5, Curve::Line { start: v4.point(), end: v5.point() }, v4, v5);
        let e5 = Edge::new(6, Curve::Line { start: v5.point(), end: v6.point() }, v5, v6);
        let e6 = Edge::new(7, Curve::Line { start: v6.point(), end: v7.point() }, v6, v7);
        let e7 = Edge::new(8, Curve::Line { start: v7.point(), end: v4.point() }, v7, v4);
        let e8 = Edge::new(9, Curve::Line { start: v0.point(), end: v4.point() }, v0, v4);
        let e9 = Edge::new(10, Curve::Line { start: v1.point(), end: v5.point() }, v1, v5);
        let e10 = Edge::new(11, Curve::Line { start: v2.point(), end: v6.point() }, v2, v6);
        let e11 = Edge::new(12, Curve::Line { start: v3.point(), end: v7.point() }, v3, v7);
        let mut bottom = Wire::new(1);
        bottom.add_edge(e0.clone());
        bottom.add_edge(e1.clone());
        bottom.add_edge(e2.clone());
        bottom.add_edge(e3.clone());
        let mut top = Wire::new(2);
        top.add_edge(e4.clone());
        top.add_edge(e5.clone());
        top.add_edge(e6.clone());
        top.add_edge(e7.clone());
        let mut front = Wire::new(3);
        front.add_edge(e8.clone());
        front.add_edge(e4.clone());
        front.add_edge(e9.clone());
        front.add_edge(e0.clone());
        let mut back = Wire::new(4);
        back.add_edge(e10.clone());
        back.add_edge(e6.clone());
        back.add_edge(e11.clone());
        back.add_edge(e2.clone());
        let mut left = Wire::new(5);
        left.add_edge(e3.clone());
        left.add_edge(e11.clone());
        left.add_edge(e7.clone());
        left.add_edge(e8.clone());
        let mut right = Wire::new(6);
        right.add_edge(e1.clone());
        right.add_edge(e10.clone());
        right.add_edge(e5.clone());
        right.add_edge(e9.clone());
        let f_bottom = Face::new(1, Surface::Plane { origin: min, normal: Point3d::new(0.0, 0.0, -1.0) }, bottom);
        let f_top = Face::new(2, Surface::Plane { origin: max, normal: Point3d::new(0.0, 0.0, 1.0) }, top);
        let f_front = Face::new(3, Surface::Plane { origin: min, normal: Point3d::new(0.0, -1.0, 0.0) }, front);
        let f_back = Face::new(4, Surface::Plane { origin: max, normal: Point3d::new(0.0, 1.0, 0.0) }, back);
        let f_left = Face::new(5, Surface::Plane { origin: min, normal: Point3d::new(-1.0, 0.0, 0.0) }, left);
        let f_right = Face::new(6, Surface::Plane { origin: max, normal: Point3d::new(1.0, 0.0, 0.0) }, right);
        let mut shell = Shell::new(1);
        shell.add_face(f_bottom);
        shell.add_face(f_top);
        shell.add_face(f_front);
        shell.add_face(f_back);
        shell.add_face(f_left);
        shell.add_face(f_right);
        let solid = Solid::new(1, shell);
        self.insert(id, Object3D::from_brep(solid.clone()));
        solid
    }
}
