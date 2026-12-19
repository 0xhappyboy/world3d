use super::Face;
/// A collection of faces forming a shell.
#[derive(Debug, Clone, Default)]
pub struct Shell {
    id: u64,
    faces: Vec<Face>,
}
impl Shell {
    /// Create an empty shell with the given id.
    pub fn new(id: u64) -> Self {
        Self { id, faces: Vec::new() }
    }
    /// The shell id.
    pub fn id(&self) -> u64 {
        self.id
    }
    /// Add a face to the shell.
    pub fn add_face(&mut self, face: Face) {
        self.faces.push(face);
    }
    /// All faces in the shell.
    pub fn faces(&self) -> &[Face] {
        &self.faces
    }
    /// Number of faces.
    pub fn len(&self) -> usize {
        self.faces.len()
    }
    /// Whether the shell is empty.
    pub fn is_empty(&self) -> bool {
        self.faces.is_empty()
    }
}
