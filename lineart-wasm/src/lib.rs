use wasm_bindgen::prelude::*;
use image::{DynamicImage, GenericImageView, GrayImage, Luma, RgbImage, Rgb};
use std::collections::VecDeque;
use std::io::Cursor;
use base64::{Engine as _, engine::general_purpose::STANDARD as BASE64};

// ============================================================
// Console logging for debugging
// ============================================================

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace = console)]
    fn log(s: &str);
}

macro_rules! console_log {
    ($($t:tt)*) => (log(&format_args!($($t)*).to_string()))
}

#[wasm_bindgen(start)]
pub fn init() {
    #[cfg(feature = "console_error_panic_hook")]
    console_error_panic_hook::set_once();
}

// ============================================================
// Point type
// ============================================================

#[derive(Clone, Copy, Debug, PartialEq)]
struct Point {
    x: f64,
    y: f64,
}

impl Point {
    fn new(x: f64, y: f64) -> Self {
        Self { x, y }
    }

    fn distance_to(&self, other: &Point) -> f64 {
        let dx = self.x - other.x;
        let dy = self.y - other.y;
        (dx * dx + dy * dy).sqrt()
    }

    fn perpendicular_distance(&self, line_start: &Point, line_end: &Point) -> f64 {
        let dx = line_end.x - line_start.x;
        let dy = line_end.y - line_start.y;
        let line_len_sq = dx * dx + dy * dy;

        if line_len_sq < 1e-10 {
            return self.distance_to(line_start);
        }

        let t = ((self.x - line_start.x) * dx + (self.y - line_start.y) * dy) / line_len_sq;
        let t_clamped = t.clamp(0.0, 1.0);

        let proj_x = line_start.x + t_clamped * dx;
        let proj_y = line_start.y + t_clamped * dy;

        ((self.x - proj_x).powi(2) + (self.y - proj_y).powi(2)).sqrt()
    }
}

// ============================================================
// Module: Image Processing
// ============================================================

mod image_processing {
    use super::*;

    pub fn decode_image(buffer: &[u8]) -> Option<DynamicImage> {
        image::load_from_memory(buffer).ok()
    }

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

        for i in 0..size {
            let x = i as f64 - half as f64;
            let val = (-x * x / (2.0 * sigma * sigma)).exp();
            kernel[i] = val;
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
}

// ============================================================
// Module: Edge Detection
// ============================================================

mod edge_detection {
    use super::*;

    pub fn compute_sobel_edges(gray: &GrayImage, threshold_percentile: f64) -> Vec<bool> {
        let (width, height) = gray.dimensions();
        let magnitudes = compute_gradient_magnitudes(gray);
        let threshold = find_threshold(&magnitudes, threshold_percentile);
        apply_threshold(&magnitudes, threshold, width, height)
    }

    /// Sobel with gradient directions (for NMS)
    pub fn compute_sobel_with_directions(gray: &GrayImage, threshold_percentile: f64) -> (Vec<bool>, Vec<f64>, Vec<f64>) {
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
            gray.get_pixel(x.clamp(0, w - 1) as u32, y.clamp(0, h - 1) as u32).0[0] as f64
        };

