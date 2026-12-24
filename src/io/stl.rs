use crate::voxel::CartesianPoint;
use crate::world::World;
use std::fs::File;
use std::io::{BufWriter, Write};
use std::path::Path;
impl World {
    /// Export the specified object as binary STL.
    pub fn export_stl<P: AsRef<Path>>(&self, id: &str, path: P) -> std::io::Result<()> {
        let obj = self.get(id).ok_or_else(|| std::io::Error::new(std::io::ErrorKind::NotFound, "object not found"))?;
        let voxels = obj.voxels();
        let (min, max) = voxels.bounds().ok_or_else(|| std::io::Error::new(std::io::ErrorKind::InvalidData, "empty voxels"))?;
        let mut file = BufWriter::new(File::create(path)?);
        file.write_all(&[0u8; 80])?;
        let triangles = voxels.len() * 12;
        file.write_all(&(triangles as u32).to_le_bytes())?;
        for p in voxels.iter() {
            write_cube_stl(&mut file, p, min)?;
        }
        Ok(())
    }
}
fn write_cube_stl(file: &mut BufWriter<File>, p: &CartesianPoint, origin: CartesianPoint) -> std::io::Result<()> {
    let x = (p.x - origin.x) as f32;
    let y = (p.y - origin.y) as f32;
    let z = (p.z - origin.z) as f32;
    let s = 1.0f32;
    let v: [[f32; 3]; 8] = [[x, y, z], [x + s, y, z], [x + s, y + s, z], [x, y + s, z], [x, y, z + s], [x + s, y, z + s], [x + s, y + s, z + s], [x, y + s, z + s]];
    let faces: [([f32; 3], [usize; 4]); 6] = [([0.0, 0.0, -1.0], [0, 3, 2, 1]), ([0.0, 0.0, 1.0], [4, 5, 6, 7]), ([0.0, -1.0, 0.0], [0, 1, 5, 4]), ([0.0, 1.0, 0.0], [2, 3, 7, 6]), ([-1.0, 0.0, 0.0], [0, 4, 7, 3]), ([1.0, 0.0, 0.0], [1, 2, 6, 5])];
    for (normal, idx) in faces {
        let a = v[idx[0]];
        let b = v[idx[1]];
        let c = v[idx[2]];
        let d = v[idx[3]];
        let tris: [[f32; 3]; 3] = [a, b, c];
        write_tri(file, normal, tris)?;
        let tris2: [[f32; 3]; 3] = [a, c, d];
        write_tri(file, normal, tris2)?;
    }
    Ok(())
}
fn write_tri(file: &mut BufWriter<File>, normal: [f32; 3], tri: [[f32; 3]; 3]) -> std::io::Result<()> {
    file.write_all(&normal[0].to_le_bytes())?;
    file.write_all(&normal[1].to_le_bytes())?;
    file.write_all(&normal[2].to_le_bytes())?;
    for vertex in tri {
        file.write_all(&vertex[0].to_le_bytes())?;
        file.write_all(&vertex[1].to_le_bytes())?;
        file.write_all(&vertex[2].to_le_bytes())?;
    }
    file.write_all(&0u16.to_le_bytes())?;
    Ok(())
}
