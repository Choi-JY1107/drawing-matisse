/// path별로 다른 stroke-width, stroke-color를 적용하여 SVG 생성
pub fn create_svg(paths: &[(String, f64, String)], width: u32, height: u32) -> String {
    let mut svg = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {} {}\" width=\"{}\" height=\"{}\">",
        width, height, width, height
    );

    svg.push_str("<rect width=\"100%\" height=\"100%\" fill=\"white\"/>");

    for (path, stroke_width, color) in paths {
        svg.push_str(&format!(
            "<path d=\"{}\" fill=\"none\" stroke=\"{}\" stroke-width=\"{:.1}\" stroke-linecap=\"round\" stroke-linejoin=\"round\"/>",
            path, color, stroke_width
        ));
    }

    svg.push_str("</svg>");
    svg
}
