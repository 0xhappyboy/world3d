use crate::{three_d::Object3D, world::World};
impl World {
    /// Get an object by id.
    pub fn get(&self, id: &str) -> Option<&Object3D> {
        self.objects_get(id)
    }
    /// Get a mutable object by id.
    pub fn get_mut(&mut self, id: &str) -> Option<&mut Object3D> {
        self.objects_get_mut(id)
    }
    /// Number of objects in the world.
    pub fn len(&self) -> usize {
        self.objects_len()
    }
    /// Whether the world is empty.
    pub fn is_empty(&self) -> bool {
        self.objects_is_empty()
    }
}
