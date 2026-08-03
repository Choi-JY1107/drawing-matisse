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

/// 배경 워시가 쓸 수 있는 명도 범위.
///
/// 원본 명도를 그대로 쓰면 안 된다 — 검은 머리가 #333이 되고 그 위에 올라가는
/// **검은 선이 사라진다.** 선이 읽히는 하한까지만 압축하고 그 안에서 원본의
/// 명도 순서를 유지한다. `WASH_FLOOR`(#828282)에서 검은 선의 대비는 6.2:1이다.
const WASH_FLOOR: f64 = 130.0;
const WASH_CEIL: f64 = 250.0;

/// 원본 채도를 얼마나 남길지. 1.0이면 원본 그대로, 0.0이면 무채색.
/// 낮출수록 수채 밑그림처럼 연해지고, 올리면 원본 사진에 가까워진다.
const WASH_SATURATION: f64 = 0.45;

/// 표본이 없는 셀의 대체색 (`WASH_FLOOR`~`WASH_CEIL`의 중간).
/// 이미지가 격자보다 작아 셀 폭이 0이 될 때만 쓰인다.
const WASH_FALLBACK: (u8, u8, u8) = (0xBE, 0xBE, 0xBE);

/// 이미지를 격자로 나누고 각 셀의 평균 색상을 배경 워시 색으로 바꾼다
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
        return to_hex(WASH_FALLBACK);
    }

    let avg_r = sum_r / count as f64;
    let avg_g = sum_g / count as f64;
    let avg_b = sum_b / count as f64;

    to_hex(map_to_wash(avg_r, avg_g, avg_b))
}

fn to_hex((r, g, b): (u8, u8, u8)) -> String {
    format!("#{:02x}{:02x}{:02x}", r, g, b)
}

/// 원본 RGB를 배경 워시 색으로 바꾼다. **원본의 hue와 명도 순서를 유지한다.**
///
/// 팔레트 스냅을 쓰지 않는다. 예전 구현은 hue를 17색 팔레트에 몰아넣고 진하기를
/// 절대 chroma에 비례시켰는데, 어두운 색은 `max - min`도 같이 줄어들어 진하기가
/// 떨어졌다. 그래서 **어두운 색이 더 밝게** 나왔다 — 실측으로 어두운 빨강
/// `[60,8,8]`이 `#f7b7b5`, 밝은 빨강 `[255,40,40]`이 `#ffaaa8`로 순서가 뒤집혔고
/// 순수 검정은 `#e6e6e6`(밝은 회색)이 됐다. 명암 정보가 통째로 사라져서
/// 검은 머리와 밝은 벽이 같은 색이 됐다.
///
/// 지금은 luma를 기준으로 (1) 명도를 선이 읽히는 범위로 압축하고 (2) 채도만
/// 낮춘다. 편차를 luma 기준으로 줄이므로 hue가 돌지 않는다.
fn map_to_wash(r: f64, g: f64, b: f64) -> (u8, u8, u8) {
    let luma = 0.2126 * r + 0.7152 * g + 0.0722 * b;
    let target = WASH_FLOOR + (luma / 255.0) * (WASH_CEIL - WASH_FLOOR);

    // 원본의 채널 편차를 그대로 축소해 옮긴다 (hue 보존, 채도만 감소)
    let washed = |channel: f64| -> u8 {
        (target + (channel - luma) * WASH_SATURATION).clamp(0.0, 255.0) as u8
    };

    (washed(r), washed(g), washed(b))
}
