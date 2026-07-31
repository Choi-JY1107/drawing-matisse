//! 어두운 획을 직접 이진화한 **잉크 마스크**와, 그 마스크가 선화인지 판정.
//!
//! Sobel은 경계마다 윤곽을 만들기 때문에 원본의 굵은 획 하나가 **평행한 두 선**이
//! 된다. 눈처럼 작은 특징에서는 두 윤곽이 만나 **속 빈 고리**가 되고, 축소해서
//! 보면 눈이 아니라 흐릿한 얼룩으로 읽힌다. 획을 감싸는 대신 획 자체를 이진화해
//! 골격화하면 획 하나가 중심선 하나가 된다.
//!
//! 이 방식은 **선화에만** 맞다. 사진의 어두운 영역은 머리·옷 같은 큰 덩어리라
//! 골격이 윤곽이 아닌 척추가 되어버린다. 그래서 잉크가 정말 '획처럼 얇은지'를
//! 재서 스스로 판정하고, 아니면 호출자가 기존 에지 경로를 쓰게 한다.

use image::GrayImage;

/// 잉크 마스크와 픽셀별 잉크 반경(거리 변환).
/// 반경은 획 중심에서 가장 크고, 그 값이 곧 획 두께의 절반이다.
pub struct Ink {
    pub mask: Vec<bool>,
    pub radius: Vec<f64>,
}

/// 잉크가 화면에서 차지할 수 있는 최대 비율.
/// 이보다 넓으면 획이 아니라 칠해진 면이다.
const MAX_INK_FRACTION: f64 = 0.35;

/// 잉크가 화면에서 차지해야 할 최소 비율. 너무 적으면 판정이 불안정하다.
const MIN_INK_FRACTION: f64 = 0.005;

/// 선화로 보는 최소 '평탄' 비율 — gradient magnitude가 정확히 0인 픽셀의 비율.
///
/// 플랫한 색으로 칠한 그림은 넓은 단색 면이 있어 그 안에서 gradient가 정확히
/// 0이 된다. 사진에는 그런 면이 거의 없다. 실측값:
///
/// | 입력 | 평탄 비율 |
/// |------|----------|
/// | 카피바라 일러스트 | 71.7% |
/// | 마티스 원화 스캔 | 57.2% |
/// | 인물 사진 | 23.7~24.5% |
/// | 인물 크롭 | 19.5% |
///
/// 2.3배 격차에 겹침이 없다. 무엇보다 **그림 스타일 자체의 성질**이라
/// 크롭이나 해상도가 바뀌어도 흔들리지 않는다.
///
/// 처음에는 '획의 평균 반경 / 한 변'을 썼는데 크롭에 따라 뒤집혔다.
/// 마티스 원화는 전체에서 1.05%(선화)였다가 종이 여백을 잘라내면 같은 획이
/// 1.9%(사진)가 됐다. 획 두께는 그대로인데 분모가 줄어서다.
const MIN_FLAT_FRACTION: f64 = 0.40;

/// gradient가 평탄한 면을 얼마나 갖고 있는지로 선화인지 판정한다.
pub fn looks_like_line_art(magnitudes: &[f64]) -> bool {
    if magnitudes.is_empty() {
        return false;
    }

    let flat = magnitudes.iter().filter(|&&m| m <= 0.0).count() as f64;
    flat / magnitudes.len() as f64 >= MIN_FLAT_FRACTION
}

pub fn extract(gray: &GrayImage) -> Ink {
    let threshold = otsu_threshold(gray);
    let mask: Vec<bool> = gray.pixels().map(|p| (p.0[0] as u32) < threshold).collect();
    let (width, height) = gray.dimensions();
    let radius = distance_to_background(&mask, width, height);

    Ink { mask, radius }
}

/// 잉크 양이 획으로 그린 그림다운 범위인지.
/// 화면의 절반이 잉크면 획이 아니라 칠해진 면이다.
pub fn has_plausible_amount(ink: &Ink) -> bool {
    let fraction = ink.mask.iter().filter(|&&m| m).count() as f64 / ink.mask.len() as f64;
    (MIN_INK_FRACTION..=MAX_INK_FRACTION).contains(&fraction)
}

/// Otsu: 클래스 간 분산을 최대화하는 밝기 문턱값.
/// 획과 바탕이 뚜렷하게 갈리는 선화에서 특히 안정적이다.
fn otsu_threshold(gray: &GrayImage) -> u32 {
    let mut histogram = [0_u32; 256];
    for pixel in gray.pixels() {
        histogram[pixel.0[0] as usize] += 1;
    }

    let total: u32 = histogram.iter().sum();
    if total == 0 {
        return 128;
    }

    let sum_all: f64 = histogram
        .iter()
        .enumerate()
        .map(|(level, &n)| level as f64 * n as f64)
        .sum();

    let mut best_level = 128_u32;
    let mut best_variance = -1.0;
    let mut weight_below = 0.0;
    let mut sum_below = 0.0;

    for (level, &n) in histogram.iter().enumerate() {
        weight_below += n as f64;
        sum_below += level as f64 * n as f64;

        let weight_above = total as f64 - weight_below;
        if weight_below <= 0.0 || weight_above <= 0.0 {
            continue;
        }

        let mean_below = sum_below / weight_below;
        let mean_above = (sum_all - sum_below) / weight_above;
        let delta = mean_below - mean_above;
        let variance = weight_below * weight_above * delta * delta;

        if variance > best_variance {
            best_variance = variance;
            best_level = level as u32;
        }
    }

    best_level
}

const DIAGONAL: f64 = std::f64::consts::SQRT_2;

/// 잉크 픽셀에서 가장 가까운 바탕까지의 거리 (chamfer 2패스 근사).
/// 획 중심의 값이 획 두께의 절반이 된다.
fn distance_to_background(mask: &[bool], width: u32, height: u32) -> Vec<f64> {
    let w = width as i64;
    let h = height as i64;
    let mut distance: Vec<f64> = mask
        .iter()
        .map(|&is_ink| match is_ink {
            true => f64::INFINITY,
            false => 0.0,
        })
        .collect();

    // 화면 밖은 바탕으로 본다 — 테두리에 닿은 잉크가 무한대로 남지 않게 한다.
    let sample = |distance: &Vec<f64>, x: i64, y: i64| -> f64 {
        let inside = x >= 0 && y >= 0 && x < w && y < h;
        match inside {
            true => distance[(y * w + x) as usize],
            false => 0.0,
        }
    };

    for y in 0..h {
        for x in 0..w {
            let idx = (y * w + x) as usize;
            if distance[idx] == 0.0 {
                continue;
            }

            let best = (sample(&distance, x - 1, y) + 1.0)
                .min(sample(&distance, x, y - 1) + 1.0)
                .min(sample(&distance, x - 1, y - 1) + DIAGONAL)
                .min(sample(&distance, x + 1, y - 1) + DIAGONAL);
            distance[idx] = distance[idx].min(best);
        }
    }

    for y in (0..h).rev() {
        for x in (0..w).rev() {
            let idx = (y * w + x) as usize;
            if distance[idx] == 0.0 {
                continue;
            }

            let best = (sample(&distance, x + 1, y) + 1.0)
                .min(sample(&distance, x, y + 1) + 1.0)
                .min(sample(&distance, x + 1, y + 1) + DIAGONAL)
                .min(sample(&distance, x - 1, y + 1) + DIAGONAL);
            distance[idx] = distance[idx].min(best);
        }
    }

    distance
}