        for y in 0..h {
            for x in 0..w {
                let gx = -get_pixel(x - 1, y - 1) - 2.0 * get_pixel(x - 1, y) - get_pixel(x - 1, y + 1)
                       + get_pixel(x + 1, y - 1) + 2.0 * get_pixel(x + 1, y) + get_pixel(x + 1, y + 1);

                let gy = -get_pixel(x - 1, y - 1) - 2.0 * get_pixel(x, y - 1) - get_pixel(x + 1, y - 1)
                       + get_pixel(x - 1, y + 1) + 2.0 * get_pixel(x, y + 1) + get_pixel(x + 1, y + 1);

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
            gray.get_pixel(x.clamp(0, w - 1) as u32, y.clamp(0, h - 1) as u32).0[0] as f64
        };

        for y in 0..h {
            for x in 0..w {
                let gx = -get_pixel(x - 1, y - 1) - 2.0 * get_pixel(x - 1, y) - get_pixel(x - 1, y + 1)
                       + get_pixel(x + 1, y - 1) + 2.0 * get_pixel(x + 1, y) + get_pixel(x + 1, y + 1);

                let gy = -get_pixel(x - 1, y - 1) - 2.0 * get_pixel(x, y - 1) - get_pixel(x + 1, y - 1)
                       + get_pixel(x - 1, y + 1) + 2.0 * get_pixel(x, y + 1) + get_pixel(x + 1, y + 1);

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
}

// ============================================================
// Module: Edge Thinning Strategies
// ============================================================

mod thinning {
    #[allow(unused_imports)]
    use super::*;

    /// Apply thinning strategy to edge map
    /// strategy: 0 = None, 1 = Zhang-Suen, 2 = NMS, 3 = Erosion
    pub fn apply_thinning(
        edges: &[bool],
        magnitudes: &[f64],
        directions: &[f64],
        width: u32,
        height: u32,
        strategy: u32,
    ) -> Vec<bool> {
        match strategy {
            1 => zhang_suen_thin(edges, width, height),
            2 => non_max_suppression(edges, magnitudes, directions, width, height),
            3 => erode(edges, width, height),
            _ => edges.to_vec(), // 0 = None
        }
    }

    // ========== Option A: Zhang-Suen Thinning ==========

    fn zhang_suen_thin(edges: &[bool], width: u32, height: u32) -> Vec<bool> {
        let w = width as i32;
        let h = height as i32;
        let mut result = edges.to_vec();

        loop {
            let removed1 = zhang_suen_pass(&mut result, w, h, true);
            let removed2 = zhang_suen_pass(&mut result, w, h, false);

            if removed1 + removed2 == 0 {
                break;
            }
        }

        result
    }

    fn zhang_suen_pass(edges: &mut [bool], w: i32, h: i32, first_pass: bool) -> usize {
        let mut to_remove = Vec::new();

        for y in 1..h - 1 {
            for x in 1..w - 1 {
                let idx = (y * w + x) as usize;

                if !edges[idx] {
                    continue;
                }

                // Get 8 neighbors (P2..P9 in clockwise order starting from top)
                let p2 = edges[((y - 1) * w + x) as usize] as u8;
                let p3 = edges[((y - 1) * w + x + 1) as usize] as u8;
                let p4 = edges[(y * w + x + 1) as usize] as u8;
                let p5 = edges[((y + 1) * w + x + 1) as usize] as u8;
                let p6 = edges[((y + 1) * w + x) as usize] as u8;
                let p7 = edges[((y + 1) * w + x - 1) as usize] as u8;
                let p8 = edges[(y * w + x - 1) as usize] as u8;
                let p9 = edges[((y - 1) * w + x - 1) as usize] as u8;

                let neighbors = [p2, p3, p4, p5, p6, p7, p8, p9];

                // B(P1) = number of non-zero neighbors
                let b: u8 = neighbors.iter().sum();

                // A(P1) = number of 0-1 transitions in clockwise order
                let a = count_transitions(&neighbors);

                // Conditions for both passes
                if b < 2 || b > 6 || a != 1 {
                    continue;
                }

                if first_pass {
                    // First pass: P2 * P4 * P6 = 0 AND P4 * P6 * P8 = 0
                    if p2 * p4 * p6 == 0 && p4 * p6 * p8 == 0 {
                        to_remove.push(idx);
                    }
                } else {
                    // Second pass: P2 * P4 * P8 = 0 AND P2 * P6 * P8 = 0
                    if p2 * p4 * p8 == 0 && p2 * p6 * p8 == 0 {
                        to_remove.push(idx);
                    }
                }
            }
        }

        let removed = to_remove.len();
        for idx in to_remove {
            edges[idx] = false;
        }

        removed
    }

    fn count_transitions(neighbors: &[u8; 8]) -> u8 {
        let mut count = 0;
        for i in 0..8 {
            if neighbors[i] == 0 && neighbors[(i + 1) % 8] == 1 {
                count += 1;
            }
        }
        count
    }

    // ========== Option B: Non-Maximum Suppression ==========

    fn non_max_suppression(
        edges: &[bool],
        magnitudes: &[f64],
        directions: &[f64],
        width: u32,
        height: u32,
    ) -> Vec<bool> {
        let w = width as i32;
        let h = height as i32;
        let mut result = vec![false; edges.len()];

        for y in 1..h - 1 {
            for x in 1..w - 1 {
                let idx = (y * w + x) as usize;

                if !edges[idx] {
                    continue;
                }

                let mag = magnitudes[idx];
                let dir = directions[idx];

                // Quantize direction to 0, 45, 90, 135 degrees
                let (dx1, dy1, dx2, dy2) = quantize_direction(dir);

                let n1_idx = ((y + dy1) * w + (x + dx1)) as usize;
                let n2_idx = ((y + dy2) * w + (x + dx2)) as usize;

                let n1_mag = magnitudes[n1_idx];
                let n2_mag = magnitudes[n2_idx];

                // Keep only if local maximum along gradient direction
                if mag >= n1_mag && mag >= n2_mag {
                    result[idx] = true;
                }
            }
        }

        result
    }

    fn quantize_direction(angle: f64) -> (i32, i32, i32, i32) {
        // angle in radians, convert to 0-180 range
        let deg = (angle.to_degrees() + 180.0) % 180.0;

        if deg < 22.5 || deg >= 157.5 {
            // Horizontal edge, check vertical neighbors
            (0, -1, 0, 1)
        } else if deg < 67.5 {
            // 45 degree edge
            (1, -1, -1, 1)
        } else if deg < 112.5 {
            // Vertical edge, check horizontal neighbors
            (-1, 0, 1, 0)
        } else {
            // 135 degree edge
            (-1, -1, 1, 1)
        }
    }

    // ========== Option C: Morphological Erosion ==========

    fn erode(edges: &[bool], width: u32, height: u32) -> Vec<bool> {
        let w = width as i32;
        let h = height as i32;
        let mut result = vec![false; edges.len()];

        for y in 1..h - 1 {
            for x in 1..w - 1 {
                let idx = (y * w + x) as usize;

                if !edges[idx] {
                    continue;
                }

                // Count edge neighbors
                let mut edge_neighbors = 0;
                for dy in -1..=1 {
                    for dx in -1..=1 {
                        if dx == 0 && dy == 0 {
                            continue;
                        }
                        let nidx = ((y + dy) * w + (x + dx)) as usize;
                        if edges[nidx] {
                            edge_neighbors += 1;
                        }
                    }
                }

                // Keep only if surrounded by enough edges (less aggressive than full erosion)
                if edge_neighbors >= 3 {
                    result[idx] = true;
                }
            }
        }

        result
    }
}

// ============================================================
// Module: Contour Processing
// ============================================================

mod contour {
    use super::*;

    pub fn find_connected_components(edges: &[bool], width: u32, height: u32, min_size: usize) -> Vec<Vec<(u32, u32)>> {
        let w = width as i32;
        let h = height as i32;
        let mut visited = vec![false; edges.len()];
        let mut components = Vec::new();

        for start_idx in 0..edges.len() {
            if !edges[start_idx] || visited[start_idx] {
                continue;
            }

            let component = bfs_component(edges, &mut visited, start_idx, w, h);

            if component.len() >= min_size {
                components.push(component);
            }
        }

        components
    }

    fn bfs_component(edges: &[bool], visited: &mut [bool], start: usize, w: i32, h: i32) -> Vec<(u32, u32)> {
        let mut queue = VecDeque::new();
        let mut component = Vec::new();

        queue.push_back(start);
        visited[start] = true;

        let directions: [(i32, i32); 8] = [
            (-1, -1), (0, -1), (1, -1),
            (-1, 0),           (1, 0),
            (-1, 1),  (0, 1),  (1, 1),
        ];

        while let Some(idx) = queue.pop_front() {
            let x = (idx as i32) % w;
            let y = (idx as i32) / w;
            component.push((x as u32, y as u32));

            for &(dx, dy) in &directions {
                let nx = x + dx;
                let ny = y + dy;

                if nx < 0 || nx >= w || ny < 0 || ny >= h {
                    continue;
                }

                let nidx = (ny * w + nx) as usize;

                if edges[nidx] && !visited[nidx] {
                    visited[nidx] = true;
                    queue.push_back(nidx);
                }
            }
        }

        component
    }

    pub fn trace_with_split(component: &[(u32, u32)], max_jump: f64) -> Vec<Vec<Point>> {
        if component.is_empty() {
            return vec![];
        }

        let mut remaining: Vec<(u32, u32)> = component.to_vec();
        let mut polylines: Vec<Vec<Point>> = Vec::new();
        let mut current: Vec<(u32, u32)> = vec![remaining.remove(0)];

        while !remaining.is_empty() {
            let last = *current.last().unwrap();
            let (nearest_idx, dist) = find_nearest(&remaining, last);

            if dist > max_jump && current.len() >= 2 {
                polylines.push(to_points(&current));
                current = Vec::new();
            }

            current.push(remaining.remove(nearest_idx));
        }

        if current.len() >= 2 {
            polylines.push(to_points(&current));
        }

        polylines
    }

    fn to_points(coords: &[(u32, u32)]) -> Vec<Point> {
        coords
            .iter()
            .map(|&(x, y)| Point::new(x as f64, y as f64))
            .collect()
    }

    fn find_nearest(points: &[(u32, u32)], from: (u32, u32)) -> (usize, f64) {
        let mut best_idx = 0;
        let mut best_dist = f64::MAX;

        for (i, &(x, y)) in points.iter().enumerate() {
            let dx = x as f64 - from.0 as f64;
            let dy = y as f64 - from.1 as f64;
            let dist = dx * dx + dy * dy;

            if dist < best_dist {
                best_dist = dist;
                best_idx = i;
            }
        }

        (best_idx, best_dist.sqrt())
    }
}

// ============================================================
// Module: Simplification
// ============================================================

mod simplify {
    use super::*;

    pub fn rdp_simplify(points: &[Point], epsilon: f64) -> Vec<Point> {
        if points.len() < 3 {
            return points.to_vec();
        }

        let (max_dist, max_idx) = find_farthest_point(points);

        if max_dist <= epsilon {
            return vec![points[0], *points.last().unwrap()];
        }

        let mut left = rdp_simplify(&points[..=max_idx], epsilon);
        let right = rdp_simplify(&points[max_idx..], epsilon);

        left.pop();
        left.extend(right);
        left
    }

    fn find_farthest_point(points: &[Point]) -> (f64, usize) {
        let first = &points[0];
        let last = points.last().unwrap();

        let mut max_dist = 0.0;
        let mut max_idx = 0;

        for (i, point) in points.iter().enumerate().skip(1).take(points.len() - 2) {
            let dist = point.perpendicular_distance(first, last);
            if dist > max_dist {
                max_dist = dist;
                max_idx = i;
            }
        }

        (max_dist, max_idx)
    }

    pub fn filter_by_curvature(points: &[Point], max_angle_change: f64) -> Vec<Point> {
        if points.len() < 5 {
            return points.to_vec();
        }

        let mut result = vec![points[0]];
        let mut i = 1;

        while i < points.len() - 1 {
            let prev = result.last().unwrap();
            let curr = &points[i];
            let next = &points[i + 1];

            let angle = compute_angle_change(prev, curr, next);

            if angle.abs() < max_angle_change {
                result.push(*curr);
            }

            i += 1;
        }

        result.push(*points.last().unwrap());
        result
    }

    fn compute_angle_change(p1: &Point, p2: &Point, p3: &Point) -> f64 {
        let v1x = p2.x - p1.x;
        let v1y = p2.y - p1.y;
        let v2x = p3.x - p2.x;
        let v2y = p3.y - p2.y;

        let len1 = (v1x * v1x + v1y * v1y).sqrt();
        let len2 = (v2x * v2x + v2y * v2y).sqrt();

        if len1 < 1e-10 || len2 < 1e-10 {
            return 0.0;
        }

        let dot = v1x * v2x + v1y * v2y;
        let cos_angle = (dot / (len1 * len2)).clamp(-1.0, 1.0);
        cos_angle.acos()
    }
}

// ============================================================
// Module: Bezier Curve
// ============================================================

mod bezier {
    use super::*;

    pub fn catmull_rom_to_bezier_path(points: &[Point]) -> String {
        if points.len() < 2 {
            return String::new();
        }

        if points.len() == 2 {
            return format!("M{:.1},{:.1}L{:.1},{:.1}",
                points[0].x, points[0].y, points[1].x, points[1].y);
        }

        let mut path = format!("M{:.1},{:.1}", points[0].x, points[0].y);

        for i in 0..points.len() - 1 {
            let (cp1, cp2) = compute_bezier_control_points(points, i);
            let end = &points[i + 1];
            path.push_str(&format!("C{:.1},{:.1} {:.1},{:.1} {:.1},{:.1}",
                cp1.x, cp1.y, cp2.x, cp2.y, end.x, end.y));
        }

        path
    }

    fn compute_bezier_control_points(points: &[Point], i: usize) -> (Point, Point) {
        let p0 = if i > 0 { &points[i - 1] } else { &points[i] };
        let p1 = &points[i];
        let p2 = &points[i + 1];
        let p3 = if i + 2 < points.len() { &points[i + 2] } else { &points[i + 1] };

        let cp1 = Point::new(
            p1.x + (p2.x - p0.x) / 6.0,
            p1.y + (p2.y - p0.y) / 6.0,
        );

        let cp2 = Point::new(
            p2.x - (p3.x - p1.x) / 6.0,
            p2.y - (p3.y - p1.y) / 6.0,
        );

        (cp1, cp2)
    }
}

// ============================================================
// Module: SVG Generation
// ============================================================

mod svg {
    pub fn create_svg(paths: &[String], width: u32, height: u32, stroke_width: f64) -> String {
        let mut svg = format!(
            "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {} {}\" width=\"{}\" height=\"{}\">",
            width, height, width, height
        );

        svg.push_str("<rect width=\"100%\" height=\"100%\" fill=\"white\"/>");

        for path in paths {
            svg.push_str(&format!(
                "<path d=\"{}\" fill=\"none\" stroke=\"black\" stroke-width=\"{}\" stroke-linecap=\"round\" stroke-linejoin=\"round\"/>",
                path, stroke_width
            ));
        }

        svg.push_str("</svg>");
        svg
    }
}

// ============================================================
// Module: Polyline Selection
// ============================================================

mod selection {
    use super::*;

    pub fn select_top_polylines(polylines: &[Vec<Point>], max_count: usize) -> Vec<&Vec<Point>> {
        let mut scored: Vec<(f64, &Vec<Point>)> = polylines
            .iter()
            .map(|p| (compute_polyline_length(p), p))
            .collect();

        scored.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(std::cmp::Ordering::Equal));

        scored.into_iter().take(max_count).map(|(_, p)| p).collect()
    }

    fn compute_polyline_length(points: &[Point]) -> f64 {
        if points.len() < 2 {
            return 0.0;
        }

        let mut length = 0.0;
        for i in 1..points.len() {
            length += points[i].distance_to(&points[i - 1]);
        }
        length
    }
}

// ============================================================
// Main Entry Point
// ============================================================

#[wasm_bindgen]
pub fn process_image(
    buffer: &[u8],
    blur_sigma: f64,
    edge_threshold: f64,
    simplify_epsilon: f64,
    max_line_count: u32,
    stroke_width: f64,
    max_jump: f64,
) -> String {
    console_log!("Processing image ({} bytes)", buffer.len());

    // Step 1: Decode image
    let img = match image_processing::decode_image(buffer) {
        Some(i) => i,
        None => return create_error_svg("Failed to decode image"),
    };

    let (width, height) = img.dimensions();
    console_log!("Image size: {}x{}", width, height);

    // Step 2: Convert to grayscale
    let gray = image_processing::to_grayscale(&img);

    // Step 3: Apply Gaussian blur
    let blurred = image_processing::apply_gaussian_blur(&gray, blur_sigma);

    // Step 4: Compute Sobel edges
    let edges = edge_detection::compute_sobel_edges(&blurred, edge_threshold);

    // Step 5: Find connected components (min 50 pixels)
    let components = contour::find_connected_components(&edges, width, height, 50);
    console_log!("Found {} components", components.len());

    // Step 6: Trace polylines with split on large jumps
    let polylines: Vec<Vec<Point>> = components
        .iter()
        .flat_map(|c| contour::trace_with_split(c, max_jump))
        .collect();

    console_log!("Traced {} polylines", polylines.len());

    // Step 7: Simplify with RDP and filter by curvature
    let simplified: Vec<Vec<Point>> = polylines
        .iter()
        .map(|p| simplify::rdp_simplify(p, simplify_epsilon))
        .map(|p| simplify::filter_by_curvature(&p, 2.5))
        .filter(|p| p.len() >= 4)
        .collect();

    console_log!("Simplified to {} polylines", simplified.len());

    // Step 8: Select top N polylines by length
    let selected = selection::select_top_polylines(&simplified, max_line_count as usize);

    // Step 9: Convert to Bezier paths
    let paths: Vec<String> = selected
        .iter()
        .map(|p| bezier::catmull_rom_to_bezier_path(p))
        .filter(|s| !s.is_empty())
        .collect();

    console_log!("Generated {} SVG paths", paths.len());

    // Step 10: Generate final SVG
    svg::create_svg(&paths, width, height, stroke_width)
}

fn create_error_svg(message: &str) -> String {
    format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 400 200\">\
        <rect width=\"100%\" height=\"100%\" fill=\"white\"/>\
        <text x=\"200\" y=\"100\" text-anchor=\"middle\" fill=\"red\">{}</text>\
        </svg>",
        message
    )
}

// ============================================================
// Debug: PNG Encoding Helpers
// ============================================================

mod debug_output {
    use super::*;

