//! 디버그 모드의 중간 결과 인코딩.
//!
//! 폴리라인 시각화는 SVG 생성이라 `rendering::svg`에 있고, 여기에는
//! 외부 크레이트가 필요한 PNG/base64 인코딩만 남는다.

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
