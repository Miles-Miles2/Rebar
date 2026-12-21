use std::f32::consts::PI;
use glam::{Vec3, Mat4, Quat, EulerRot};
use image::Rgb;
use image::codecs::qoi;
use crate::scene::Scene;
use crate::ray::{Ray, Vec3 as CustomVec3};
pub struct Camera {
    fov: f32,
    x_res: u16,
    y_res: u16,
    spread_angle: f32,
    pos: Vec3,
    rot: Quat,
}

impl Camera {
    pub fn new(fov: f32, x_res: u16, y_res: u16) -> Self{
        let angle: f32 = fov/x_res as f32;
        Self {fov: fov, x_res: x_res, y_res: y_res, spread_angle: angle, pos: Vec3::ZERO, rot: Quat::from_euler(EulerRot::YXZ, 0.0, 0.0, 0.0)}
    }

    pub fn set_pos(&mut self, pos: Vec3) {
        self.pos = pos;
    }

    pub fn set_rot_eulerYXZ(&mut self, rotVec: Vec3) {
        self.rot = Quat::from_euler(EulerRot::YXZ, rotVec.x, rotVec.y, rotVec.z);
    }

    pub fn raycast_pixel(&self, x: u16, y: u16, scene: &Scene) -> Rgb<u8>{
        let xAngle = ((x as f32 - (self.x_res as f32/2.0) ) * self.spread_angle).to_radians();
        let yAngle = ((y as f32 - (self.y_res as f32/2.0) ) * self.spread_angle).to_radians();
        let rayRot = self.rot * Quat::from_axis_angle(Vec3::Y, yAngle) * Quat::from_axis_angle(Vec3::X, xAngle);

        let dir = rayRot * Vec3::Z;

        let r: Ray = Ray::from_vec3(self.pos, dir);

        for mesh  in &scene.meshes {
            for indices in &mesh.indices{
                let tri = [CustomVec3::from_Vec3(mesh.verts[indices.0 as usize]), CustomVec3::from_Vec3(mesh.verts[indices.1 as usize]), CustomVec3::from_Vec3(mesh.verts[indices.2 as usize])];
                if r.triangle_intersect(&tri).is_some() {
                    return mesh.color;
                }
            }
        }
        return Rgb([0,0,0]);
    }
}