    pub fn grayscale_to_png_base64(gray: &GrayImage) -> String {
        let mut buf = Cursor::new(Vec::new());
        gray.write_to(&mut buf, image::ImageFormat::Png).unwrap();
        BASE64.encode(buf.into_inner())
    }

    pub fn edges_to_png_base64(edges: &[bool], width: u32, height: u32) -> String {
        let mut img = GrayImage::new(width, height);

        for (i, &is_edge) in edges.iter().enumerate() {
            let x = (i as u32) % width;
            let y = (i as u32) / width;
            let value = if is_edge { 255 } else { 0 };
            img.put_pixel(x, y, Luma([value]));
        }

        let mut buf = Cursor::new(Vec::new());
        img.write_to(&mut buf, image::ImageFormat::Png).unwrap();
        BASE64.encode(buf.into_inner())
    }

    pub fn components_to_colored_png(
        components: &[Vec<(u32, u32)>],
        width: u32,
        height: u32,
    ) -> String {
        let mut img = RgbImage::new(width, height);

        // Fill with white background
        for pixel in img.pixels_mut() {
            *pixel = Rgb([255, 255, 255]);
        }

        // Color each component
        for (idx, component) in components.iter().enumerate() {
            let color = component_color(idx);
            for &(x, y) in component {
                img.put_pixel(x, y, Rgb(color));
            }
        }

        let mut buf = Cursor::new(Vec::new());
        img.write_to(&mut buf, image::ImageFormat::Png).unwrap();
        BASE64.encode(buf.into_inner())
    }

