use crate::domain::point::Point;
use base64::{engine::general_purpose::STANDARD as BASE64, Engine as _};
use image::{GrayImage, Luma, Rgb, RgbImage};
use std::io::Cursor;

pub fn grayscale_to_png_base64(gray: &GrayImage) -> String {
    let mut buf = Cursor::new(Vec::new());
    gray.write_to(&mut buf, image::ImageFormat::Png).unwrap();
    BASE64.encode(buf.into_inner())
}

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

pub fn components_to_colored_png(
    components: &[Vec<(u32, u32)>],
    width: u32,
    height: u32,
) -> String {
    let mut img = RgbImage::new(width, height);

    // Fill with white background
    for pixel in img.pixels_mut() {
        *pixel = Rgb([255, 255, 255]);
    }

    // Color each component
    for (idx, component) in components.iter().enumerate() {
        let color = component_color(idx);
        for &(x, y) in component {
            img.put_pixel(x, y, Rgb(color));
        }
    }

    let mut buf = Cursor::new(Vec::new());
    img.write_to(&mut buf, image::ImageFormat::Png).unwrap();
    BASE64.encode(buf.into_inner())
}

fn component_color(index: usize) -> [u8; 3] {
    let hue = ((index * 137) % 360) as f64;
    hsv_to_rgb(hue, 0.7, 0.9)
}

fn hsv_to_rgb(h: f64, s: f64, v: f64) -> [u8; 3] {
    let c = v * s;
    let x = c * (1.0 - ((h / 60.0) % 2.0 - 1.0).abs());
    let m = v - c;

    let (r, g, b) = match (h / 60.0) as u32 {
        0 => (c, x, 0.0),
        1 => (x, c, 0.0),
        2 => (0.0, c, x),
        3 => (0.0, x, c),
        4 => (x, 0.0, c),
        _ => (c, 0.0, x),
    };

    [
        ((r + m) * 255.0) as u8,
        ((g + m) * 255.0) as u8,
        ((b + m) * 255.0) as u8,
    ]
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
