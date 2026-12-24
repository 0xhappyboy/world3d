use crate::world::World;
use std::path::Path;
impl World {
    /// Import a file into the world. Format is detected by extension.
    pub fn import_file<P: AsRef<Path>>(&mut self, id: String, path: P) -> std::io::Result<()> {
        let ext = path.as_ref().extension().and_then(|e| e.to_str()).unwrap_or("").to_lowercase();
        match ext.as_str() {
            "stl" => self.import_stl(id, path),
            "obj" => self.import_obj(id, path),
            "stp" | "step" => self.import_step(id, path),
            _ => Err(std::io::Error::new(std::io::ErrorKind::InvalidInput, "unsupported format")),
        }
    }
    /// Import binary STL as voxel object.
    pub fn import_stl<P: AsRef<Path>>(&mut self, id: String, path: P) -> std::io::Result<()> {
        let data = std::fs::read(path)?;
        if data.len() < 84 {
            return Err(std::io::Error::new(std::io::ErrorKind::InvalidData, "file too small"));
        }
        let tri_count = u32::from_le_bytes([data[80], data[81], data[82], data[83]]) as usize;
        let mut set = crate::voxel::CartesianCoordinateSet::new();
        for i in 0..tri_count {
            let base = 84 + i * 50;
            if base + 50 > data.len() {
                break;
            }
            for v in 0..3 {
                let off = base + 12 + v * 12;
                let x = f32::from_le_bytes([data[off], data[off + 1], data[off + 2], data[off + 3]]);
                let y = f32::from_le_bytes([data[off + 4], data[off + 5], data[off + 6], data[off + 7]]);
                let z = f32::from_le_bytes([data[off + 8], data[off + 9], data[off + 10], data[off + 11]]);
                set.insert(crate::voxel::CartesianPoint::new(x.round() as i64, y.round() as i64, z.round() as i64));
            }
        }
        self.insert(id, crate::three_d::Object3D::from_voxels(set));
        Ok(())
    }
    /// Import OBJ as voxel object.
    pub fn import_obj<P: AsRef<Path>>(&mut self, id: String, path: P) -> std::io::Result<()> {
        let content = std::fs::read_to_string(path)?;
        let mut set = crate::voxel::CartesianCoordinateSet::new();
        for line in content.lines() {
            if line.starts_with("v ") {
                let parts: Vec<&str> = line.split_whitespace().collect();
                if parts.len() >= 4 {
                    let x: f64 = parts[1].parse().unwrap_or(0.0);
                    let y: f64 = parts[2].parse().unwrap_or(0.0);
                    let z: f64 = parts[3].parse().unwrap_or(0.0);
                    set.insert(crate::voxel::CartesianPoint::new(x.round() as i64, y.round() as i64, z.round() as i64));
                }
            }
        }
        self.insert(id, crate::three_d::Object3D::from_voxels(set));
        Ok(())
    }
    /// Import STEP as voxel object (bounding box approximation).
    pub fn import_step<P: AsRef<Path>>(&mut self, id: String, path: P) -> std::io::Result<()> {
        let content = std::fs::read_to_string(path)?;
        let mut set = crate::voxel::CartesianCoordinateSet::new();
        let mut min = crate::voxel::CartesianPoint::new(i64::MAX, i64::MAX, i64::MAX);
        let mut max = crate::voxel::CartesianPoint::new(i64::MIN, i64::MIN, i64::MIN);
        for line in content.lines() {
            if line.contains("CARTESIAN_POINT") {
                if let Some(start) = line.find('(') {
                    if let Some(end) = line.rfind(')') {
                        let coords: Vec<f64> = line[start + 1..end].split(',').filter_map(|s| s.trim().parse().ok()).collect();
                        if coords.len() >= 3 {
                            let p = crate::voxel::CartesianPoint::new(coords[0].round() as i64, coords[1].round() as i64, coords[2].round() as i64);
                            min = min.min(p);
                            max = max.max(p);
                        }
                    }
                }
            }
        }
        if min.x <= max.x {
            for x in min.x..=max.x {
                for y in min.y..=max.y {
                    for z in min.z..=max.z {
                        set.insert(crate::voxel::CartesianPoint::new(x, y, z));
                    }
                }
            }
        }
        self.insert(id, crate::three_d::Object3D::from_voxels(set));
        Ok(())
    }
}
