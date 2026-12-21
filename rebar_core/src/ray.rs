use std::panic::PanicHookInfo;

use glam::Vec3 as v3;
#[derive(Debug, Copy, Clone)]

pub struct Vec3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

impl Vec3 {
    pub fn new(x: f32, y: f32, z: f32) -> Self {
        Self {x, y, z}
    }

    pub fn from_Vec3(v: v3) -> Self {
        Self {x: v.x, y: v.y, z: v.z}
    }

    pub fn cross(v1: Vec3, v2: Vec3) -> Vec3 {
        Vec3::new(
            v1.y*v2.z - v1.z*v2.y,
            v1.z*v2.x - v1.x*v2.z,
            v1.x*v2.y - v1.y*v2.x 
        )
    }

    pub fn normalized(&self) -> Vec3 {
        let len: f32 = (self.x*self.x + self.y*self.y + self.z*self.z).sqrt();
        Vec3::new(self.x / len, self.y / len, self.z / len)
    }

    pub fn dot(v1: Vec3, v2: Vec3) -> f32 {
        v1.x*v2.x + v1.y*v2.y + v1.z*v2.z
    }

    pub fn add(v1: Vec3, v2: Vec3) -> Vec3 {
        Vec3::new(
            v1.x + v2.x,
            v1.y + v2.y,
            v1.z + v2.z
        )
    }

    pub fn sub(v1: Vec3, v2: Vec3) ->  Vec3 {
        Vec3::new(
            v1.x - v2.x,
            v1.y - v2.y,
            v1.z - v2.z
        )
    }

    pub fn mul(v1: Vec3, k: f32) -> Vec3 {
        Vec3::new(
            v1.x * k, v1.y * k, v1.z * k
        )
    }

    pub fn test() {
        println!("{:?}", Vec3::cross(Vec3::new(1.0, 0.0, 0.0), Vec3::new(0.0, 1.0, 0.0)));
    }
}

pub struct Ray {
    pub origin: Vec3,
    pub dir: Vec3,
}

impl Ray {
    pub fn from_vec3(o: v3, dir: v3) -> Self {
        Self {origin: Vec3{x: o.x, y: o.y, z: o.z}, dir: Vec3{x: dir.x, y: dir.y, z: dir.z}}
    }

    pub fn triangle_intersect(&self, triangle: &[Vec3; 3]) -> Option<Vec3> {
        //moller trumbore
        let E1 = Vec3::sub(triangle[1], triangle[0]);
        let E2: Vec3 = Vec3::sub(triangle[2], triangle[0]);
        let T: Vec3 = Vec3::sub(self.origin, triangle[0]);
        let P: Vec3 = Vec3::cross(self.dir, E2);
        let Q: Vec3 = Vec3::cross(T, E1);

        let p_dot_e1 = Vec3::dot(P, E1);

        //parallel check
        if p_dot_e1.abs() < 1e-8 {
            return None
        }

        let t: f32 = Vec3::dot(Q, E2) / p_dot_e1;
        let u: f32 = Vec3::dot(P, T) / p_dot_e1;
        let v: f32 = Vec3::dot(Q, self.dir) / p_dot_e1;

        //println!("t: {}, u: {}, v: {}", t, u, v);

        if t >= 0.0 && u >= 0.0 && v >= 0.0 && u + v <= 1.0 {
            Some(Vec3::add(self.origin, Vec3::mul(self.dir, t)))
        }
        else {
            None
        }

    }
}

//pub fn triangle_intersect(origin: &[f32, 3], )