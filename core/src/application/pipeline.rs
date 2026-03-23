use image::GenericImageView;
use crate::domain::point::Point;
use crate::domain::{image_processing, edge_detection, thinning, contour, simplify, selection, bezier, svg};
use crate::infrastructure::{decode, debug_output};

pub fn process_image(
    buffer: &[u8],
    blur_sigma: f64,
    edge_threshold: f64,
    simplify_epsilon: f64,
    max_line_count: u32,
    stroke_width: f64,
    max_jump: f64,
) -> String {
    let img = match decode::decode_image(buffer) {
        Some(i) => i,
        None => return create_error_svg("Failed to decode image"),
    };

    let (width, height) = img.dimensions();
    let gray = image_processing::to_grayscale(&img);
    let blurred = image_processing::apply_gaussian_blur(&gray, blur_sigma);
    let edges = edge_detection::compute_sobel_edges(&blurred, edge_threshold);

    let components = contour::find_connected_components(&edges, width, height, 50);

    let polylines: Vec<Vec<Point>> = components
        .iter()
        .flat_map(|c| contour::trace_with_split(c, max_jump))
        .collect();

    let simplified: Vec<Vec<Point>> = polylines
        .iter()
        .map(|p| simplify::rdp_simplify(p, simplify_epsilon))
        .map(|p| simplify::filter_by_curvature(&p, 2.5))
        .filter(|p| p.len() >= 4)
        .collect();

    let selected = selection::select_top_polylines(&simplified, max_line_count as usize);

    let paths: Vec<String> = selected
        .iter()
        .map(|p| bezier::catmull_rom_to_bezier_path(p))
        .filter(|s| !s.is_empty())
        .collect();

    svg::create_svg(&paths, width, height, stroke_width)
}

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
    let img = match decode::decode_and_resize(buffer, max_dimension) {
        Some(i) => i,
        None => return "ERROR: Failed to decode image".to_string(),
    };

    let (width, height) = img.dimensions();
    let gray = image_processing::to_grayscale(&img);

    // Step 3: Blur
    if step == 3 {
        let blurred = image_processing::apply_gaussian_blur(&gray, blur_sigma);
        return debug_output::grayscale_to_png_base64(&blurred);
    }

    let blurred = image_processing::apply_gaussian_blur(&gray, blur_sigma);

    // Step 4: Sobel Edge
    let (edges_raw, magnitudes, directions) = edge_detection::compute_sobel_with_directions(&blurred, edge_threshold);

    if step == 4 {
        return debug_output::edges_to_png_base64(&edges_raw, width, height);
    }

    // Step 4.5: Thinning
    let edges = thinning::apply_thinning(&edges_raw, &magnitudes, &directions, width, height, thinning_strategy);

    // Step 5: Connected Components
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

    // Step 9: Final SVG (Bezier)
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
