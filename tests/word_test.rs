#[cfg(test)]
mod tests {
    use world3d::{
        brep::Point3d,
        three_d::Object3D,
        unit::PhysicalUnit,
        voxel::{CartesianCoordinateSet, CartesianPoint},
        world::{World, presets},
    };
    #[test]
    fn test_world_create_and_get() {
        let mut world = World::new(PhysicalUnit::Millimeter, 100.0, 100.0, 100.0);
        let mut set = CartesianCoordinateSet::new();
        set.insert(CartesianPoint::new(0, 0, 0));
        set.insert(CartesianPoint::new(1, 2, 3));
        world.insert("box1".to_string(), Object3D::from_voxels(set));
        eprintln!("world.len() = {}", world.len());
        eprintln!("world.unit() = {:?}", world.unit());
        eprintln!("world extents = ({}, {}, {})", world.x(), world.y(), world.z());
        let got = world.get("box1").expect("box1 should exist");
        eprintln!("box1 point count = {}", got.voxels().len());
        for p in got.voxels().iter() {
            eprintln!("box1 point = ({}, {}, {})", p.x, p.y, p.z);
        }
        assert_eq!(world.len(), 1);
        assert!(!world.is_empty());
        assert_eq!(world.unit(), PhysicalUnit::Millimeter);
        assert_eq!(world.x(), 100.0);
        assert_eq!(world.y(), 100.0);
        assert_eq!(world.z(), 100.0);
        assert_eq!(got.voxels().len(), 2);
        assert!(got.voxels().contains(&CartesianPoint::new(0, 0, 0)));
        assert!(got.voxels().contains(&CartesianPoint::new(1, 2, 3)));
        let removed = world.remove("box1");
        eprintln!("removed = {}", removed.is_some());
        assert!(removed.is_some());
        assert!(world.is_empty());
    }
    #[test]
    fn test_world_add_manual_box() {
        let mut world = World::new(PhysicalUnit::Millimeter, 100.0, 100.0, 100.0);
        let set = world.create_box("manual_box".to_string(), CartesianPoint::new(2, 3, 4), CartesianPoint::new(5, 7, 9));
        eprintln!("manual_box point count = {}", set.len());
        for p in set.iter() {
            eprintln!("manual_box point = ({}, {}, {})", p.x, p.y, p.z);
        }
        assert_eq!(world.len(), 1);
        assert_eq!(set.len(), 3 * 4 * 5);
        let got = world.get("manual_box").expect("manual_box should exist");
        assert_eq!(got.voxels().len(), 3 * 4 * 5);
        assert!(got.voxels().contains(&CartesianPoint::new(2, 3, 4)));
        assert!(got.voxels().contains(&CartesianPoint::new(4, 6, 8)));
        assert!(!got.voxels().contains(&CartesianPoint::new(5, 7, 9)));
    }
    #[test]
    fn test_world_add_preset_boxes() {
        let mut world = World::new(PhysicalUnit::Millimeter, 200.0, 200.0, 200.0);
        let unit_cube = presets::create_unit_cube(&mut world, "unit_cube".to_string());
        let default_box = presets::create_default_box(&mut world, "default_box".to_string());
        let plate = presets::create_plate(&mut world, "plate".to_string());
        let column = presets::create_column(&mut world, "column".to_string());
        eprintln!("unit_cube point count = {}", unit_cube.len());
        eprintln!("default_box point count = {}", default_box.len());
        eprintln!("plate point count = {}", plate.len());
        eprintln!("column point count = {}", column.len());
        assert_eq!(world.len(), 4);
        assert_eq!(unit_cube.len(), 1 * 1 * 1);
        assert_eq!(default_box.len(), 10 * 10 * 10);
        assert_eq!(plate.len(), 10 * 10 * 1);
        assert_eq!(column.len(), 1 * 1 * 10);
        assert!(world.get("unit_cube").is_some());
        assert!(world.get("default_box").is_some());
        assert!(world.get("plate").is_some());
        assert!(world.get("column").is_some());
    }
    #[test]
    fn test_world_create_box_solid() {
        let mut world = World::new(PhysicalUnit::Millimeter, 100.0, 100.0, 100.0);
        let min = Point3d::new(0.0, 0.0, 0.0);
        let max = Point3d::new(10.0, 10.0, 10.0);
        let solid = world.create_box_solid("solid_box".to_string(), min, max);
        eprintln!("solid_box face count = {}", solid.outer_shell().faces().len());
        assert_eq!(world.len(), 1);
        let obj = world.get("solid_box").expect("solid_box should exist");
        assert!(obj.has_brep());
        assert_eq!(obj.brep().unwrap().outer_shell().faces().len(), 6);
    }
    #[test]
    fn test_world_object_dual_representation() {
        let mut world = World::new(PhysicalUnit::Millimeter, 100.0, 100.0, 100.0);
        let min = Point3d::new(0.0, 0.0, 0.0);
        let max = Point3d::new(5.0, 5.0, 5.0);
        let solid = world.create_box_solid("dual_box".to_string(), min, max);
        let obj = world.get_mut("dual_box").expect("dual_box should exist");
        let mut voxels = CartesianCoordinateSet::new();
        voxels.insert(CartesianPoint::new(0, 0, 0));
        voxels.insert(CartesianPoint::new(1, 1, 1));
        *obj.voxels_mut() = voxels;
        assert!(obj.has_brep());
        assert_eq!(obj.voxels().len(), 2);
        assert_eq!(obj.brep().unwrap().outer_shell().faces().len(), 6);
    }
}
