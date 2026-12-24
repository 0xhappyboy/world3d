use crate::{three_d::Object3D, world::World};
impl World {
    /// Iterate over all objects.
    pub fn iter(&self) -> impl Iterator<Item = (&String, &Object3D)> {
        self.objects_iter()
    }
    /// Iterate over all objects with mutable access.
    pub fn iter_mut(&mut self) -> impl Iterator<Item = (&String, &mut Object3D)> {
        self.objects_iter_mut()
    }
}
