use image::DynamicImage;
use image::GenericImageView;

/// 디코드 후 한 변이 `max_dimension`을 넘으면 축소한다 (0 = 원본 유지).
pub fn decode_and_resize(buffer: &[u8], max_dimension: u32) -> Option<DynamicImage> {
    let img = image::load_from_memory(buffer).ok()?;

    if max_dimension == 0 {
        return Some(img);
    }

    let (w, h) = img.dimensions();
    if w.max(h) <= max_dimension {
        return Some(img);
    }

    Some(img.resize(
        max_dimension,
        max_dimension,
        image::imageops::FilterType::Lanczos3,
    ))
}
