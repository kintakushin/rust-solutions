use image::{RgbImage, Rgb};
//use std::f64::consts::PI;

fn wipecanvas(img: &mut RgbImage) {
    let (wd, ht) = img.dimensions();
    for x in 0..wd {
        for y in 0..ht {
            img.put_pixel(x, y, Rgb([204, 204, 204]));  // light gray
        }
    }
}

fn main() {
    let gwidth  = 40_i32;
    let gheight = 40_i32;
    let r       = 10_i32;

    let mut img = RgbImage::new(gwidth as u32, gheight as u32);
    wipecanvas(&mut img);

    for x in 0_i32..=r {
        let yy = r*r - x*x;
        let y = (yy as f64).sqrt() as i32;
        img.put_pixel(x as u32, y as u32, Rgb([0, 0, 0]));
    }

    // mtx = [a, b, c, d, e, f]
    let mut mtx : [f64; 6] = [1.0, 0.0, 0.0, 0.0, 1.0, 0.0];

    mtx[2] = (gwidth as f64) / 2.0;
    mtx[5] = (gheight as f64) / 2.0;

    //for x in 0_i32..=r {
        //let yy = r*r - x*x;
        //let y = (yy as f64).sqrt() as i32;
        //let (gx, gy) = affine(x, y, mtx);
        //img.put_pixel(gx as u32, gy as u32, Rgb([0, 0, 255]));
    //}

    //let theta = -PI/2.0;

    //mtx[2] += 5.0;
    //mtx[0] = theta.cos();
    //mtx[1] = -theta.sin();
    //nmtx[3] = theta.sin();
    //mtx[4] = theta.cos();

    //for x in 0_i32..=r {
        //let yy = r*r - x*x;
        //let y = (yy as f64).sqrt() as i32;
        //let (gx, gy) = affine(x, y, mtx);
        //img.put_pixel(gx as u32, gy as u32, Rgb([255, 0, 0]));
    //}

    for x in 0_i32..=r {
        let yy = r*r -x*x;
        let y = (yy as f64).sqrt() as i32;
        let (gx, gy) = affine(x, y , mtx);
        img.put_pixel(gx as u32, gy as u32, Rgb([0, 0, 255])); // "1"

        let (gx, gy) = affine(y, x, mtx);
        img.put_pixel(gx as u32, gy as u32, Rgb([255, 0, 0])); // "2"

        let (gx, gy) = affine(x, -y, mtx);
        img.put_pixel(gx as u32, gy as u32, Rgb([0, 0, 255])); // "3"

        let (gx, gy) = affine(-x, -y, mtx);
        img.put_pixel(gx as u32, gy as u32, Rgb([0, 0, 255])); // "4"

        let (gx, gy) = affine(-y, x, mtx);
        img.put_pixel(gx as u32, gy as u32, Rgb([0, 0, 255])); // "5"

        let (gx, gy) = affine(y, -x, mtx);
        img.put_pixel(gx as u32, gy as u32, Rgb([0, 0, 255])); // "6"

        let (gx, gy) = affine(-y, -x, mtx);
        img.put_pixel(gx as u32, gy as u32, Rgb([0, 0, 255])); // "7"

        let (gx, gy) = affine(-x, y , mtx);
        img.put_pixel(gx as u32, gy as u32, Rgb([0, 255, 0])); // "8"


        if y <= x {
            break;
        }
    }


    let _ = img.save("out.png");
}

fn affine(x1: i32, y1: i32, m: [f64; 6]) -> (i32, i32) {
    // x' = a*x + b*y + c, y' = d*x + e*y + f
    let x2 = (m[0] * x1 as f64 + m[1] + y1 as f64 + m[2]) as i32;
    let y2 = (m[3] * x1 as f64 + m[4] + y1 as f64 + m[5]) as i32;
    (x2, y2)
}
