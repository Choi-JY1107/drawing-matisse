use image::DynamicImage;
use image::GenericImageView;

pub fn decode_image(buffer: &[u8]) -> Option<DynamicImage> {
    image::load_from_memory(buffer).ok()
}

pub fn decode_and_resize(buffer: &[u8], max_dimension: u32) -> Option<DynamicImage> {
    let img = decode_image(buffer)?;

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
