use rebar_core::{self, cam::{Camera}, io, ray, scene::{self, Scene}};
use image::Rgb;
use glam::{Vec3};

fn main() -> Result<(), Box<dyn std::error::Error>>{
    /*
    let w = 256;
    let h = 256;

    let mut vec: Vec<Rgb<u8>> = vec![Rgb([0,0,0]); w*h];
    for x in 0..w {
        for y in 0..h {
            if x <32 && y < 64 {
                //println!("{}", y*w + x);
                vec[y*w + x] = Rgb([0, 255, 255]);
            }
            else {
                vec[y*w + x] = Rgb([0, 0, 0]);
            }
        }
    }

    io::save_img(&vec, w, h, "test.png")?;
    */

    //io::create_test_image();
    //testVec();
    testBasicBoxRaycast();

    Ok(())
}

fn testVec() {
    let up = ray::Ray {origin: ray::Vec3::new(0.0, 0.0, 0.0) , dir: ray::Vec3::new(0.0, 0.0, 1.0)};
    let tri: [ray::Vec3; 3] = [ray::Vec3::new(-1.0, -1.0, 1.0), 
                                ray::Vec3::new(1.0, -1.0, 1.0), 
                                ray::Vec3::new(0.0, 1.0, 1.0)];
    let result: Option<ray::Vec3> = up.triangle_intersect(&tri);
    if result.is_some() {
        println!("{:?}", result.unwrap());
    }
    else {
        println!("no intersection");
    }
}

fn testBasicBoxRaycast() {
    let s = Scene::from_obj("./cub.obj");

    let yRes: usize = 1024;
    let xRes: usize = 1024;
    let mut cam = Camera::new(90.0, xRes, yRes);
    cam.set_pos(Vec3::new(0.0, 0.0, 10.0));
    cam.set_rot_eulerYXZ(Vec3::new(0.0, 0.0, 0.0));

    let mut imgArr: Vec<Rgb<u8>> = vec![Rgb([0, 0, 0]); (xRes as usize * yRes as usize)];
    for x in 0..xRes {
        for y in 0..yRes {
            let color: Rgb<u8> = cam.raycast_pixel(x, y, &s);
            imgArr[((y * xRes) as usize + x as usize)] = color;
            //println!("pixel: {}, {}", x, y);
        }
    }

    io::save_img(&imgArr, xRes as usize, yRes as usize, "raycast.png").expect("Couldn't save image");
}