    fn component_color(index: usize) -> [u8; 3] {
        let hue = ((index * 137) % 360) as f64;
        hsv_to_rgb(hue, 0.7, 0.9)
    }

    fn hsv_to_rgb(h: f64, s: f64, v: f64) -> [u8; 3] {
        let c = v * s;
        let x = c * (1.0 - ((h / 60.0) % 2.0 - 1.0).abs());
        let m = v - c;

        let (r, g, b) = match (h / 60.0) as u32 {
            0 => (c, x, 0.0),
            1 => (x, c, 0.0),
            2 => (0.0, c, x),
            3 => (0.0, x, c),
            4 => (x, 0.0, c),
            _ => (c, 0.0, x),
        };

        [
            ((r + m) * 255.0) as u8,
            ((g + m) * 255.0) as u8,
            ((b + m) * 255.0) as u8,
        ]
    }

    pub fn polylines_to_svg_lines(polylines: &[Vec<Point>], width: u32, height: u32, stroke_width: f64) -> String {
        let mut svg = format!(
            "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {} {}\" width=\"{}\" height=\"{}\">",
            width, height, width, height
        );
        svg.push_str("<rect width=\"100%\" height=\"100%\" fill=\"white\"/>");

        for polyline in polylines {
            if polyline.len() < 2 {
                continue;
            }

            let mut path = format!("M{:.1},{:.1}", polyline[0].x, polyline[0].y);
            for point in polyline.iter().skip(1) {
                path.push_str(&format!("L{:.1},{:.1}", point.x, point.y));
            }

            svg.push_str(&format!(
                "<path d=\"{}\" fill=\"none\" stroke=\"black\" stroke-width=\"{}\" stroke-linecap=\"round\" stroke-linejoin=\"round\"/>",
                path, stroke_width
            ));
        }

        svg.push_str("</svg>");
        svg
    }
}

// ============================================================
// Step-by-Step Processing
// ============================================================

#[wasm_bindgen]
pub fn process_step(
    buffer: &[u8],
    step: u32,
    blur_sigma: f64,
    edge_threshold: f64,
    simplify_epsilon: f64,
    max_line_count: u32,
    stroke_width: f64,
    max_jump: f64,
    thinning_strategy: u32,
    max_dimension: u32,
) -> String {
    // Step 1-2: Decode and grayscale (always needed)
    let img = match image_processing::decode_image(buffer) {
        Some(i) => i,
        None => return "ERROR: Failed to decode image".to_string(),
    };

    // Resize if max_dimension > 0
    let img = if max_dimension > 0 {
        let (w, h) = img.dimensions();
        let max_dim = w.max(h);
        if max_dim > max_dimension {
            img.resize(max_dimension, max_dimension, image::imageops::FilterType::Lanczos3)
        } else {
            img
        }
    } else {
        img
    };

    let (width, height) = img.dimensions();
    let gray = image_processing::to_grayscale(&img);

    // Step 3: Blur
    if step == 3 {
        let blurred = image_processing::apply_gaussian_blur(&gray, blur_sigma);
        return debug_output::grayscale_to_png_base64(&blurred);
    }

    let blurred = image_processing::apply_gaussian_blur(&gray, blur_sigma);

    // Step 4: Sobel Edge (before thinning)
    let (edges_raw, magnitudes, directions) = edge_detection::compute_sobel_with_directions(&blurred, edge_threshold);

    if step == 4 {
        return debug_output::edges_to_png_base64(&edges_raw, width, height);
    }

    // Step 4.5: Apply thinning strategy
    let edges = thinning::apply_thinning(&edges_raw, &magnitudes, &directions, width, height, thinning_strategy);

    // Step 5: Connected Components (after thinning)
    if step == 5 {
        let components = contour::find_connected_components(&edges, width, height, 50);
        return debug_output::components_to_colored_png(&components, width, height);
    }

    let components = contour::find_connected_components(&edges, width, height, 50);

    // Step 6: Trace polylines
    let polylines: Vec<Vec<Point>> = components
        .iter()
        .flat_map(|c| contour::trace_with_split(c, max_jump))
        .collect();

    if step == 6 {
        return debug_output::polylines_to_svg_lines(&polylines, width, height, stroke_width);
    }

    // Step 7: RDP Simplify
    let simplified: Vec<Vec<Point>> = polylines
        .iter()
        .map(|p| simplify::rdp_simplify(p, simplify_epsilon))
        .filter(|p| p.len() >= 2)
        .collect();

    if step == 7 {
        return debug_output::polylines_to_svg_lines(&simplified, width, height, stroke_width);
    }

    // Step 8: Select Top N
    let selected = selection::select_top_polylines(&simplified, max_line_count as usize);
    let selected_owned: Vec<Vec<Point>> = selected.iter().map(|p| (*p).clone()).collect();

    if step == 8 {
        return debug_output::polylines_to_svg_lines(&selected_owned, width, height, stroke_width);
    }

    // Step 9: Final SVG (Bezier conversion)
    let paths: Vec<String> = selected
        .iter()
        .map(|p| bezier::catmull_rom_to_bezier_path(p))
        .filter(|s| !s.is_empty())
        .collect();

    svg::create_svg(&paths, width, height, stroke_width)
}
