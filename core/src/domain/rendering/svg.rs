use super::color::ColorCell;
use crate::domain::point::Point;

/// 흑백 SVG (검은 선 + 흰 배경)
pub fn create_svg_bw(paths: &[(String, f64)], width: u32, height: u32) -> String {
    let mut svg = open(width, height);
    push_white_background(&mut svg);
    push_strokes(&mut svg, paths);
    close(svg)
}

/// 파스텔 SVG (블러 처리된 색상 배경 + 검은 선)
pub fn create_svg_pastel(
    paths: &[(String, f64)],
    cells: &[ColorCell],
    width: u32,
    height: u32,
) -> String {
    let mut svg = open(width, height);
    push_blurred_background(&mut svg, cells, width, height);
    push_strokes(&mut svg, paths);
    close(svg)
}

/// 디버그용 SVG — Bézier 변환 전 폴리라인을 직선 그대로 그린다.
pub fn create_svg_polylines(
    polylines: &[&[Point]],
    width: u32,
    height: u32,
    stroke_width: f64,
) -> String {
    let paths: Vec<(String, f64)> = polylines
        .iter()
        .filter(|polyline| polyline.len() >= 2)
        .map(|polyline| (to_line_path(polyline), stroke_width))
        .collect();

    let mut svg = open(width, height);
    push_white_background(&mut svg);
    push_strokes(&mut svg, &paths);
    close(svg)
}

/// 처리에 실패했을 때 사용자에게 이유를 보여주는 SVG
pub fn create_svg_error(message: &str) -> String {
    format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 400 200\">\
        <rect width=\"100%\" height=\"100%\" fill=\"white\"/>\
        <text x=\"200\" y=\"100\" text-anchor=\"middle\" fill=\"red\">{}</text>\
        </svg>",
        message
    )
}

fn open(width: u32, height: u32) -> String {
    format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {} {}\" width=\"{}\" height=\"{}\">",
        width, height, width, height
    )
}

fn close(mut svg: String) -> String {
    svg.push_str("</svg>");
    svg
}

fn push_white_background(svg: &mut String) {
    svg.push_str("<rect width=\"100%\" height=\"100%\" fill=\"white\"/>");
}

fn push_blurred_background(svg: &mut String, cells: &[ColorCell], width: u32, height: u32) {
    let blur_radius = (width.max(height) / 16).max(10);
    svg.push_str(&format!(
        "<defs><filter id=\"bg-blur\"><feGaussianBlur stdDeviation=\"{}\"/></filter></defs>",
        blur_radius
    ));

    svg.push_str("<g filter=\"url(#bg-blur)\">");
    for cell in cells {
        svg.push_str(&format!(
            "<rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" fill=\"{}\"/>",
            cell.x, cell.y, cell.w, cell.h, cell.color
        ));
    }
    svg.push_str("</g>");
}

/// 검은 선을 배경 위에 올린다
fn push_strokes(svg: &mut String, paths: &[(String, f64)]) {
    for (path, stroke_width) in paths {
        svg.push_str(&format!(
            "<path d=\"{}\" fill=\"none\" stroke=\"black\" stroke-width=\"{:.1}\" stroke-linecap=\"round\" stroke-linejoin=\"round\"/>",
            path, stroke_width
        ));
    }
}

fn to_line_path(polyline: &[Point]) -> String {
    let mut path = format!("M{:.1},{:.1}", polyline[0].x, polyline[0].y);

    for point in polyline.iter().skip(1) {
        path.push_str(&format!("L{:.1},{:.1}", point.x, point.y));
    }

    path
}
