#[cfg(test)]
mod tests {
    use std::time::Instant;
    use world3d::{
        math::Vec3,
        unit::PhysicalUnit,
        voxel::{CartesianCoordinateSet, CartesianPoint},
        world::{Object3D, World},
    };
    #[test]
    fn test_world_massive_voxel_creation() {
        let mut world = World::new(PhysicalUnit::Millimeter, 10000.0, 10000.0, 10000.0);
        let start = Instant::now();
        for i in 0..5000 {
            let mut set = CartesianCoordinateSet::new();
            let base = i * 20;
            for x in 0..20 {
                for y in 0..20 {
                    for z in 0..20 {
                        set.insert(CartesianPoint::new(base + x, y, z));
                    }
                }
            }
            world.insert(format!("voxel_{}", i), Object3D::from_voxels(set));
        }
        let elapsed = start.elapsed();
        eprintln!("create 5000 voxel objects (8M points): {:?}", elapsed);
        let start = Instant::now();
        let mut total = 0usize;
        for i in 0..5000 {
            if let Some(obj) = world.get(&format!("voxel_{}", i)) {
                total += obj.voxels().len();
            }
        }
        let query_elapsed = start.elapsed();
        eprintln!("query 5000 objects: {:?}, total points: {}", query_elapsed, total);
        assert_eq!(world.len(), 5000);
        assert_eq!(total, 5000 * 8000);
    }
    #[test]
    fn test_world_voxel_transform_stress() {
        let mut world = World::new(PhysicalUnit::Millimeter, 1000.0, 1000.0, 1000.0);
        let start = Instant::now();
        for i in 0..100 {
            let mut set = CartesianCoordinateSet::new();
            for x in 0..50 {
                for y in 0..50 {
                    for z in 0..50 {
                        set.insert(CartesianPoint::new(x, y, z));
                    }
                }
            }
            world.insert(format!("block_{}", i), Object3D::from_voxels(set));
        }
        let create_elapsed = start.elapsed();
        eprintln!("create 100 blocks (12.5M points): {:?}", create_elapsed);
        let start = Instant::now();
        for i in 0..100 {
            if let Some(obj) = world.get_mut(&format!("block_{}", i)) {
                obj.voxels_mut().translate(CartesianPoint::new(i, 0, 0));
            }
        }
        let translate_elapsed = start.elapsed();
        eprintln!("translate 100 blocks: {:?}", translate_elapsed);
        let start = Instant::now();
        for i in 0..100 {
            if let Some(obj) = world.get_mut(&format!("block_{}", i)) {
                obj.voxels_mut().scale(2);
            }
        }
        let scale_elapsed = start.elapsed();
        eprintln!("scale 100 blocks: {:?}", scale_elapsed);
        assert_eq!(world.len(), 100);
    }
    #[test]
    fn test_world_voxel_boolean_heavy() {
        let mut world = World::new(PhysicalUnit::Millimeter, 500.0, 500.0, 500.0);
        let start = Instant::now();
        for i in 0..50 {
            let mut set_a = CartesianCoordinateSet::new();
            let mut set_b = CartesianCoordinateSet::new();
            for x in 0..40 {
                for y in 0..40 {
                    for z in 0..40 {
                        set_a.insert(CartesianPoint::new(x, y, z));
                        set_b.insert(CartesianPoint::new(x + 10, y, z));
                    }
                }
            }
            let mut union = set_a.clone();
            union.union(&set_b);
            world.insert(format!("union_{}", i), Object3D::from_voxels(union));
        }
        let elapsed = start.elapsed();
        eprintln!("50 voxel booleans (64k each): {:?}", elapsed);
        assert_eq!(world.len(), 50);
    }
    #[test]
    fn test_world_mixed_scale_objects() {
        let mut world = World::new(PhysicalUnit::Millimeter, 100000.0, 100000.0, 100000.0);
        let start = Instant::now();
        for i in 0..1000 {
            let mut set = CartesianCoordinateSet::new();
            let size = (i % 10 + 1) * 5;
            for x in 0..size {
                for y in 0..size {
                    for z in 0..size {
                        set.insert(CartesianPoint::new(x, y, z));
                    }
                }
            }
            world.insert(format!("obj_{}", i), Object3D::from_voxels(set));
        }
        let create_elapsed = start.elapsed();
        eprintln!("create 1000 mixed-size objects: {:?}", create_elapsed);
        let start = Instant::now();
        let mut total = 0usize;
        for i in 0..1000 {
            if let Some(obj) = world.get(&format!("obj_{}", i)) {
                total += obj.voxels().len();
            }
        }
        let query_elapsed = start.elapsed();
        eprintln!("query 1000 mixed objects: {:?}, total: {}", query_elapsed, total);
        assert_eq!(world.len(), 1000);
        assert!(total > 0);
    }
    #[test]
    fn test_world_vector_math_integration() {
        let mut world = World::new(PhysicalUnit::Millimeter, 1000.0, 1000.0, 1000.0);
        let start = Instant::now();
        for i in 0..100 {
            let mut set = CartesianCoordinateSet::new();
            for j in 0..1000 {
                let v = Vec3::new(j as f64, (j % 100) as f64, (j % 10) as f64);
                let scaled = v.normalize().scale(100.0);
                set.insert(CartesianPoint::new(scaled.x as i64, scaled.y as i64, scaled.z as i64));
            }
            world.insert(format!("vec_{}", i), Object3D::from_voxels(set));
        }
        let elapsed = start.elapsed();
        eprintln!("100 vector-math objects: {:?}", elapsed);
        let start = Instant::now();
        let mut acc = Vec3::zero();
        for i in 0..100 {
            if let Some(obj) = world.get(&format!("vec_{}", i)) {
                for p in obj.voxels().iter() {
                    acc = acc + Vec3::new(p.x as f64, p.y as f64, p.z as f64);
                }
            }
        }
        let sum_elapsed = start.elapsed();
        eprintln!("sum 100k vectors: {:?}", sum_elapsed);
        eprintln!("acc: ({}, {}, {})", acc.x, acc.y, acc.z);
        assert!(acc.length() > 0.0);
    }
}
