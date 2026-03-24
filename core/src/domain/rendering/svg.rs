use super::color::ColorCell;

/// 흑백 SVG (검은 선 + 흰 배경)
pub fn create_svg_bw(paths: &[(String, f64)], width: u32, height: u32) -> String {
    let mut svg = svg_header(width, height);
    svg.push_str("<rect width=\"100%\" height=\"100%\" fill=\"white\"/>");

    for (path, stroke_width) in paths {
        svg.push_str(&format!(
            "<path d=\"{}\" fill=\"none\" stroke=\"black\" stroke-width=\"{:.1}\" stroke-linecap=\"round\" stroke-linejoin=\"round\"/>",
            path, stroke_width
        ));
    }

    svg.push_str("</svg>");
    svg
}

/// 파스텔 SVG (블러 처리된 색상 배경 + 검은 선)
pub fn create_svg_pastel(
    paths: &[(String, f64)],
    cells: &[ColorCell],
    width: u32,
    height: u32,
) -> String {
    let mut svg = svg_header(width, height);

    // 블러 필터 정의
    let blur_radius = (width.max(height) / 16).max(10);
    svg.push_str(&format!(
        "<defs><filter id=\"bg-blur\"><feGaussianBlur stdDeviation=\"{}\"/></filter></defs>",
        blur_radius
    ));

    // 블러 처리된 배경 색상 격자
    svg.push_str("<g filter=\"url(#bg-blur)\">");
    for cell in cells {
        svg.push_str(&format!(
            "<rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" fill=\"{}\"/>",
            cell.x, cell.y, cell.w, cell.h, cell.color
        ));
    }
    svg.push_str("</g>");

    // 검은 선 (위에 그리기)
    for (path, stroke_width) in paths {
        svg.push_str(&format!(
            "<path d=\"{}\" fill=\"none\" stroke=\"black\" stroke-width=\"{:.1}\" stroke-linecap=\"round\" stroke-linejoin=\"round\"/>",
            path, stroke_width
        ));
    }

    svg.push_str("</svg>");
    svg
}

fn svg_header(width: u32, height: u32) -> String {
    format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {} {}\" width=\"{}\" height=\"{}\">",
        width, height, width, height
    )
}
