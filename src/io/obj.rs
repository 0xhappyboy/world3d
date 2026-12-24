use crate::voxel::CartesianPoint;
use crate::world::World;
use std::fs::File;
use std::io::{BufWriter, Write};
use std::path::Path;
impl World {
    /// Export the specified object as OBJ.
    pub fn export_obj<P: AsRef<Path>>(&self, id: &str, path: P) -> std::io::Result<()> {
        let obj = self.get(id).ok_or_else(|| std::io::Error::new(std::io::ErrorKind::NotFound, "object not found"))?;
        let voxels = obj.voxels();
        let (min, max) = voxels.bounds().ok_or_else(|| std::io::Error::new(std::io::ErrorKind::InvalidData, "empty voxels"))?;
        let mut file = BufWriter::new(File::create(path)?);
        writeln!(file, "# world3d OBJ export")?;
        let mut vertex_count = 0;
        for p in voxels.iter() {
            write_cube_obj(&mut file, p, min, &mut vertex_count)?;
        }
        Ok(())
    }
}
fn write_cube_obj(file: &mut BufWriter<File>, p: &CartesianPoint, origin: CartesianPoint, vertex_count: &mut usize) -> std::io::Result<()> {
    let x = (p.x - origin.x) as f64;
    let y = (p.y - origin.y) as f64;
    let z = (p.z - origin.z) as f64;
    let s = 1.0f64;
    let v = [(x, y, z), (x + s, y, z), (x + s, y + s, z), (x, y + s, z), (x, y, z + s), (x + s, y, z + s), (x + s, y + s, z + s), (x, y + s, z + s)];
    for (vx, vy, vz) in v {
        writeln!(file, "v {} {} {}", vx, vy, vz)?;
    }
    let base = *vertex_count + 1;
    let faces = [[base + 1, base + 4, base + 3, base + 2], [base + 5, base + 6, base + 7, base + 8], [base + 1, base + 2, base + 6, base + 5], [base + 3, base + 4, base + 8, base + 7], [base + 1, base + 5, base + 8, base + 4], [base + 2, base + 3, base + 7, base + 6]];
    for f in faces {
        writeln!(file, "f {} {} {} {}", f[0], f[1], f[2], f[3])?;
    }
    *vertex_count += 8;
    Ok(())
}
