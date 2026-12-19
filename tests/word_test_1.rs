#[cfg(test)]
mod tests {
    use std::time::Instant;
    use world3d::{
        unit::PhysicalUnit,
        voxel::{CartesianCoordinateSet, CartesianPoint},
        world::{Object3D, World},
    };
    #[test]
    fn test_large_scene_performance() {
        let mut world = World::new(PhysicalUnit::Millimeter, 1000.0, 1000.0, 1000.0);
        let start = Instant::now();
        for i in 0..1000 {
            let mut set = CartesianCoordinateSet::new();
            let base_x = i * 10;
            for x in 0..10 {
                for y in 0..10 {
                    for z in 0..10 {
                        set.insert(CartesianPoint::new(base_x + x, y, z));
                    }
                }
            }
            world.insert(format!("obj_{}", i), Object3D::from_voxels(set));
        }
        let insert_time = start.elapsed();
        eprintln!("insert 1000 objects: {:?}", insert_time);
        let start = Instant::now();
        let obj = world.get("obj_500").expect("obj_500 should exist");
        let point_count = obj.voxels().len();
        let get_time = start.elapsed();
        eprintln!("get obj_500: {:?}, points: {}", get_time, point_count);
        let start = Instant::now();
        let mut total_points = 0usize;
        for i in 0..1000 {
            if let Some(obj) = world.get(&format!("obj_{}", i)) {
                total_points += obj.voxels().len();
            }
        }
        let iterate_time = start.elapsed();
        eprintln!("iterate 1000 objects: {:?}, total points: {}", iterate_time, total_points);
        let start = Instant::now();
        let removed = world.remove("obj_500");
        let remove_time = start.elapsed();
        eprintln!("remove obj_500: {:?}", remove_time);
        assert_eq!(world.len(), 999);
        assert!(removed.is_some());
        assert_eq!(point_count, 1000);
        assert_eq!(total_points, 1000 * 1000);
    }
    #[test]
    fn test_large_voxel_set_operations() {
        let mut set_a = CartesianCoordinateSet::new();
        let mut set_b = CartesianCoordinateSet::new();
        let start = Instant::now();
        for x in 0..100 {
            for y in 0..100 {
                for z in 0..100 {
                    set_a.insert(CartesianPoint::new(x, y, z));
                    set_b.insert(CartesianPoint::new(x + 50, y, z));
                }
            }
        }
        let create_time = start.elapsed();
        eprintln!("create two 100x100x100 sets: {:?}", create_time);
        let start = Instant::now();
        let mut union_result = set_a.clone();
        union_result.union(&set_b);
        let union_time = start.elapsed();
        eprintln!("union: {:?}, result size: {}", union_time, union_result.len());
        let start = Instant::now();
        let mut intersect_result = set_a.clone();
        intersect_result.intersect(&set_b);
        let intersect_time = start.elapsed();
        eprintln!("intersect: {:?}, result size: {}", intersect_time, intersect_result.len());
        let start = Instant::now();
        let mut difference_result = set_a.clone();
        difference_result.difference(&set_b);
        let difference_time = start.elapsed();
        eprintln!("difference: {:?}, result size: {}", difference_time, difference_result.len());
        assert!(union_result.len() > set_a.len());
        assert!(intersect_result.len() < set_a.len());
        assert!(difference_result.len() < set_a.len());
    }
    #[test]
    fn test_world_mixed_objects() {
        let mut world = World::new(PhysicalUnit::Millimeter, 500.0, 500.0, 500.0);
        let start = Instant::now();
        for i in 0..500 {
            let mut set = CartesianCoordinateSet::new();
            for j in 0..100 {
                set.insert(CartesianPoint::new(i, j, j));
            }
            world.insert(format!("voxel_{}", i), Object3D::from_voxels(set));
        }
        let voxel_insert_time = start.elapsed();
        eprintln!("insert 500 voxel objects: {:?}", voxel_insert_time);
        let start = Instant::now();
        for i in 0..500 {
            let mut set = CartesianCoordinateSet::new();
            for j in 0..50 {
                set.insert(CartesianPoint::new(i, j, 0));
            }
            world.insert(format!("mixed_{}", i), Object3D::from_voxels(set));
        }
        let mixed_insert_time = start.elapsed();
        eprintln!("insert 500 more objects: {:?}", mixed_insert_time);
        assert_eq!(world.len(), 1000);
        let start = Instant::now();
        let mut voxel_total = 0usize;
        let mut mixed_total = 0usize;
        for i in 0..500 {
            if let Some(obj) = world.get(&format!("voxel_{}", i)) {
                voxel_total += obj.voxels().len();
            }
            if let Some(obj) = world.get(&format!("mixed_{}", i)) {
                mixed_total += obj.voxels().len();
            }
        }
        let query_time = start.elapsed();
        eprintln!("query 1000 objects: {:?}, voxel total: {}, mixed total: {}", query_time, voxel_total, mixed_total);
        assert_eq!(voxel_total, 500 * 100);
        assert_eq!(mixed_total, 500 * 50);
    }
}
