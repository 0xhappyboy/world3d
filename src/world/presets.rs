use crate::{
    brep::{Curve, Edge, Face, Point3d, Shell, Solid, Surface, Vertex, Wire},
    voxel::{CartesianCoordinateSet, CartesianPoint},
    world::World,
};
/// Unit cube: 1×1×1 voxel at the origin.
pub const UNIT_CUBE_MIN: CartesianPoint = CartesianPoint { x: 0, y: 0, z: 0 };
pub const UNIT_CUBE_MAX: CartesianPoint = CartesianPoint { x: 1, y: 1, z: 1 };
/// Default box: 10×10×10 voxels at the origin.
pub const DEFAULT_BOX_MIN: CartesianPoint = CartesianPoint { x: 0, y: 0, z: 0 };
pub const DEFAULT_BOX_MAX: CartesianPoint = CartesianPoint { x: 10, y: 10, z: 10 };
/// Large box: 100×100×100 voxels at the origin.
pub const LARGE_BOX_MIN: CartesianPoint = CartesianPoint { x: 0, y: 0, z: 0 };
pub const LARGE_BOX_MAX: CartesianPoint = CartesianPoint { x: 100, y: 100, z: 100 };
/// Flat plate: 10×10×1 voxels at the origin.
pub const PLATE_MIN: CartesianPoint = CartesianPoint { x: 0, y: 0, z: 0 };
pub const PLATE_MAX: CartesianPoint = CartesianPoint { x: 10, y: 10, z: 1 };
/// Tall column: 1×1×10 voxels at the origin.
pub const COLUMN_MIN: CartesianPoint = CartesianPoint { x: 0, y: 0, z: 0 };
pub const COLUMN_MAX: CartesianPoint = CartesianPoint { x: 1, y: 1, z: 10 };
/// Topo unit cube: 1×1×1 at the origin.
pub const TOPO_UNIT_CUBE_MIN: Point3d = Point3d { x: 0.0, y: 0.0, z: 0.0 };
pub const TOPO_UNIT_CUBE_MAX: Point3d = Point3d { x: 1.0, y: 1.0, z: 1.0 };
/// Topo default box: 10×10×10 at the origin.
pub const TOPO_DEFAULT_BOX_MIN: Point3d = Point3d { x: 0.0, y: 0.0, z: 0.0 };
pub const TOPO_DEFAULT_BOX_MAX: Point3d = Point3d { x: 10.0, y: 10.0, z: 10.0 };
/// Topo large box: 100×100×100 at the origin.
pub const TOPO_LARGE_BOX_MIN: Point3d = Point3d { x: 0.0, y: 0.0, z: 0.0 };
pub const TOPO_LARGE_BOX_MAX: Point3d = Point3d { x: 100.0, y: 100.0, z: 100.0 };
/// Topo flat plate: 10×10×1 at the origin.
pub const TOPO_PLATE_MIN: Point3d = Point3d { x: 0.0, y: 0.0, z: 0.0 };
pub const TOPO_PLATE_MAX: Point3d = Point3d { x: 10.0, y: 10.0, z: 1.0 };
/// Topo tall column: 1×1×10 at the origin.
pub const TOPO_COLUMN_MIN: Point3d = Point3d { x: 0.0, y: 0.0, z: 0.0 };
pub const TOPO_COLUMN_MAX: Point3d = Point3d { x: 1.0, y: 1.0, z: 10.0 };
/// Create the preset unit cube and insert it under `id`.
pub fn create_unit_cube(world: &mut World, id: String) -> CartesianCoordinateSet {
    world.create_box(id, UNIT_CUBE_MIN, UNIT_CUBE_MAX)
}
/// Create the preset default box (10×10×10) and insert it under `id`.
pub fn create_default_box(world: &mut World, id: String) -> CartesianCoordinateSet {
    world.create_box(id, DEFAULT_BOX_MIN, DEFAULT_BOX_MAX)
}
/// Create the preset large box (100×100×100) and insert it under `id`.
pub fn create_large_box(world: &mut World, id: String) -> CartesianCoordinateSet {
    world.create_box(id, LARGE_BOX_MIN, LARGE_BOX_MAX)
}
/// Create the preset flat plate (10×10×1) and insert it under `id`.
pub fn create_plate(world: &mut World, id: String) -> CartesianCoordinateSet {
    world.create_box(id, PLATE_MIN, PLATE_MAX)
}
/// Create the preset tall column (1×1×10) and insert it under `id`.
pub fn create_column(world: &mut World, id: String) -> CartesianCoordinateSet {
    world.create_box(id, COLUMN_MIN, COLUMN_MAX)
}
/// Create the preset topo unit cube and insert it under `id`.
pub fn create_topo_unit_cube(world: &mut World, id: String) -> Solid {
    world.create_box_solid(id, TOPO_UNIT_CUBE_MIN, TOPO_UNIT_CUBE_MAX)
}
/// Create the preset topo default box (10×10×10) and insert it under `id`.
pub fn create_topo_default_box(world: &mut World, id: String) -> Solid {
    world.create_box_solid(id, TOPO_DEFAULT_BOX_MIN, TOPO_DEFAULT_BOX_MAX)
}
/// Create the preset topo large box (100×100×100) and insert it under `id`.
pub fn create_topo_large_box(world: &mut World, id: String) -> Solid {
    world.create_box_solid(id, TOPO_LARGE_BOX_MIN, TOPO_LARGE_BOX_MAX)
}
/// Create the preset topo flat plate (10×10×1) and insert it under `id`.
pub fn create_topo_plate(world: &mut World, id: String) -> Solid {
    world.create_box_solid(id, TOPO_PLATE_MIN, TOPO_PLATE_MAX)
}
/// Create the preset topo tall column (1×1×10) and insert it under `id`.
pub fn create_topo_column(world: &mut World, id: String) -> Solid {
    world.create_box_solid(id, TOPO_COLUMN_MIN, TOPO_COLUMN_MAX)
}
/// Create a topo L-shaped bracket and insert it under `id`.
pub fn create_topo_l_bracket(world: &mut World, id: String) -> Solid {
    let mut solid = build_box_solid(1, Point3d::new(0.0, 0.0, 0.0), Point3d::new(6.0, 2.0, 2.0));
    let base_id = solid.id();
    let mut vertical = build_box_solid(2, Point3d::new(0.0, 0.0, 0.0), Point3d::new(2.0, 2.0, 6.0));
    merge_solids(&mut solid, &vertical);
    world.insert(id, crate::three_d::Object3D::from_brep(solid.clone()));
    solid
}
/// Create a topo stepped pyramid and insert it under `id`.
pub fn create_topo_stepped_pyramid(world: &mut World, id: String) -> Solid {
    let mut solid = build_box_solid(1, Point3d::new(0.0, 0.0, 0.0), Point3d::new(8.0, 8.0, 2.0));
    let mut level2 = build_box_solid(2, Point3d::new(2.0, 2.0, 2.0), Point3d::new(6.0, 6.0, 4.0));
    let mut level3 = build_box_solid(3, Point3d::new(3.0, 3.0, 4.0), Point3d::new(5.0, 5.0, 6.0));
    merge_solids(&mut solid, &level2);
    merge_solids(&mut solid, &level3);
    world.insert(id, crate::three_d::Object3D::from_brep(solid.clone()));
    solid
}
/// Create a topo cylinder with arc edges and insert it under `id`.
pub fn create_topo_cylinder(world: &mut World, id: String) -> Solid {
    let segments = 16;
    let radius = 3.0;
    let height = 8.0;
    let mut bottom = Wire::new(1);
    let mut top = Wire::new(2);
    let mut side_faces: Vec<Face> = Vec::new();
    for i in 0..segments {
        let a0 = 2.0 * std::f64::consts::PI * i as f64 / segments as f64;
        let a1 = 2.0 * std::f64::consts::PI * (i + 1) as f64 / segments as f64;
        let p0 = Point3d::new(radius * a0.cos(), radius * a0.sin(), 0.0);
        let p1 = Point3d::new(radius * a1.cos(), radius * a1.sin(), 0.0);
        let p2 = Point3d::new(radius * a1.cos(), radius * a1.sin(), height);
        let p3 = Point3d::new(radius * a0.cos(), radius * a0.sin(), height);
        let v0 = Vertex::new(i as u64 * 4 + 1, p0);
        let v1 = Vertex::new(i as u64 * 4 + 2, p1);
        let v2 = Vertex::new(i as u64 * 4 + 3, p2);
        let v3 = Vertex::new(i as u64 * 4 + 4, p3);
        let e_bottom = Edge::new(i as u64 * 4 + 1, Curve::Line { start: p0, end: p1 }, v0, v1);
        let e_side = Edge::new(i as u64 * 4 + 2, Curve::Line { start: p1, end: p2 }, v1, v2);
        let e_top = Edge::new(i as u64 * 4 + 3, Curve::Line { start: p2, end: p3 }, v2, v3);
        let e_side2 = Edge::new(i as u64 * 4 + 4, Curve::Line { start: p3, end: p0 }, v3, v0);
        bottom.add_edge(e_bottom.clone());
        top.add_edge(e_top.clone());
        let mut wire = Wire::new(i as u64 + 10);
        wire.add_edge(e_bottom);
        wire.add_edge(e_side);
        wire.add_edge(e_top);
        wire.add_edge(e_side2);
        let face = Face::new(i as u64 + 10, Surface::Cylinder { origin: Point3d::new(0.0, 0.0, 0.0), axis: Point3d::new(0.0, 0.0, 1.0), radius }, wire);
        side_faces.push(face);
    }
    let f_bottom = Face::new(1, Surface::Plane { origin: Point3d::new(0.0, 0.0, 0.0), normal: Point3d::new(0.0, 0.0, -1.0) }, bottom);
    let f_top = Face::new(2, Surface::Plane { origin: Point3d::new(0.0, 0.0, height), normal: Point3d::new(0.0, 0.0, 1.0) }, top);
    let mut shell = Shell::new(1);
    shell.add_face(f_bottom);
    shell.add_face(f_top);
    for f in side_faces {
        shell.add_face(f);
    }
    let solid = Solid::new(1, shell);
    world.insert(id, crate::three_d::Object3D::from_brep(solid.clone()));
    solid
}
fn merge_solids(target: &mut Solid, source: &Solid) {
    let mut new_shell = target.outer_shell().clone();
    for face in source.outer_shell().faces() {
        new_shell.add_face(face.clone());
    }
    *target = Solid::new(target.id(), new_shell);
}
fn build_box_solid(id: u64, min: Point3d, max: Point3d) -> Solid {
    let v0 = Vertex::new(id * 100 + 1, min);
    let v1 = Vertex::new(id * 100 + 2, Point3d::new(max.x, min.y, min.z));
    let v2 = Vertex::new(id * 100 + 3, Point3d::new(max.x, max.y, min.z));
    let v3 = Vertex::new(id * 100 + 4, Point3d::new(min.x, max.y, min.z));
    let v4 = Vertex::new(id * 100 + 5, Point3d::new(min.x, min.y, max.z));
    let v5 = Vertex::new(id * 100 + 6, Point3d::new(max.x, min.y, max.z));
    let v6 = Vertex::new(id * 100 + 7, max);
    let v7 = Vertex::new(id * 100 + 8, Point3d::new(min.x, max.y, max.z));
    let e0 = Edge::new(id * 100 + 1, Curve::Line { start: v0.point(), end: v1.point() }, v0, v1);
    let e1 = Edge::new(id * 100 + 2, Curve::Line { start: v1.point(), end: v2.point() }, v1, v2);
    let e2 = Edge::new(id * 100 + 3, Curve::Line { start: v2.point(), end: v3.point() }, v2, v3);
    let e3 = Edge::new(id * 100 + 4, Curve::Line { start: v3.point(), end: v0.point() }, v3, v0);
    let e4 = Edge::new(id * 100 + 5, Curve::Line { start: v4.point(), end: v5.point() }, v4, v5);
    let e5 = Edge::new(id * 100 + 6, Curve::Line { start: v5.point(), end: v6.point() }, v5, v6);
    let e6 = Edge::new(id * 100 + 7, Curve::Line { start: v6.point(), end: v7.point() }, v6, v7);
    let e7 = Edge::new(id * 100 + 8, Curve::Line { start: v7.point(), end: v4.point() }, v7, v4);
    let e8 = Edge::new(id * 100 + 9, Curve::Line { start: v0.point(), end: v4.point() }, v0, v4);
    let e9 = Edge::new(id * 100 + 10, Curve::Line { start: v1.point(), end: v5.point() }, v1, v5);
    let e10 = Edge::new(id * 100 + 11, Curve::Line { start: v2.point(), end: v6.point() }, v2, v6);
    let e11 = Edge::new(id * 100 + 12, Curve::Line { start: v3.point(), end: v7.point() }, v3, v7);
    let mut bottom = Wire::new(id * 10 + 1);
    bottom.add_edge(e0.clone());
    bottom.add_edge(e1.clone());
    bottom.add_edge(e2.clone());
    bottom.add_edge(e3.clone());
    let mut top = Wire::new(id * 10 + 2);
    top.add_edge(e4.clone());
    top.add_edge(e5.clone());
    top.add_edge(e6.clone());
    top.add_edge(e7.clone());
    let mut front = Wire::new(id * 10 + 3);
    front.add_edge(e8.clone());
    front.add_edge(e4.clone());
    front.add_edge(e9.clone());
    front.add_edge(e0.clone());
    let mut back = Wire::new(id * 10 + 4);
    back.add_edge(e10.clone());
    back.add_edge(e6.clone());
    back.add_edge(e11.clone());
    back.add_edge(e2.clone());
    let mut left = Wire::new(id * 10 + 5);
    left.add_edge(e3.clone());
    left.add_edge(e11.clone());
    left.add_edge(e7.clone());
    left.add_edge(e8.clone());
    let mut right = Wire::new(id * 10 + 6);
    right.add_edge(e1.clone());
    right.add_edge(e10.clone());
    right.add_edge(e5.clone());
    right.add_edge(e9.clone());
    let f_bottom = Face::new(id * 10 + 1, Surface::Plane { origin: min, normal: Point3d::new(0.0, 0.0, -1.0) }, bottom);
    let f_top = Face::new(id * 10 + 2, Surface::Plane { origin: max, normal: Point3d::new(0.0, 0.0, 1.0) }, top);
    let f_front = Face::new(id * 10 + 3, Surface::Plane { origin: min, normal: Point3d::new(0.0, -1.0, 0.0) }, front);
    let f_back = Face::new(id * 10 + 4, Surface::Plane { origin: max, normal: Point3d::new(0.0, 1.0, 0.0) }, back);
    let f_left = Face::new(id * 10 + 5, Surface::Plane { origin: min, normal: Point3d::new(-1.0, 0.0, 0.0) }, left);
    let f_right = Face::new(id * 10 + 6, Surface::Plane { origin: max, normal: Point3d::new(1.0, 0.0, 0.0) }, right);
    let mut shell = Shell::new(id);
    shell.add_face(f_bottom);
    shell.add_face(f_top);
    shell.add_face(f_front);
    shell.add_face(f_back);
    shell.add_face(f_left);
    shell.add_face(f_right);
    Solid::new(id, shell)
}
