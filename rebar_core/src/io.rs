use image::{RgbImage, Rgb};


pub fn create_test_image() -> Result<(), Box<dyn std::error::Error>>{
    let mut img = RgbImage::new(256, 256);
    for x in 0..256 {
        for y in 0..256 {
            if (x < 32 && y < 32) {
                img.put_pixel(x, y, Rgb([255, 255, 255]));
            }
            
        }
    }

    img.save("test.png")?;

    Ok(())
}

pub fn save_img(arr: &Vec<Rgb<u8>>, width: usize, height: usize, path: &str ) -> Result<(), Box<dyn std::error::Error>>{
    if (arr.len() != (width*height) as usize) {
        return Err("width * height did not match vector length.".into());
    }
    
    let mut raw: Vec<u8> = vec![0; (width*height*3) as usize];

    for i in 0..arr.len() {
        raw[i*3] = arr[i].0[0];
        raw[i*3+1] = arr[i].0[1];
        raw[i*3+2] = arr[i].0[2];
    }
    
    let img = RgbImage::from_vec(width as u32, height as u32, raw);
    if img.is_some() {
        img.unwrap().save(path)?;
    }
    Ok(())
}