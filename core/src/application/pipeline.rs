use image::GenericImageView;
use crate::domain::point::Point;
use crate::domain::preprocessing::{blur, edge};
use crate::domain::tracing::{contour, simplify, selection};
use crate::domain::rendering::{bezier, svg};
use crate::infrastructure::{decode, debug_output};

/// 단일 파이프라인 진입점.
/// step: 1=preprocessing, 2=tracing, 3=rendering(기본)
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
) -> String {
    let img = match decode::decode_and_resize(buffer, max_dimension) {
        Some(i) => i,
        None => return create_error_svg("Failed to decode image"),
    };

    let (width, height) = img.dimensions();

    // Phase 1: Preprocessing (이미지 → 에지 맵)
    let gray = blur::to_grayscale(&img);
    let blurred = blur::apply_gaussian_blur(&gray, blur_sigma);
    let edges = edge::compute_sobel_edges(&blurred, edge_threshold);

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
        .collect();
    let selected = selection::select_top_polylines(&simplified, max_line_count as usize);

    if step == 2 {
        let selected_owned: Vec<Vec<Point>> = selected.iter().map(|p| (*p).clone()).collect();
        return debug_output::polylines_to_svg_lines(&selected_owned, width, height, stroke_width);
    }

    // Phase 3: Rendering (폴리라인 → SVG)
    let paths: Vec<String> = selected
        .iter()
        .map(|p| bezier::catmull_rom_to_bezier_path(p))
        .filter(|s| !s.is_empty())
        .collect();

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
