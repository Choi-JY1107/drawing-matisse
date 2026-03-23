use image::DynamicImage;
use image::GenericImageView;

pub fn decode_image(buffer: &[u8]) -> Option<DynamicImage> {
    image::load_from_memory(buffer).ok()
}

pub fn decode_and_resize(buffer: &[u8], max_dimension: u32) -> Option<DynamicImage> {
    let img = decode_image(buffer)?;

    if max_dimension > 0 {
        let (w, h) = img.dimensions();
        let max_dim = w.max(h);
        if max_dim > max_dimension {
            Some(img.resize(max_dimension, max_dimension, image::imageops::FilterType::Lanczos3))
        } else {
            Some(img)
        }
    } else {
        Some(img)
    }
}
