use crate::domain::point::Point;
use crate::domain::preprocessing::{blur, crop, edge, thinning};
use crate::domain::rendering::{bezier, color, svg};
use crate::domain::tracing::{contour, selection, simplify, smooth};
use crate::infrastructure::{debug_output, decode};
use image::{DynamicImage, GenericImageView};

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
    pub auto_crop: u32,
}

/// 전처리 결과 (세선화된 에지 맵 + gradient magnitude)
struct Prepared {
    edges: Vec<bool>,
    magnitudes: Vec<f64>,
}

fn preprocess(img: &DynamicImage, blur_sigma: f64, edge_threshold: f64) -> Prepared {
    let (width, height) = img.dimensions();
    let gray = blur::to_grayscale(img);
    let blurred = blur::apply_gaussian_blur(&gray, blur_sigma);
    let (edges, magnitudes) = edge::compute_sobel_edges(&blurred, edge_threshold);
    Prepared {
        edges: thinning::zhang_suen(&edges, width, height),
        magnitudes,
    }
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

    let (full_width, full_height) = img.dimensions();

    // Phase 1: Preprocessing (이미지 → 에지 맵)
    let full = preprocess(&img, config.blur_sigma, config.edge_threshold);

    // 피사체가 화면의 일부만 차지하면 그 영역만 잘라 다시 전처리한다.
    // 임계값 백분위가 피사체 기준으로 재계산되어 디테일이 살아난다.
    let region = match config.auto_crop == 1 {
        true => crop::find_dense_region(&full.edges, full_width, full_height),
        false => crop::CropRegion::full(full_width, full_height),
    };

    let cropped = match region.is_full(full_width, full_height) {
        true => None,
        false => Some(img.crop_imm(region.x, region.y, region.width, region.height)),
    };

    let work_img = cropped.as_ref().unwrap_or(&img);
    let (width, height) = work_img.dimensions();
    let prepared = match &cropped {
        Some(c) => preprocess(c, config.blur_sigma, config.edge_threshold),
        None => full,
    };
    let (thinned, magnitudes) = (prepared.edges, prepared.magnitudes);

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
    let selected_indices = selection::select_distributed(
        &simplified,
        &magnitudes,
        config.max_line_count as usize,
        width,
        height,
    );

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
        let cells = color::sample_grid_colors(work_img);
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
        .map(|&i| edge::average_magnitude(&polylines[i], magnitudes, width))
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

fn create_error_svg(message: &str) -> String {
    format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 400 200\">\
        <rect width=\"100%\" height=\"100%\" fill=\"white\"/>\
        <text x=\"200\" y=\"100\" text-anchor=\"middle\" fill=\"red\">{}</text>\
        </svg>",
        message
    )
}
