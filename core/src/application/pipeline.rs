use crate::domain::point::Point;
use crate::domain::preprocessing::{blur, edge, thinning};
use crate::domain::rendering::{bezier, color, svg};
use crate::domain::tracing::{contour, selection, simplify, smooth};
use crate::infrastructure::{debug_output, decode};
use image::GenericImageView;

pub struct PipelineConfig {
    pub step: u32,
    pub blur_sigma: f64,
    pub edge_threshold: f64,
    pub simplify_epsilon: f64,
    pub max_line_count: u32,
    pub stroke_width: f64,
    pub max_jump: f64,
    pub max_dimension: u32,
    pub color_mode: u32,
}

/// 연결 영역 최소 픽셀 수. 세선화로 밴드가 1픽셀 폭이 되면서
/// 같은 선의 픽셀 수가 크게 줄었으므로 하한도 함께 낮췄다.
const MIN_COMPONENT_SIZE: usize = 20;

/// 단일 파이프라인 진입점.
/// step: 1=preprocessing, 2=tracing, 3=rendering(기본)
/// color_mode: 0=흑백, 1=파스텔
pub fn process(buffer: &[u8], config: &PipelineConfig) -> String {
    let img = match decode::decode_and_resize(buffer, config.max_dimension) {
        Some(i) => i,
        None => return create_error_svg("Failed to decode image"),
    };

    let (width, height) = img.dimensions();

    // Phase 1: Preprocessing (이미지 → 에지 맵)
    let gray = blur::to_grayscale(&img);
    let blurred = blur::apply_gaussian_blur(&gray, config.blur_sigma);
    let (edges, magnitudes) = edge::compute_sobel_edges(&blurred, config.edge_threshold);
    let thinned = thinning::zhang_suen(&edges, width, height);

    if config.step == 1 {
        return debug_output::edges_to_png_base64(&thinned, width, height);
    }

    // Phase 2: Tracing (에지 맵 → 폴리라인)
    let components =
        contour::find_connected_components(&thinned, width, height, MIN_COMPONENT_SIZE);
    let polylines: Vec<Vec<Point>> = components
        .iter()
        .flat_map(|c| contour::trace_with_split(c, config.max_jump))
        .collect();
    let simplified: Vec<Vec<Point>> = polylines
        .iter()
        .map(|p| simplify::rdp_simplify(p, config.simplify_epsilon))
        .filter(|p| p.len() >= 2)
        .map(|p| smooth::chaikin_smooth(&p))
        .collect();
    let selected_indices =
        selection::select_distributed(&simplified, config.max_line_count as usize, width, height);

    if config.step == 2 {
        let selected_lines: Vec<Vec<Point>> = selected_indices
            .iter()
            .map(|&i| simplified[i].clone())
            .collect();
        return debug_output::polylines_to_svg_lines(
            &selected_lines,
            width,
            height,
            config.stroke_width,
        );
    }

    // Phase 3: Rendering (폴리라인 → SVG)
    let stroke_weights = compute_stroke_weights(
        &simplified,
        &selected_indices,
        &magnitudes,
        width,
        config.stroke_width,
    );

    let paths: Vec<(String, f64)> = selected_indices
        .iter()
        .zip(stroke_weights.iter())
        .filter_map(|(&i, &sw)| {
            let path = bezier::catmull_rom_to_bezier_path(&simplified[i]);
            if path.is_empty() {
                return None;
            }
            Some((path, sw))
        })
        .collect();

    if config.color_mode == 1 {
        let cells = color::sample_grid_colors(&img);
        return svg::create_svg_pastel(&paths, &cells, width, height);
    }

    svg::create_svg_bw(&paths, width, height)
}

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

    // 임계값을 넘은 에지들만 남아 magnitude가 서로 비슷하므로
    // 0..max가 아니라 min..max 구간으로 정규화해야 강약이 드러난다.
    let min_mag = avg_mags.iter().cloned().fold(f64::MAX, f64::min);
    let max_mag = avg_mags.iter().cloned().fold(0.0_f64, f64::max);
    let range = max_mag - min_mag;

    if range < 1e-10 {
        return vec![base_stroke; indices.len()];
    }

    avg_mags
        .iter()
        .map(|&m| {
            let normalized = (m - min_mag) / range;
            base_stroke * (0.4 + 0.6 * normalized)
        })
        .collect()
}

fn average_magnitude(polyline: &[Point], magnitudes: &[f64], width: u32) -> f64 {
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

fn create_error_svg(message: &str) -> String {
    format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 400 200\">\
        <rect width=\"100%\" height=\"100%\" fill=\"white\"/>\
        <text x=\"200\" y=\"100\" text-anchor=\"middle\" fill=\"red\">{}</text>\
        </svg>",
        message
    )
}
