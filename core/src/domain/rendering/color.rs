use image::DynamicImage;
use image::GenericImageView;
use crate::domain::point::Point;

/// 폴리라인 중심점에서 원본 이미지 색상을 샘플링하고 파스텔 톤으로 변환
pub fn sample_pastel_color(polyline: &[Point], img: &DynamicImage) -> String {
    if polyline.is_empty() {
        return "#b0b0b0".to_string();
    }

    let (w, h) = img.dimensions();
    let (sum_r, sum_g, sum_b, count) = sample_colors(polyline, img, w, h);

    if count == 0 {
        return "#b0b0b0".to_string();
    }

    let avg_r = (sum_r / count as f64) / 255.0;
    let avg_g = (sum_g / count as f64) / 255.0;
    let avg_b = (sum_b / count as f64) / 255.0;

    let (pr, pg, pb) = to_pastel(avg_r, avg_g, avg_b);

    format!(
        "#{:02x}{:02x}{:02x}",
        (pr * 255.0) as u8,
        (pg * 255.0) as u8,
        (pb * 255.0) as u8,
    )
}

/// 폴리라인의 일부 점에서 색상 샘플링 (최대 20개 점)
fn sample_colors(polyline: &[Point], img: &DynamicImage, w: u32, h: u32) -> (f64, f64, f64, usize) {
    let step = (polyline.len() / 20).max(1);
    let mut sum_r = 0.0;
    let mut sum_g = 0.0;
    let mut sum_b = 0.0;
    let mut count = 0;

    for point in polyline.iter().step_by(step) {
        let x = (point.x as u32).min(w - 1);
        let y = (point.y as u32).min(h - 1);
        let pixel = img.get_pixel(x, y);

        sum_r += pixel[0] as f64;
        sum_g += pixel[1] as f64;
        sum_b += pixel[2] as f64;
        count += 1;
    }

    (sum_r, sum_g, sum_b, count)
}

/// RGB → 파스텔 톤 변환 (채도 낮추고 밝기 올림)
fn to_pastel(r: f64, g: f64, b: f64) -> (f64, f64, f64) {
    let (h, s, l) = rgb_to_hsl(r, g, b);
    let pastel_s = s * 0.45;
    let pastel_l = 0.55 + l * 0.3;
    hsl_to_rgb(h, pastel_s, pastel_l.min(0.85))
}

fn rgb_to_hsl(r: f64, g: f64, b: f64) -> (f64, f64, f64) {
    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    let l = (max + min) / 2.0;

    if (max - min).abs() < 1e-10 {
        return (0.0, 0.0, l);
    }

    let d = max - min;
    let s = if l > 0.5 { d / (2.0 - max - min) } else { d / (max + min) };

    let h = if (max - r).abs() < 1e-10 {
        ((g - b) / d + if g < b { 6.0 } else { 0.0 }) / 6.0
    } else if (max - g).abs() < 1e-10 {
        ((b - r) / d + 2.0) / 6.0
    } else {
        ((r - g) / d + 4.0) / 6.0
    };

    (h, s, l)
}

fn hsl_to_rgb(h: f64, s: f64, l: f64) -> (f64, f64, f64) {
    if s.abs() < 1e-10 {
        return (l, l, l);
    }

    let q = if l < 0.5 { l * (1.0 + s) } else { l + s - l * s };
    let p = 2.0 * l - q;

    (
        hue_to_rgb(p, q, h + 1.0 / 3.0),
        hue_to_rgb(p, q, h),
        hue_to_rgb(p, q, h - 1.0 / 3.0),
    )
}

fn hue_to_rgb(p: f64, q: f64, t: f64) -> f64 {
    let t = if t < 0.0 { t + 1.0 } else if t > 1.0 { t - 1.0 } else { t };

    if t < 1.0 / 6.0 {
        return p + (q - p) * 6.0 * t;
    }
    if t < 1.0 / 2.0 {
        return q;
    }
    if t < 2.0 / 3.0 {
        return p + (q - p) * (2.0 / 3.0 - t) * 6.0;
    }
    p
}
