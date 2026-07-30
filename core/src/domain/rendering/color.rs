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

/// 파스텔 팔레트: (hue 기준각도, R, G, B)
const PASTEL_PALETTE: [(f64, u8, u8, u8); 17] = [
    (0.0, 0xFF, 0x9E, 0x9B),   // 빨강 → 연분홍
    (15.0, 0xFF, 0xA9, 0x8F),  // 주홍 → 피치
    (30.0, 0xFF, 0xD0, 0xA1),  // 오렌지 → 연오렌지
    (40.0, 0xFF, 0xE0, 0xC6),  // 피치 → 크림
    (50.0, 0xFF, 0xF5, 0x6E),  // 황금 → 밝은 노랑
    (60.0, 0xFF, 0xFA, 0x82),  // 노랑 → 연노랑
    (90.0, 0xBC, 0xFF, 0x66),  // 연두 → 라임
    (120.0, 0x68, 0xD1, 0x68), // 초록 → 연초록
    (150.0, 0x98, 0xEB, 0xDC), // 민트 → 연민트
    (170.0, 0x46, 0xD2, 0xD2), // 틸 → 연틸
    (190.0, 0xAC, 0xF3, 0xFF), // 시안 → 연시안
    (210.0, 0x93, 0xDA, 0xFF), // 하늘 → 연하늘
    (230.0, 0xBE, 0xCD, 0xFF), // 파랑 → 연파랑
    (270.0, 0xD0, 0xAA, 0xFF), // 보라 → 연보라
    (300.0, 0xFF, 0x82, 0xFF), // 마젠타 → 연마젠타
    (330.0, 0xFF, 0xB6, 0xC1), // 핑크 → 연핑크
    (360.0, 0xFF, 0x9E, 0x9B), // wrap-around (빨강)
];

const GRAY_PASTEL: (u8, u8, u8) = (0xE6, 0xE6, 0xE6);

/// 이미지를 격자로 나누고 각 셀의 평균 색상을 파스텔 팔레트에서 매핑
pub fn sample_grid_colors(img: &DynamicImage) -> Vec<ColorCell> {
    let (width, height) = img.dimensions();
    let cell_w = width / GRID_COLS;
    let cell_h = height / GRID_ROWS;

    let mut cells = Vec::new();

    for row in 0..GRID_ROWS {
        for col in 0..GRID_COLS {
            let x = col * cell_w;
            let y = row * cell_h;
            let w = match col == GRID_COLS - 1 {
                true => width - x,
                false => cell_w,
            };
            let h = match row == GRID_ROWS - 1 {
                true => height - y,
                false => cell_h,
            };

            let color = sample_cell_color(img, x, y, w, h);
            cells.push(ColorCell { x, y, w, h, color });
        }
    }

    cells
}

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
        return format!(
            "#{:02x}{:02x}{:02x}",
            GRAY_PASTEL.0, GRAY_PASTEL.1, GRAY_PASTEL.2
        );
    }

    let avg_r = sum_r / count as f64;
    let avg_g = sum_g / count as f64;
    let avg_b = sum_b / count as f64;

    let (pastel_r, pastel_g, pastel_b) = map_to_pastel(avg_r, avg_g, avg_b);

    format!("#{:02x}{:02x}{:02x}", pastel_r, pastel_g, pastel_b)
}

/// 원본 RGB를 파스텔 팔레트에서 가장 가까운 색으로 매핑
fn map_to_pastel(r: f64, g: f64, b: f64) -> (u8, u8, u8) {
    let saturation = compute_saturation(r, g, b);

    // 무채색이면 회색 파스텔
    if saturation < 0.12 {
        return GRAY_PASTEL;
    }

    let hue = compute_hue(r, g, b);

    // 팔레트에서 가장 가까운 hue 찾기
    let (base_r, base_g, base_b) = find_nearest_pastel(hue);

    // 원본 밝기에 따라 약간 조정 (밝은 원본 → 더 밝은 파스텔)
    let original_lightness = (r + g + b) / (3.0 * 255.0);
    let blend = 0.3 * original_lightness;

    let pr = (base_r as f64 * (1.0 - blend) + 255.0 * blend).min(255.0) as u8;
    let pg = (base_g as f64 * (1.0 - blend) + 255.0 * blend).min(255.0) as u8;
    let pb = (base_b as f64 * (1.0 - blend) + 255.0 * blend).min(255.0) as u8;

    (pr, pg, pb)
}

fn find_nearest_pastel(hue: f64) -> (u8, u8, u8) {
    let mut best_dist = f64::MAX;
    let mut best = (
        PASTEL_PALETTE[0].1,
        PASTEL_PALETTE[0].2,
        PASTEL_PALETTE[0].3,
    );

    for &(palette_hue, r, g, b) in &PASTEL_PALETTE {
        let dist = hue_distance(hue, palette_hue);
        if dist < best_dist {
            best_dist = dist;
            best = (r, g, b);
        }
    }

    best
}

fn hue_distance(a: f64, b: f64) -> f64 {
    let diff = (a - b).abs();
    diff.min(360.0 - diff)
}

fn compute_hue(r: f64, g: f64, b: f64) -> f64 {
    let r = r / 255.0;
    let g = g / 255.0;
    let b = b / 255.0;
    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    let d = max - min;

    if d.abs() < 1e-10 {
        return 0.0;
    }

    let h = match () {
        _ if (max - r).abs() < 1e-10 => 60.0 * (((g - b) / d) % 6.0),
        _ if (max - g).abs() < 1e-10 => 60.0 * ((b - r) / d + 2.0),
        _ => 60.0 * ((r - g) / d + 4.0),
    };

    match h < 0.0 {
        true => h + 360.0,
        false => h,
    }
}

fn compute_saturation(r: f64, g: f64, b: f64) -> f64 {
    let max = r.max(g).max(b);
    let min = r.min(g).min(b);

    if max < 1e-10 {
        return 0.0;
    }

    (max - min) / max
}
