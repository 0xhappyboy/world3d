use crate::brep::{Curve, Edge, Face, Point3d, Shell, Solid, Surface};
use crate::world::World;
use std::fs::File;
use std::io::{BufWriter, Write};
use std::path::Path;
const APPLICATION_CONTEXT_ID: usize = 2;
const REPRESENTATION_CONTEXT_ID: usize = 4;
const FIRST_GEOMETRY_ID: usize = 9;
impl World {
    /// Export the specified object as STEP (ISO 10303-21).
    pub fn export_step<P: AsRef<Path>>(&self, id: &str, path: P) -> std::io::Result<()> {
        let obj = self.get(id).ok_or_else(|| std::io::Error::new(std::io::ErrorKind::NotFound, "object not found"))?;
        let Some(solid) = obj.brep() else {
            return Err(std::io::Error::new(std::io::ErrorKind::InvalidData, "no brep data"));
        };
        let mut writer = StepWriter::new();
        writer.write_solid(solid, id);
        let mut file = BufWriter::new(File::create(path)?);
        writer.output(&mut file, id)
    }
}
struct StepWriter {
    entities: Vec<String>,
    next_id: usize,
}
impl StepWriter {
    fn new() -> Self {
        Self { entities: Vec::new(), next_id: FIRST_GEOMETRY_ID }
    }
    fn alloc(&mut self) -> usize {
        let id = self.next_id;
        self.next_id += 1;
        id
    }
    fn add(&mut self, id: usize, def: String) {
        self.entities.push(format!("#{} = {};", id, def));
    }
    fn write_cartesian_point(&mut self, p: &Point3d) -> usize {
        let id = self.alloc();
        self.add(id, format!("CARTESIAN_POINT('NONE',({:.6},{:.6},{:.6}))", p.x, p.y, p.z));
        id
    }
    fn write_direction(&mut self, d: &Point3d) -> usize {
        let direction = normalize_point(d);
        let id = self.alloc();
        self.add(id, format!("DIRECTION('NONE',({:.6},{:.6},{:.6}))", direction.x, direction.y, direction.z));
        id
    }
    fn write_vector(&mut self, dir_id: usize, mag: f64) -> usize {
        let id = self.alloc();
        self.add(id, format!("VECTOR('NONE',#{},{:.6})", dir_id, mag));
        id
    }
    fn write_vertex_point(&mut self, point_id: usize) -> usize {
        let id = self.alloc();
        self.add(id, format!("VERTEX_POINT('NONE',#{})", point_id));
        id
    }
    fn write_edge_curve(&mut self, curve_id: usize, start_id: usize, end_id: usize) -> usize {
        let id = self.alloc();
        self.add(id, format!("EDGE_CURVE('NONE',#{},#{},#{},.T.)", start_id, end_id, curve_id));
        id
    }
    fn write_oriented_edge(&mut self, edge_id: usize, reverse: bool) -> usize {
        let id = self.alloc();
        let sense = if reverse { ".F." } else { ".T." };
        self.add(id, format!("ORIENTED_EDGE('NONE',*,*,#{},{})", edge_id, sense));
        id
    }
    fn write_edge_loop(&mut self, edge_ids: &[usize]) -> usize {
        let id = self.alloc();
        let edges: Vec<String> = edge_ids.iter().map(|e| format!("#{}", e)).collect();
        self.add(id, format!("EDGE_LOOP('NONE',({}))", edges.join(",")));
        id
    }
    fn write_face_outer_bound(&mut self, loop_id: usize) -> usize {
        let id = self.alloc();
        self.add(id, format!("FACE_OUTER_BOUND('NONE',#{},.T.)", loop_id));
        id
    }
    fn write_plane(&mut self, origin: &Point3d, normal: &Point3d) -> usize {
        let origin_id = self.write_cartesian_point(origin);
        let z_id = self.write_direction(normal);
        let x_dir = if normal.z.abs() < 0.9 { Point3d::new(0.0, 0.0, 1.0).cross(*normal) } else { Point3d::new(0.0, 1.0, 0.0).cross(*normal) };
        let x_id = self.write_direction(&normalize_point(&x_dir));
        let placement_id = self.write_axis2_placement_3d(origin_id, z_id, x_id);
        let id = self.alloc();
        self.add(id, format!("PLANE('NONE',#{})", placement_id));
        id
    }
    fn write_cylinder(&mut self, origin: &Point3d, axis: &Point3d, radius: f64) -> usize {
        let origin_id = self.write_cartesian_point(origin);
        let z_id = self.write_direction(axis);
        let x_dir = if axis.z.abs() < 0.9 { Point3d::new(0.0, 0.0, 1.0).cross(*axis) } else { Point3d::new(0.0, 1.0, 0.0).cross(*axis) };
        let x_id = self.write_direction(&normalize_point(&x_dir));
        let placement_id = self.write_axis2_placement_3d(origin_id, z_id, x_id);
        let id = self.alloc();
        self.add(id, format!("CYLINDRICAL_SURFACE('NONE',#{},{:.6})", placement_id, radius));
        id
    }
    fn write_axis2_placement_3d(&mut self, origin_id: usize, z_id: usize, x_id: usize) -> usize {
        let id = self.alloc();
        self.add(id, format!("AXIS2_PLACEMENT_3D('NONE',#{},#{},#{})", origin_id, z_id, x_id));
        id
    }
    fn write_line(&mut self, start: &Point3d, end: &Point3d) -> usize {
        let start_id = self.write_cartesian_point(start);
        let dir = normalize_point(&Point3d::new(end.x - start.x, end.y - start.y, end.z - start.z));
        let dir_id = self.write_direction(&dir);
        let vec_id = self.write_vector(dir_id, start.distance(*end));
        let id = self.alloc();
        self.add(id, format!("LINE('NONE',#{},#{})", start_id, vec_id));
        id
    }
    fn write_circle(&mut self, center: &Point3d, radius: f64, normal: &Point3d) -> usize {
        let center_id = self.write_cartesian_point(center);
        let z_id = self.write_direction(normal);
        let x_dir = if normal.z.abs() < 0.9 { Point3d::new(0.0, 0.0, 1.0).cross(*normal) } else { Point3d::new(0.0, 1.0, 0.0).cross(*normal) };
        let x_id = self.write_direction(&normalize_point(&x_dir));
        let placement_id = self.write_axis2_placement_3d(center_id, z_id, x_id);
        let id = self.alloc();
        self.add(id, format!("CIRCLE('NONE',#{},{:.6})", placement_id, radius));
        id
    }
    fn write_curve(&mut self, curve: &Curve) -> usize {
        match curve {
            Curve::Line { start, end } => self.write_line(start, end),
            Curve::Arc { center, radius, .. } => self.write_circle(center, *radius, &Point3d::new(0.0, 0.0, 1.0)),
        }
    }
    fn write_surface(&mut self, surface: &Surface) -> usize {
        match surface {
            Surface::Plane { origin, normal } => self.write_plane(origin, normal),
            Surface::Cylinder { origin, axis, radius } => self.write_cylinder(origin, axis, *radius),
        }
    }
    fn write_wire(&mut self, wire: &crate::brep::Wire) -> Vec<usize> {
        let mut edge_ids = Vec::new();
        let edges: Vec<_> = wire.edges().to_vec();
        for edge in edges.iter() {
            let start_pt = edge.start().point();
            let end_pt = edge.end().point();
            let start_pt_id = self.write_cartesian_point(&start_pt);
            let end_pt_id = self.write_cartesian_point(&end_pt);
            let start_v_id = self.write_vertex_point(start_pt_id);
            let end_v_id = self.write_vertex_point(end_pt_id);
            let curve_id = self.write_curve(edge.curve());
            let edge_id = self.write_edge_curve(curve_id, start_v_id, end_v_id);
            let oriented_id = self.write_oriented_edge(edge_id, false);
            edge_ids.push(oriented_id);
        }
        edge_ids
    }
    fn write_face(&mut self, face: &Face) -> usize {
        let surface_id = self.write_surface(face.surface());
        let edge_ids = self.write_wire(face.outer_wire());
        let loop_id = self.write_edge_loop(&edge_ids);
        let bound_id = self.write_face_outer_bound(loop_id);
        let id = self.alloc();
        self.add(id, format!("ADVANCED_FACE('NONE',#{},#{},.T.)", bound_id, surface_id));
        id
    }
    fn write_shell(&mut self, shell: &Shell) -> usize {
        let mut face_ids = Vec::new();
        for face in shell.faces() {
            face_ids.push(self.write_face(face));
        }
        let id = self.alloc();
        let faces: Vec<String> = face_ids.iter().map(|f| format!("#{}", f)).collect();
        self.add(id, format!("CLOSED_SHELL('NONE',({}))", faces.join(",")));
        id
    }
    fn write_solid(&mut self, solid: &Solid, name: &str) -> usize {
        let shell_id = self.write_shell(solid.outer_shell());
        let brep_id = self.alloc();
        self.add(brep_id, format!("MANIFOLD_SOLID_BREP('{}',#{})", name, shell_id));
        let origin_id = self.write_cartesian_point(&Point3d::new(0.0, 0.0, 0.0));
        let z_id = self.write_direction(&Point3d::new(0.0, 0.0, 1.0));
        let x_id = self.write_direction(&Point3d::new(1.0, 0.0, 0.0));
        let placement_id = self.write_axis2_placement_3d(origin_id, z_id, x_id);
        // product context
        let product_ctx_id = self.alloc();
        self.add(product_ctx_id, format!("PRODUCT_CONTEXT('part definition',#{},'mechanical')", APPLICATION_CONTEXT_ID));
        let product_id = self.alloc();
        self.add(product_id, format!("PRODUCT('{}','{}','',(#{})", name, name, product_ctx_id));
        let pd_form_id = self.alloc();
        self.add(pd_form_id, format!("PRODUCT_DEFINITION_FORMATION_WITH_SPECIFIED_SOURCE('1','NONE',#{},.NOT_KNOWN.)", product_id));
        let pd_ctx_id = self.alloc();
        self.add(pd_ctx_id, format!("PRODUCT_DEFINITION_CONTEXT('part definition',#{},'design')", APPLICATION_CONTEXT_ID));
        let pd_id = self.alloc();
        self.add(pd_id, format!("PRODUCT_DEFINITION('design','NONE',#{},#{})", pd_form_id, pd_ctx_id));
        let shape_def_id = self.alloc();
        self.add(shape_def_id, format!("PRODUCT_DEFINITION_SHAPE('NONE','NONE',#{})", pd_id));
        let abrep_id = self.alloc();
        self.add(abrep_id, format!("ADVANCED_BREP_SHAPE_REPRESENTATION('{}',(#{},#{}),#{})", name, brep_id, placement_id, REPRESENTATION_CONTEXT_ID));
        let sdr_id = self.alloc();
        self.add(sdr_id, format!("SHAPE_DEFINITION_REPRESENTATION(#{},#{})", shape_def_id, abrep_id));
        brep_id
    }
    fn output(&self, file: &mut BufWriter<File>, name: &str) -> std::io::Result<()> {
        writeln!(file, "ISO-10303-21;")?;
        writeln!(file, "HEADER;")?;
        writeln!(file, "FILE_DESCRIPTION(('world3d export'),'2;1');")?;
        writeln!(file, "FILE_NAME('{}','2026-12-24T18:44:00',('world3d'),('world3d'),'world3d','world3d','');", name)?;
        writeln!(file, "FILE_SCHEMA(('AUTOMOTIVE_DESIGN'));")?;
        writeln!(file, "ENDSEC;")?;
        writeln!(file, "DATA;")?;
        writeln!(file, "#{} = APPLICATION_CONTEXT('automotive_design');", APPLICATION_CONTEXT_ID)?;
        writeln!(file, "#3 = APPLICATION_PROTOCOL_DEFINITION('INTERNATIONAL STANDARD','automotive_design',2000,#{});", APPLICATION_CONTEXT_ID)?;
        writeln!(file, "#5 = ( LENGTH_UNIT() NAMED_UNIT(*) SI_UNIT(.MILLI., .METRE.) );")?;
        writeln!(file, "#6 = ( NAMED_UNIT(*) PLANE_ANGLE_UNIT() SI_UNIT($, .RADIAN.) );")?;
        writeln!(file, "#7 = ( NAMED_UNIT(*) SOLID_ANGLE_UNIT() SI_UNIT($, .STERADIAN.) );")?;
        writeln!(file, "#8 = UNCERTAINTY_MEASURE_WITH_UNIT(LENGTH_MEASURE(1.E-6),#5,'distance_accuracy_value','');")?;
        writeln!(file, "#{} = ( GEOMETRIC_REPRESENTATION_CONTEXT(3) GLOBAL_UNCERTAINTY_ASSIGNED_CONTEXT((#8)) GLOBAL_UNIT_ASSIGNED_CONTEXT((#5,#6,#7)) REPRESENTATION_CONTEXT('','') );", REPRESENTATION_CONTEXT_ID)?;
        for entity in &self.entities {
            writeln!(file, "{}", entity)?;
        }
        writeln!(file, "ENDSEC;")?;
        writeln!(file, "END-ISO-10303-21;")?;
        Ok(())
    }
}
fn normalize_point(p: &Point3d) -> Point3d {
    let len = (p.x * p.x + p.y * p.y + p.z * p.z).sqrt();
    if len < 1e-12 { Point3d::new(0.0, 0.0, 0.0) } else { Point3d::new(p.x / len, p.y / len, p.z / len) }
}
