use core::num;

use glam::{Vec3,};
use tobj::{load_obj, GPU_LOAD_OPTIONS};
use image::{Rgb,};


pub struct Mesh {
    pub verts: Vec<Vec3>,
    pub indices: Vec<(u32, u32, u32)>, // tris
    pub centroids: Vec<Vec3>,
    pub color: Rgb<u8>,
}

pub struct AABB {
    pub min_corner: Vec3,
    pub max_corner: Vec3,
}

pub struct BVHNode {
    aabb: AABB,
    tri_idx: i32,
    tri_num: i32,
}
pub struct Scene {
    pub meshes: Vec<Mesh>,
    pub bvh_parents: Vec<Vec<BVHNode>>, //im too lazy to create one mega BVH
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


            let mut localMesh = Mesh{verts: Vec::with_capacity(coords.len()/3), indices: Vec::with_capacity(indices.len()/3), color: color, centroids: Vec::with_capacity(indices.len()/3)};
            //println!("local verts {}.", localMesh.verts.len());
            for i in 0..coords.len()/3 {
                localMesh.verts.push(Vec3::new(coords[i*3], coords[i*3+1], coords[i*3+2]));
            }

            for i in 0..indices.len()/3 {
                localMesh.indices.push((indices[i*3], indices[i*3 + 1], indices[i*3+2]));
                let avg_x = (localMesh.verts.get(indices[i*3] as usize).expect("oof").x //wow...
                                    + localMesh.verts.get(indices[i*3 + 1] as usize).expect("oof").x
                                    + localMesh.verts.get(indices[i*3 + 2] as usize).expect("oof").x) / 3.0;
                
                let avg_y = (localMesh.verts.get(indices[i*3] as usize).expect("oof").y
                                    + localMesh.verts.get(indices[i*3 + 1] as usize).expect("oof").y
                                    + localMesh.verts.get(indices[i*3 + 2] as usize).expect("oof").y) / 3.0;
                
                let avg_z = (localMesh.verts.get(indices[i*3] as usize).expect("oof").z
                                    + localMesh.verts.get(indices[i*3 + 1] as usize).expect("oof").z
                                    + localMesh.verts.get(indices[i*3 + 2] as usize).expect("oof").z) / 3.0;

                localMesh.centroids.push(Vec3::new(avg_x, avg_y, avg_z));

                
            }
            meshes.push(localMesh);            
        }
        return Scene {meshes};
    }

    fn construct_bvh(meshes: &mut Vec<Mesh>) {
        

        for mesh in meshes {
            let numTris = mesh.indices.len();
            let mut baseAABBs: Vec<AABB> = Vec::with_capacity(numTris);
            for idx in &mesh.indices {
                // cancer
                let x0 = mesh.verts.get(idx.0 as usize).expect("Couldn't access vert.").x;
                let x1 = mesh.verts.get(idx.1 as usize).expect("Couldn't access vert.").x;
                let x2 = mesh.verts.get(idx.2 as usize).expect("Couldn't access vert.").x;

                let y0 = mesh.verts.get(idx.0 as usize).expect("Couldn't access vert.").y;
                let y1 = mesh.verts.get(idx.1 as usize).expect("Couldn't access vert.").y;
                let y2 = mesh.verts.get(idx.2 as usize).expect("Couldn't access vert.").y;

                let z0 = mesh.verts.get(idx.0 as usize).expect("Couldn't access vert.").z;
                let z1 = mesh.verts.get(idx.1 as usize).expect("Couldn't access vert.").z;
                let z2 = mesh.verts.get(idx.2 as usize).expect("Couldn't access vert.").z;

                let min_x = x0.min(x1).min(x2);
                let min_y = y0.min(y1).min(y2);
                let min_z = z0.min(z1).min(z2);
                
                let max_x = x0.max(x1).max(x2);
                let max_y = y0.max(y1).max(y2);
                let max_z = z0.max(z1).max(z2);

                baseAABBs.push(AABB{min_corner: Vec3::new(min_x, min_y, min_z), max_corner: Vec3::new(max_x, max_y, max_z)});
            }
 //                                              dawg what is this, why must rust do this
            let root_min_x = baseAABBs.iter().map(|aabb| aabb.min_corner.x).reduce(f32::min).expect("yup");
            let root_min_y = baseAABBs.iter().map(|aabb| aabb.min_corner.y).reduce(f32::min).expect("yup");
            let root_min_z = baseAABBs.iter().map(|aabb| aabb.min_corner.z).reduce(f32::min).expect("yup");

            let root_max_x = baseAABBs.iter().map(|aabb| aabb.max_corner.x).reduce(f32::max).expect("yup");
            let root_max_y = baseAABBs.iter().map(|aabb| aabb.max_corner.y).reduce(f32::max).expect("yup");
            let root_max_z = baseAABBs.iter().map(|aabb| aabb.max_corner.z).reduce(f32::max).expect("yup");
            // oh boy i love the alt key ^

            let root_AABB = AABB{min_corner: Vec3::new(root_min_x, root_min_y, root_min_z), max_corner: Vec3::new(root_max_x, root_max_y, root_max_z)};
            
            let tree: Vec<BVHNode> = Vec::new();
            let root_node = BVHNode{aabb: root_AABB, tri_idx: 0, tri_num: numTris as i32};

            /*
            split(index range, nodelist)
                get longest axis(index range) -> lambda
                sort(lambda), pre calc'd centroids
                add child AABBs to list
                split() left, right
             */



        }       
    }
}

fn split(mesh: &mut Mesh, idx_start: i32, count: i32, node_list: &mut Vec<BVHNode>, parent: &AABB) {
    let x_len = parent.max_corner.x - parent.min_corner.x;
    let y_len = parent.max_corner.y - parent.min_corner.y;
    let z_len = parent.max_corner.z - parent.min_corner.z;

    if x_len > y_len && x_len > z_len {
        let sort_func = |v1: &Vec3, v2: &Vec3| v1.x - v2.x;
    }
    else if y_len > x_len && y_len > z_len {
        let sort_func = |v1: &Vec3, v2: &Vec3| v1.y - v2.y;
    }
    else {
        let sort_func = |v1: &Vec3, v2: &Vec3| v1.z - v2.z;
    }

    mesh.indices //nvm im stupid indices and centroids need to be swapped.
}

fn sort(mesh: &mut Mesh, sort_func: impl Fn(&Vec3, &Vec3) -> f32, start_idx: i32, end_idx: i32) {

}