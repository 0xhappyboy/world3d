#[cfg(test)]
mod tests {
    use kiss3d::camera::ArcBall;
    use kiss3d::event::{Action, WindowEvent};
    use kiss3d::light::Light;
    use kiss3d::nalgebra::{Point3, Translation3, UnitQuaternion, Vector3};
    use kiss3d::scene::SceneNode;
    use kiss3d::window::Window;
    use world3d::{
        brep::Point3d,
        unit::PhysicalUnit,
        voxel::CartesianPoint,
        world::{
            World,
            presets::{create_column, create_plate, create_topo_cylinder, create_topo_l_bracket, create_topo_stepped_pyramid},
        },
    };
    fn render_kiss3d(world: &mut World) {
        let mut window = Window::new("world3d");
        window.set_light(Light::StickToCamera);
        let extent = world.x().max(world.y()).max(world.z()) as f32;
        let axis_len = extent * 0.6;
        let mut scene_group = window.add_group();
        draw_axis(&mut scene_group, Point3::origin(), Point3::new(axis_len, 0.0, 0.0), 1.0, 0.0, 0.0);
        draw_axis(&mut scene_group, Point3::origin(), Point3::new(0.0, axis_len, 0.0), 0.0, 1.0, 0.0);
        draw_axis(&mut scene_group, Point3::origin(), Point3::new(0.0, 0.0, axis_len), 0.0, 0.0, 1.0);
        let grid_step = 10.0;
        let grid_count = (axis_len / grid_step) as i32;
        for i in -grid_count..=grid_count {
            let pos = i as f32 * grid_step;
            draw_grid_line(&mut scene_group, Point3::new(pos, 0.0, -axis_len), Point3::new(pos, 0.0, axis_len));
            draw_grid_line(&mut scene_group, Point3::new(-axis_len, 0.0, pos), Point3::new(axis_len, 0.0, pos));
        }
        let mut obj_group = window.add_group();
        let mut nodes: Vec<SceneNode> = Vec::new();
        for (id, obj) in world.iter() {
            let voxels = obj.voxels();
            if voxels.is_empty() {
                continue;
            }
            let (min, max) = voxels.bounds().unwrap();
            let cx = (min.x + max.x) as f32 / 2.0;
            let cy = (min.y + max.y) as f32 / 2.0;
            let cz = (min.z + max.z) as f32 / 2.0;
            for p in voxels.iter() {
                let mut s = obj_group.add_sphere(0.08);
                s.set_color(1.0, 0.5, 0.0);
                s.set_local_translation(Translation3::new(p.x as f32 - cx, p.y as f32 - cy, p.z as f32 - cz));
                nodes.push(s);
            }
        }
        let mut camera = ArcBall::new(Point3::new(axis_len, axis_len, axis_len), Point3::origin());
        let rotation = UnitQuaternion::from_axis_angle(&Vector3::y_axis(), 0.005);
        let mut drag_start: Option<(f64, f64)> = None;
        let mut obj_offset = Vector3::zeros();
        while window.render_with_camera(&mut camera) {
            for event in window.events().iter() {
                match event.value {
                    WindowEvent::MouseButton(_, Action::Press, _) => {
                        drag_start = window.cursor_pos();
                    }
                    WindowEvent::MouseButton(_, Action::Release, _) => {
                        drag_start = None;
                    }
                    WindowEvent::CursorPos(x, y, _) => {
                        if let Some((sx, sy)) = drag_start {
                            let dx = (x - sx) as f32 * 0.05;
                            let dy = (y - sy) as f32 * 0.05;
                            obj_offset.x += dx;
                            obj_offset.y -= dy;
                            drag_start = Some((x, y));
                        }
                    }
                    _ => {}
                }
            }
            obj_group.set_local_translation(Translation3::from(obj_offset));
            obj_group.prepend_to_local_rotation(&rotation);
        }
    }
    fn draw_axis(group: &mut kiss3d::scene::SceneNode, start: Point3<f32>, end: Point3<f32>, r: f32, g: f32, b: f32) {
        let mut cyl = group.add_cylinder(0.02, 1.0);
        cyl.set_color(r, g, b);
        let dir = end - start;
        let len = dir.norm();
        let mid = start + dir * 0.5;
        cyl.set_local_translation(Translation3::new(mid.x, mid.y, mid.z));
        let rot = UnitQuaternion::rotation_between(&Vector3::z_axis(), &dir.normalize()).unwrap_or(UnitQuaternion::identity());
        cyl.set_local_rotation(rot);
        cyl.set_local_scale(1.0, 1.0, len);
    }
    fn draw_grid_line(group: &mut kiss3d::scene::SceneNode, start: Point3<f32>, end: Point3<f32>) {
        let mut line = group.add_cylinder(0.005, 1.0);
        line.set_color(0.3, 0.3, 0.3);
        let dir = end - start;
        let len = dir.norm();
        let mid = start + dir * 0.5;
        line.set_local_translation(Translation3::new(mid.x, mid.y, mid.z));
        let rot = UnitQuaternion::rotation_between(&Vector3::z_axis(), &dir.normalize()).unwrap_or(UnitQuaternion::identity());
        line.set_local_rotation(rot);
        line.set_local_scale(1.0, 1.0, len);
    }
    #[test]
    fn test_render_world_kiss3d() {
        let mut world = World::new(PhysicalUnit::Millimeter, 100.0, 100.0, 100.0);
        world.create_box("box".to_string(), CartesianPoint::new(0, 0, 0), CartesianPoint::new(10, 10, 10));
        create_plate(&mut world, "plate".to_string());
        create_column(&mut world, "column".to_string());
        world.create_box_solid("solid".to_string(), Point3d::new(0.0, 0.0, 0.0), Point3d::new(8.0, 6.0, 4.0));
        create_topo_l_bracket(&mut world, "l_bracket".to_string());
        create_topo_stepped_pyramid(&mut world, "pyramid".to_string());
        create_topo_cylinder(&mut world, "cylinder".to_string());
        let obj = world.get_mut("solid").unwrap();
        obj.to_voxels();
        let obj = world.get_mut("l_bracket").unwrap();
        obj.to_voxels();
        let obj = world.get_mut("pyramid").unwrap();
        obj.to_voxels();
        let obj = world.get_mut("cylinder").unwrap();
        obj.to_voxels();
        render_kiss3d(&mut world);
    }
}
