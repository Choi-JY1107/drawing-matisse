use crate::domain::point::Point;
use base64::{engine::general_purpose::STANDARD as BASE64, Engine as _};
use image::{GrayImage, Luma};
use std::io::Cursor;

pub fn edges_to_png_base64(edges: &[bool], width: u32, height: u32) -> String {
    let mut img = GrayImage::new(width, height);

    for (i, &is_edge) in edges.iter().enumerate() {
        let x = (i as u32) % width;
        let y = (i as u32) / width;
        let value = match is_edge {
            true => 255,
            false => 0,
        };
        img.put_pixel(x, y, Luma([value]));
    }

    let mut buf = Cursor::new(Vec::new());
    img.write_to(&mut buf, image::ImageFormat::Png).unwrap();
    BASE64.encode(buf.into_inner())
}

pub fn polylines_to_svg_lines(
    polylines: &[Vec<Point>],
    width: u32,
    height: u32,
    stroke_width: f64,
) -> String {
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
