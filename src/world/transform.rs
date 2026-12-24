use crate::{
    brep::{Curve, Edge, Face, Point3d, Shell, Solid, Surface, Vertex, Wire},
    voxel::{CartesianCoordinateSet, CartesianPoint},
    world::World,
};
impl World {
    /// Translate the object by an integer offset.
    pub fn translate_object(&mut self, id: &str, offset: CartesianPoint) -> bool {
        let Some(obj) = self.get_mut(id) else {
            return false;
        };
        let Some(brep) = obj.brep().cloned() else {
            return false;
        };
        let new_brep = translate_solid(&brep, offset);
        obj.set_brep(new_brep);
        obj.set_voxels(CartesianCoordinateSet::new());
        obj.set_object_type(crate::world::types::Object3DType::Topo);
        true
    }
    /// Rotate the object around the origin by euler angles in radians.
    pub fn rotate_object(&mut self, id: &str, ax: f64, ay: f64, az: f64) -> bool {
        let Some(obj) = self.get_mut(id) else {
            return false;
        };
        let Some(brep) = obj.brep().cloned() else {
            return false;
        };
        let new_brep = rotate_solid(&brep, ax, ay, az);
        obj.set_brep(new_brep);
        obj.set_voxels(CartesianCoordinateSet::new());
        obj.set_object_type(crate::world::types::Object3DType::Topo);
        true
    }
    /// Scale the object by a uniform factor.
    pub fn scale_object(&mut self, id: &str, factor: f64) -> bool {
        let Some(obj) = self.get_mut(id) else {
            return false;
        };
        let Some(brep) = obj.brep().cloned() else {
            return false;
        };
        let new_brep = scale_solid(&brep, factor);
        obj.set_brep(new_brep);
        obj.set_voxels(CartesianCoordinateSet::new());
        obj.set_object_type(crate::world::types::Object3DType::Topo);
        true
    }
}
fn translate_solid(solid: &Solid, offset: CartesianPoint) -> Solid {
    let shell = translate_shell(solid.outer_shell(), offset);
    let mut inner = Vec::new();
    for s in solid.inner_shells() {
        inner.push(translate_shell(s, offset));
    }
    let mut result = Solid::new(solid.id(), shell);
    for s in inner {
        result.add_inner_shell(s);
    }
    result
}
fn translate_shell(shell: &Shell, offset: CartesianPoint) -> Shell {
    let mut result = Shell::new(shell.id());
    for face in shell.faces() {
        result.add_face(translate_face(face, offset));
    }
    result
}
fn translate_face(face: &Face, offset: CartesianPoint) -> Face {
    let surface = match face.surface() {
        Surface::Plane { origin, normal } => Surface::Plane { origin: translate_point(origin, offset), normal: *normal },
        Surface::Cylinder { origin, axis, radius } => Surface::Cylinder { origin: translate_point(origin, offset), axis: *axis, radius: *radius },
    };
    let mut result = Face::new(face.id(), surface, translate_wire(face.outer_wire(), offset));
    for wire in face.inner_wires() {
        result.add_inner_wire(translate_wire(wire, offset));
    }
    result
}
fn translate_wire(wire: &Wire, offset: CartesianPoint) -> Wire {
    let mut result = Wire::new(wire.id());
    for edge in wire.edges() {
        result.add_edge(translate_edge(edge, offset));
    }
    result
}
fn translate_edge(edge: &Edge, offset: CartesianPoint) -> Edge {
    let curve = match edge.curve() {
        Curve::Line { start, end } => Curve::Line { start: translate_point(start, offset), end: translate_point(end, offset) },
        Curve::Arc { center, radius, start_angle, end_angle } => Curve::Arc { center: translate_point(center, offset), radius: *radius, start_angle: *start_angle, end_angle: *end_angle },
    };
    Edge::new(edge.id(), curve, translate_vertex(&edge.start(), offset), translate_vertex(&edge.end(), offset))
}
fn translate_vertex(v: &Vertex, offset: CartesianPoint) -> Vertex {
    Vertex::new(v.id(), translate_point(&v.point(), offset))
}
fn translate_point(p: &Point3d, offset: CartesianPoint) -> Point3d {
    Point3d::new(p.x + offset.x as f64, p.y + offset.y as f64, p.z + offset.z as f64)
}
fn rotate_solid(solid: &Solid, ax: f64, ay: f64, az: f64) -> Solid {
    let shell = rotate_shell(solid.outer_shell(), ax, ay, az);
    let mut inner = Vec::new();
    for s in solid.inner_shells() {
        inner.push(rotate_shell(s, ax, ay, az));
    }
    let mut result = Solid::new(solid.id(), shell);
    for s in inner {
        result.add_inner_shell(s);
    }
    result
}
fn rotate_shell(shell: &Shell, ax: f64, ay: f64, az: f64) -> Shell {
    let mut result = Shell::new(shell.id());
    for face in shell.faces() {
        result.add_face(rotate_face(face, ax, ay, az));
    }
    result
}
fn rotate_face(face: &Face, ax: f64, ay: f64, az: f64) -> Face {
    let surface = match face.surface() {
        Surface::Plane { origin, normal } => Surface::Plane { origin: rotate_point(origin, ax, ay, az), normal: rotate_point(normal, ax, ay, az) },
        Surface::Cylinder { origin, axis, radius } => Surface::Cylinder { origin: rotate_point(origin, ax, ay, az), axis: rotate_point(axis, ax, ay, az), radius: *radius },
    };
    let mut result = Face::new(face.id(), surface, rotate_wire(face.outer_wire(), ax, ay, az));
    for wire in face.inner_wires() {
        result.add_inner_wire(rotate_wire(wire, ax, ay, az));
    }
    result
}
fn rotate_wire(wire: &Wire, ax: f64, ay: f64, az: f64) -> Wire {
    let mut result = Wire::new(wire.id());
    for edge in wire.edges() {
        result.add_edge(rotate_edge(edge, ax, ay, az));
    }
    result
}
fn rotate_edge(edge: &Edge, ax: f64, ay: f64, az: f64) -> Edge {
    let curve = match edge.curve() {
        Curve::Line { start, end } => Curve::Line { start: rotate_point(start, ax, ay, az), end: rotate_point(end, ax, ay, az) },
        Curve::Arc { center, radius, start_angle, end_angle } => Curve::Arc { center: rotate_point(center, ax, ay, az), radius: *radius, start_angle: *start_angle, end_angle: *end_angle },
    };
    Edge::new(edge.id(), curve, rotate_vertex(&edge.start(), ax, ay, az), rotate_vertex(&edge.end(), ax, ay, az))
}
fn rotate_vertex(v: &Vertex, ax: f64, ay: f64, az: f64) -> Vertex {
    Vertex::new(v.id(), rotate_point(&v.point(), ax, ay, az))
}
fn rotate_point(p: &Point3d, ax: f64, ay: f64, az: f64) -> Point3d {
    let mut r = *p;
    if ax != 0.0 {
        let c = ax.cos();
        let s = ax.sin();
        r = Point3d::new(r.x, r.y * c - r.z * s, r.y * s + r.z * c);
    }
    if ay != 0.0 {
        let c = ay.cos();
        let s = ay.sin();
        r = Point3d::new(r.x * c + r.z * s, r.y, -r.x * s + r.z * c);
    }
    if az != 0.0 {
        let c = az.cos();
        let s = az.sin();
        r = Point3d::new(r.x * c - r.y * s, r.x * s + r.y * c, r.z);
    }
    r
}
fn scale_solid(solid: &Solid, factor: f64) -> Solid {
    let shell = scale_shell(solid.outer_shell(), factor);
    let mut inner = Vec::new();
    for s in solid.inner_shells() {
        inner.push(scale_shell(s, factor));
    }
    let mut result = Solid::new(solid.id(), shell);
    for s in inner {
        result.add_inner_shell(s);
    }
    result
}
fn scale_shell(shell: &Shell, factor: f64) -> Shell {
    let mut result = Shell::new(shell.id());
    for face in shell.faces() {
        result.add_face(scale_face(face, factor));
    }
    result
}
fn scale_face(face: &Face, factor: f64) -> Face {
    let surface = match face.surface() {
        Surface::Plane { origin, normal } => Surface::Plane { origin: scale_point(origin, factor), normal: *normal },
        Surface::Cylinder { origin, axis, radius } => Surface::Cylinder { origin: scale_point(origin, factor), axis: *axis, radius: *radius * factor },
    };
    let mut result = Face::new(face.id(), surface, scale_wire(face.outer_wire(), factor));
    for wire in face.inner_wires() {
        result.add_inner_wire(scale_wire(wire, factor));
    }
    result
}
fn scale_wire(wire: &Wire, factor: f64) -> Wire {
    let mut result = Wire::new(wire.id());
    for edge in wire.edges() {
        result.add_edge(scale_edge(edge, factor));
    }
    result
}
fn scale_edge(edge: &Edge, factor: f64) -> Edge {
    let curve = match edge.curve() {
        Curve::Line { start, end } => Curve::Line { start: scale_point(start, factor), end: scale_point(end, factor) },
        Curve::Arc { center, radius, start_angle, end_angle } => Curve::Arc { center: scale_point(center, factor), radius: *radius * factor, start_angle: *start_angle, end_angle: *end_angle },
    };
    Edge::new(edge.id(), curve, scale_vertex(&edge.start(), factor), scale_vertex(&edge.end(), factor))
}
fn scale_vertex(v: &Vertex, factor: f64) -> Vertex {
    Vertex::new(v.id(), scale_point(&v.point(), factor))
}
fn scale_point(p: &Point3d, factor: f64) -> Point3d {
    Point3d::new(p.x * factor, p.y * factor, p.z * factor)
}
