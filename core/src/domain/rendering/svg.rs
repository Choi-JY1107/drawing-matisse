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
