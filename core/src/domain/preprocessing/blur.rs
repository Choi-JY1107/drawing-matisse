use image::{DynamicImage, GrayImage, Luma};

pub fn to_grayscale(img: &DynamicImage) -> GrayImage {
    img.to_luma8()
}

pub fn apply_gaussian_blur(gray: &GrayImage, sigma: f64) -> GrayImage {
    let (width, height) = gray.dimensions();
    let kernel_size = ((sigma * 6.0).ceil() as usize) | 1;
    let half = kernel_size / 2;

    let kernel = build_gaussian_kernel(kernel_size, sigma);
    let temp = blur_horizontal(gray, &kernel, half);
    blur_vertical(&temp, &kernel, half, width, height)
}

fn build_gaussian_kernel(size: usize, sigma: f64) -> Vec<f64> {
    let half = size / 2;
    let mut kernel = vec![0.0; size];
    let mut sum = 0.0;

    for (i, k) in kernel.iter_mut().enumerate() {
        let x = i as f64 - half as f64;
        let val = (-x * x / (2.0 * sigma * sigma)).exp();
        *k = val;
        sum += val;
    }

    for k in kernel.iter_mut() {
        *k /= sum;
    }

    kernel
}

fn blur_horizontal(gray: &GrayImage, kernel: &[f64], half: usize) -> Vec<f64> {
    let (width, height) = gray.dimensions();
    let w = width as i32;
    let h = height as i32;
    let mut temp = vec![0.0; (width * height) as usize];

    for y in 0..h {
        for x in 0..w {
            let mut val = 0.0;
            for (i, &k) in kernel.iter().enumerate() {
                let nx = (x + i as i32 - half as i32).clamp(0, w - 1);
                let pixel = gray.get_pixel(nx as u32, y as u32).0[0] as f64;
                val += pixel * k;
            }
            temp[(y * w + x) as usize] = val;
        }
    }

    temp
}

fn blur_vertical(temp: &[f64], kernel: &[f64], half: usize, width: u32, height: u32) -> GrayImage {
    let w = width as i32;
    let h = height as i32;
    let mut result = GrayImage::new(width, height);

    for y in 0..h {
        for x in 0..w {
            let mut val = 0.0;
            for (i, &k) in kernel.iter().enumerate() {
                let ny = (y + i as i32 - half as i32).clamp(0, h - 1);
                val += temp[(ny * w + x) as usize] * k;
            }
            result.put_pixel(x as u32, y as u32, Luma([val as u8]));
        }
    }

    result
}
