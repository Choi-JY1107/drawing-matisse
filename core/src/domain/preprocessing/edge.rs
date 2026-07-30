use crate::domain::point::Point;
use image::GrayImage;

/// 폴리라인이 지나는 위치들의 gradient magnitude 평균.
/// 선 두께 계산(pipeline)과 선 선택 점수(selection)가 함께 쓴다.
pub fn average_magnitude(polyline: &[Point], magnitudes: &[f64], width: u32) -> f64 {
    if polyline.is_empty() {
        return 0.0;
    }

    let w = width as usize;
    let sum: f64 = polyline
        .iter()
        .map(|p| {
            let idx = p.y as usize * w + p.x as usize;
            magnitudes.get(idx).copied().unwrap_or(0.0)
        })
        .sum();

    sum / polyline.len() as f64
}

pub fn compute_sobel_edges(gray: &GrayImage, threshold_percentile: f64) -> (Vec<bool>, Vec<f64>) {
    let (width, height) = gray.dimensions();
    let magnitudes = compute_gradient_magnitudes(gray);
    let threshold = find_threshold(&magnitudes, threshold_percentile);
    let edges = apply_threshold(&magnitudes, threshold, width, height);
    (edges, magnitudes)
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

/// 백분위 상한. 100이면 임계값이 최대 magnitude가 되어
/// `mag > threshold`를 만족하는 픽셀이 하나도 없다 (빈 결과).
const MAX_PERCENTILE: f64 = 99.5;

fn find_threshold(magnitudes: &[f64], percentile: f64) -> f64 {
    let mut sorted: Vec<f64> = magnitudes.iter().copied().filter(|&m| m > 0.0).collect();

    if sorted.is_empty() {
        return 0.0;
    }

    sorted.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let clamped = percentile.clamp(0.0, MAX_PERCENTILE);
    let idx = ((sorted.len() as f64 * clamped / 100.0) as usize).min(sorted.len() - 1);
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
