use image::GrayImage;

pub fn compute_sobel_edges(gray: &GrayImage, threshold_percentile: f64) -> (Vec<bool>, Vec<f64>) {
    let (width, height) = gray.dimensions();
    let magnitudes = compute_gradient_magnitudes(gray);
    let threshold = find_threshold(&magnitudes, threshold_percentile);
    let edges = apply_threshold(&magnitudes, threshold, width, height);
    (edges, magnitudes)
}

/// Sobel with gradient directions (for NMS)
pub fn compute_sobel_with_directions(
    gray: &GrayImage,
    threshold_percentile: f64,
) -> (Vec<bool>, Vec<f64>, Vec<f64>) {
    let (width, height) = gray.dimensions();
    let (magnitudes, directions) = compute_gradients_with_directions(gray);
    let threshold = find_threshold(&magnitudes, threshold_percentile);
    let edges = apply_threshold(&magnitudes, threshold, width, height);
    (edges, magnitudes, directions)
}

fn compute_gradient_magnitudes(gray: &GrayImage) -> Vec<f64> {
    let (width, height) = gray.dimensions();
    let w = width as i32;
    let h = height as i32;
    let mut magnitudes = vec![0.0; (width * height) as usize];

    let get_pixel = |x: i32, y: i32| -> f64 {
        gray.get_pixel(x.clamp(0, w - 1) as u32, y.clamp(0, h - 1) as u32)
            .0[0] as f64
    };

    for y in 0..h {
        for x in 0..w {
            let gx = -get_pixel(x - 1, y - 1) - 2.0 * get_pixel(x - 1, y) - get_pixel(x - 1, y + 1)
                + get_pixel(x + 1, y - 1)
                + 2.0 * get_pixel(x + 1, y)
                + get_pixel(x + 1, y + 1);

            let gy = -get_pixel(x - 1, y - 1) - 2.0 * get_pixel(x, y - 1) - get_pixel(x + 1, y - 1)
                + get_pixel(x - 1, y + 1)
                + 2.0 * get_pixel(x, y + 1)
                + get_pixel(x + 1, y + 1);

            magnitudes[(y * w + x) as usize] = (gx * gx + gy * gy).sqrt();
        }
    }

    magnitudes
}

fn compute_gradients_with_directions(gray: &GrayImage) -> (Vec<f64>, Vec<f64>) {
    let (width, height) = gray.dimensions();
    let w = width as i32;
    let h = height as i32;
    let size = (width * height) as usize;
    let mut magnitudes = vec![0.0; size];
    let mut directions = vec![0.0; size];

    let get_pixel = |x: i32, y: i32| -> f64 {
        gray.get_pixel(x.clamp(0, w - 1) as u32, y.clamp(0, h - 1) as u32)
            .0[0] as f64
    };

    for y in 0..h {
        for x in 0..w {
            let gx = -get_pixel(x - 1, y - 1) - 2.0 * get_pixel(x - 1, y) - get_pixel(x - 1, y + 1)
                + get_pixel(x + 1, y - 1)
                + 2.0 * get_pixel(x + 1, y)
                + get_pixel(x + 1, y + 1);

            let gy = -get_pixel(x - 1, y - 1) - 2.0 * get_pixel(x, y - 1) - get_pixel(x + 1, y - 1)
                + get_pixel(x - 1, y + 1)
                + 2.0 * get_pixel(x, y + 1)
                + get_pixel(x + 1, y + 1);

            let idx = (y * w + x) as usize;
            magnitudes[idx] = (gx * gx + gy * gy).sqrt();
            directions[idx] = gy.atan2(gx);
        }
    }

    (magnitudes, directions)
}

fn find_threshold(magnitudes: &[f64], percentile: f64) -> f64 {
    let mut sorted: Vec<f64> = magnitudes.iter().copied().filter(|&m| m > 0.0).collect();

    if sorted.is_empty() {
        return 0.0;
    }

    sorted.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let idx = ((sorted.len() as f64 * percentile / 100.0) as usize).min(sorted.len() - 1);
    sorted[idx]
}

fn apply_threshold(magnitudes: &[f64], threshold: f64, width: u32, height: u32) -> Vec<bool> {
    let w = width as i32;
    let h = height as i32;

    magnitudes
        .iter()
        .enumerate()
        .map(|(i, &mag)| {
            let x = (i as i32) % w;
            let y = (i as i32) / w;
            let is_edge = mag > threshold;
            let not_border = x > 0 && x < w - 1 && y > 0 && y < h - 1;
            is_edge && not_border
        })
        .collect()
}
