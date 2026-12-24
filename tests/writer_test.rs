#[cfg(test)]
mod tests {
    use world3d::{
        brep::Point3d,
        unit::PhysicalUnit,
        voxel::CartesianPoint,
        world::{World, presets},
    };
    const OUTPUT_DIR: &str = r"C:\Users\admin\Downloads\3d_writer_test";
    fn output_path(name: &str) -> String {
        format!(r"{}\{}", OUTPUT_DIR, name)
    }
    #[test]
    fn test_export_stl() {
        let mut world = World::new(PhysicalUnit::Millimeter, 100.0, 100.0, 100.0);
        world.create_box("box".to_string(), CartesianPoint::new(0, 0, 0), CartesianPoint::new(5, 5, 5));
        let result = world.export_stl("box", output_path("test_box.stl"));
        assert!(result.is_ok());
        let metadata = std::fs::metadata(output_path("test_box.stl")).unwrap();
        assert!(metadata.len() > 84);
    }
    #[test]
    fn test_export_obj() {
        let mut world = World::new(PhysicalUnit::Millimeter, 100.0, 100.0, 100.0);
        presets::create_plate(&mut world, "plate".to_string());
        let result = world.export_obj("plate", output_path("test_plate.obj"));
        assert!(result.is_ok());
        let content = std::fs::read_to_string(output_path("test_plate.obj")).unwrap();
        assert!(content.contains("v "));
        assert!(content.contains("f "));
    }
    #[test]
    fn test_export_step() {
        let mut world = World::new(PhysicalUnit::Millimeter, 100.0, 100.0, 100.0);
        world.create_box_solid("solid".to_string(), Point3d::new(0.0, 0.0, 0.0), Point3d::new(10.0, 10.0, 10.0));
        let result = world.export_step("solid", output_path("test_solid.stp"));
        assert!(result.is_ok());
        let content = std::fs::read_to_string(output_path("test_solid.stp")).unwrap();
        assert!(content.contains("ISO-10303-21"));
        assert!(content.contains("CARTESIAN_POINT"));
    }
    #[test]
    fn test_export_file_dispatch() {
        let mut world = World::new(PhysicalUnit::Millimeter, 100.0, 100.0, 100.0);
        world.create_box("box".to_string(), CartesianPoint::new(0, 0, 0), CartesianPoint::new(3, 3, 3));
        assert!(world.export_file("box", output_path("test_dispatch.stl")).is_ok());
        assert!(world.export_file("box", output_path("test_dispatch.obj")).is_ok());
        assert!(world.export_file("box", output_path("test_dispatch.stp")).is_ok());
        assert!(world.export_file("box", output_path("test_dispatch.xyz")).is_err());
    }
    #[test]
    fn test_import_stl() {
        let mut world = World::new(PhysicalUnit::Millimeter, 100.0, 100.0, 100.0);
        world.create_box("box".to_string(), CartesianPoint::new(0, 0, 0), CartesianPoint::new(3, 3, 3));
        world.export_stl("box", output_path("test_import.stl")).unwrap();
        let mut world2 = World::new(PhysicalUnit::Millimeter, 100.0, 100.0, 100.0);
        let result = world2.import_stl("imported".to_string(), output_path("test_import.stl"));
        assert!(result.is_ok());
        let obj = world2.get("imported").unwrap();
        assert!(obj.voxels().len() > 0);
    }
    #[test]
    fn test_import_obj() {
        let mut world = World::new(PhysicalUnit::Millimeter, 100.0, 100.0, 100.0);
        presets::create_column(&mut world, "column".to_string());
        world.export_obj("column", output_path("test_import.obj")).unwrap();
        let mut world2 = World::new(PhysicalUnit::Millimeter, 100.0, 100.0, 100.0);
        let result = world2.import_obj("imported".to_string(), output_path("test_import.obj"));
        assert!(result.is_ok());
        let obj = world2.get("imported").unwrap();
        assert!(obj.voxels().len() > 0);
    }
    #[test]
    fn test_import_step() {
        let mut world = World::new(PhysicalUnit::Millimeter, 100.0, 100.0, 100.0);
        world.create_box_solid("solid".to_string(), Point3d::new(0.0, 0.0, 0.0), Point3d::new(5.0, 5.0, 5.0));
        world.export_step("solid", output_path("test_import.stp")).unwrap();
        let mut world2 = World::new(PhysicalUnit::Millimeter, 100.0, 100.0, 100.0);
        let result = world2.import_step("imported".to_string(), output_path("test_import.stp"));
        assert!(result.is_ok());
        let obj = world2.get("imported").unwrap();
        assert!(obj.voxels().len() > 0);
    }
    #[test]
    fn test_import_file_dispatch() {
        let mut world = World::new(PhysicalUnit::Millimeter, 100.0, 100.0, 100.0);
        world.create_box("box".to_string(), CartesianPoint::new(0, 0, 0), CartesianPoint::new(2, 2, 2));
        world.export_file("box", output_path("test_disp.stl")).unwrap();
        world.export_file("box", output_path("test_disp.obj")).unwrap();
        world.export_file("box", output_path("test_disp.stp")).unwrap();
        let mut world2 = World::new(PhysicalUnit::Millimeter, 100.0, 100.0, 100.0);
        assert!(world2.import_file("a".to_string(), output_path("test_disp.stl")).is_ok());
        assert!(world2.import_file("b".to_string(), output_path("test_disp.obj")).is_ok());
        assert!(world2.import_file("c".to_string(), output_path("test_disp.stp")).is_ok());
        assert!(world2.import_file("d".to_string(), output_path("test_disp.xyz")).is_err());
    }
}
