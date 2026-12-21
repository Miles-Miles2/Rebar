use glam::{Vec3,};
use tobj::{load_obj, GPU_LOAD_OPTIONS};
use image::{Rgb,};


pub struct Mesh {
    pub verts: Vec<Vec3>,
    pub indices: Vec<(u32, u32, u32)>,
    pub color: Rgb<u8>,
}
pub struct Scene {
    pub meshes: Vec<Mesh>,
}

impl Scene {
    pub fn from_obj(path: &str) -> Self{
        let (models, materials) = load_obj(path, &GPU_LOAD_OPTIONS).expect("Unable to read .obj.");
        let materials = materials.expect("Unable to load material.");
        let mut meshes: Vec<Mesh> = Vec::with_capacity(models.len());
        for (idx, model) in models.iter().enumerate() {
            let coords: &Vec<f32> = &model.mesh.positions;
            let indices: &Vec<u32> = &model.mesh.indices;

            //println!("idx {} has {} vertices.", idx, coords.len()/3);
            if coords.len() <= 0 || indices.len() <= 0 {
                println!("Model {} had no mesh data.", idx);
                continue;
            }

            let color = match model.mesh.material_id {
                Some(id) => {
                    if let Some(diff) = materials[id].diffuse {
                        Rgb([(diff[0]*255.0) as u8, (diff[1]*255.0) as u8, (diff[2]*255.0) as u8])
                    }
                    else {
                        Rgb([255, 255, 255])
                    }
                    
                },
                _ => Rgb([255, 255, 255]),
            };

            let mut localMesh = Mesh{verts: Vec::with_capacity(coords.len()/3), indices: Vec::with_capacity(indices.len()/3), color: color};
            println!("local verts {}.", localMesh.verts.len());
            for i in 0..coords.len()/3 {
                localMesh.verts.push(Vec3::new(coords[i*3], coords[i*3+1], coords[i*3+2]));
            }

            for i in 0..indices.len()/3 {
                localMesh.indices.push((indices[i*3], indices[i*3 + 1], indices[i*3+2]));    
            }
            meshes.push(localMesh);            
        }
        return Scene {meshes};
    }
}