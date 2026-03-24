use image::DynamicImage;
use image::GenericImageView;

const GRID_COLS: u32 = 8;
const GRID_ROWS: u32 = 8;

pub struct ColorCell {
    pub x: u32,
    pub y: u32,
    pub w: u32,
    pub h: u32,
    pub color: String,
}

/// 이미지를 격자로 나누고 각 셀의 평균 색상을 파스텔로 변환
pub fn sample_grid_colors(img: &DynamicImage) -> Vec<ColorCell> {
    let (width, height) = img.dimensions();
    let cell_w = width / GRID_COLS;
    let cell_h = height / GRID_ROWS;

    let mut cells = Vec::new();

    for row in 0..GRID_ROWS {
        for col in 0..GRID_COLS {
            let x = col * cell_w;
            let y = row * cell_h;
            let w = if col == GRID_COLS - 1 { width - x } else { cell_w };
            let h = if row == GRID_ROWS - 1 { height - y } else { cell_h };

            let color = sample_cell_color(img, x, y, w, h);
            cells.push(ColorCell { x, y, w, h, color });
        }
    }

    cells
}

/// 셀 영역의 평균 색상을 샘플링하고 파스텔로 변환
fn sample_cell_color(img: &DynamicImage, x: u32, y: u32, w: u32, h: u32) -> String {
    let step_x = (w / 4).max(1);
    let step_y = (h / 4).max(1);

    let mut sum_r = 0.0;
    let mut sum_g = 0.0;
    let mut sum_b = 0.0;
    let mut count = 0;

    let (img_w, img_h) = img.dimensions();
    let mut sy = y;
    while sy < y + h {
        let mut sx = x;
        while sx < x + w {
            let px = sx.min(img_w - 1);
            let py = sy.min(img_h - 1);
            let pixel = img.get_pixel(px, py);
            sum_r += pixel[0] as f64;
            sum_g += pixel[1] as f64;
            sum_b += pixel[2] as f64;
            count += 1;
            sx += step_x;
        }
        sy += step_y;
    }

    if count == 0 {
        return "#e8e0d8".to_string();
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

fn to_pastel(r: f64, g: f64, b: f64) -> (f64, f64, f64) {
    let (h, s, l) = rgb_to_hsl(r, g, b);
    let pastel_s = s * 0.4;
    let pastel_l = 0.6 + l * 0.25;
    hsl_to_rgb(h, pastel_s, pastel_l.min(0.88))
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
