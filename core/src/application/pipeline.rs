use image::GenericImageView;
use crate::domain::point::Point;
use crate::domain::preprocessing::{blur, edge};
use crate::domain::tracing::{contour, simplify, smooth, selection};
use crate::domain::rendering::{bezier, color, svg};
use crate::infrastructure::{decode, debug_output};

/// 단일 파이프라인 진입점.
/// step: 1=preprocessing, 2=tracing, 3=rendering(기본)
/// color_mode: 0=흑백, 1=파스텔
#[allow(clippy::too_many_arguments)]
pub fn process(
    buffer: &[u8],
    step: u32,
    blur_sigma: f64,
    edge_threshold: f64,
    simplify_epsilon: f64,
    max_line_count: u32,
    stroke_width: f64,
    max_jump: f64,
    max_dimension: u32,
    color_mode: u32,
) -> String {
    let img = match decode::decode_and_resize(buffer, max_dimension) {
        Some(i) => i,
        None => return create_error_svg("Failed to decode image"),
    };

    let (width, height) = img.dimensions();

    // Phase 1: Preprocessing (이미지 → 에지 맵)
    let gray = blur::to_grayscale(&img);
    let blurred = blur::apply_gaussian_blur(&gray, blur_sigma);
    let (edges, magnitudes) = edge::compute_sobel_edges(&blurred, edge_threshold);

    if step == 1 {
        return debug_output::edges_to_png_base64(&edges, width, height);
    }

    // Phase 2: Tracing (에지 맵 → 폴리라인)
    let components = contour::find_connected_components(&edges, width, height, 50);
    let polylines: Vec<Vec<Point>> = components
        .iter()
        .flat_map(|c| contour::trace_with_split(c, max_jump))
        .collect();
    let simplified: Vec<Vec<Point>> = polylines
        .iter()
        .map(|p| simplify::rdp_simplify(p, simplify_epsilon))
        .filter(|p| p.len() >= 2)
        .map(|p| smooth::chaikin_smooth(&p))
        .collect();
    let selected_indices = selection::select_distributed(&simplified, max_line_count as usize, width, height);

    if step == 2 {
        let selected_lines: Vec<Vec<Point>> = selected_indices.iter().map(|&i| simplified[i].clone()).collect();
        return debug_output::polylines_to_svg_lines(&selected_lines, width, height, stroke_width);
    }

    // Phase 3: Rendering (폴리라인 → SVG, 에지 강도 기반 두께 + 원본 색상 파스텔 변환)
    let stroke_weights = compute_stroke_weights(&simplified, &selected_indices, &magnitudes, width, stroke_width);

    let paths: Vec<(String, f64, String)> = selected_indices
        .iter()
        .zip(stroke_weights.iter())
        .filter_map(|(&i, &sw)| {
            let path = bezier::catmull_rom_to_bezier_path(&simplified[i]);
            if path.is_empty() {
                return None;
            }
            let stroke_color = match color_mode {
                1 => color::sample_pastel_color(&simplified[i], &img),
                _ => "black".to_string(),
            };
            Some((path, sw, stroke_color))
        })
        .collect();

    svg::create_svg(&paths, width, height)
}

/// 각 폴리라인의 에지 강도 평균으로 stroke-width 가중치 계산
fn compute_stroke_weights(
    polylines: &[Vec<Point>],
    indices: &[usize],
    magnitudes: &[f64],
    width: u32,
    base_stroke: f64,
) -> Vec<f64> {
    let avg_mags: Vec<f64> = indices
        .iter()
        .map(|&i| average_magnitude(&polylines[i], magnitudes, width))
        .collect();

    let max_mag = avg_mags.iter().cloned().fold(0.0_f64, f64::max);
    if max_mag < 1e-10 {
        return vec![base_stroke; indices.len()];
    }

    // 정규화: 0.4 ~ 1.0 범위로 매핑
    avg_mags
        .iter()
        .map(|&m| {
            let normalized = m / max_mag;
            base_stroke * (0.4 + 0.6 * normalized)
        })
        .collect()
}

fn average_magnitude(polyline: &[Point], magnitudes: &[f64], width: u32) -> f64 {
    if polyline.is_empty() {
        return 0.0;
    }

    let w = width as usize;
    let total = magnitudes.len();
    let sum: f64 = polyline
        .iter()
        .map(|p| {
            let x = p.x as usize;
            let y = p.y as usize;
            let idx = y * w + x;
            if idx < total { magnitudes[idx] } else { 0.0 }
        })
        .sum();

    sum / polyline.len() as f64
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
