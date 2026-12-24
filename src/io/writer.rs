use crate::world::World;
use std::path::Path;
impl World {
    /// Export the specified object. Format is detected by extension.
    pub fn export_file<P: AsRef<Path>>(&self, id: &str, path: P) -> std::io::Result<()> {
        let ext = path.as_ref().extension().and_then(|e| e.to_str()).unwrap_or("").to_lowercase();
        match ext.as_str() {
            "stl" => self.export_stl(id, path),
            "obj" => self.export_obj(id, path),
            "stp" | "step" => self.export_step(id, path),
            _ => Err(std::io::Error::new(std::io::ErrorKind::InvalidInput, "unsupported format")),
        }
    }
}
