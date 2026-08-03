//! 선택된 폴리라인마다 SVG stroke 굵기를 정한다.
//!
//! 두 경로에서 규칙이 다르다 (`Weighting`). 선화는 원본 획 두께를 그대로
//! 쓰고, 사진은 에지 강도를 min..max 구간으로 정규화해 강약을 만든다.

use crate::domain::normalize;
use crate::domain::point::Point;
use crate::domain::weighting::Weighting;

/// 가장 약한 에지가 받는 stroke 두께 비율.
///
/// 예전 값 0.4는 **이목구비를 안 보이게 만들었다.** 정규화가 min..max 구간이라
/// 가장 약한 선은 magnitude가 실제로 얼마나 비슷하든 항상 최소값에 고정된다.
/// 그리고 가장 약한 선은 늘 눈·코·입이다 — 실측하면 눈이 0.80px, 머리 윤곽이
/// 2.00px로 잉크량이 2.5배 차이났다. 일러스트에서도 눈은 0.80px, 몸통 윤곽은
/// 1.80px였다.
///
/// "강한 에지는 굵게"는 사진의 논리다. 선화에서 눈·코·입은 대비가 약해도
/// 그림의 초점이라 윤곽선과 비슷한 무게로 그려야 한다 (마티스 원화도 그렇다).
/// 강약 표현(개선 B·I)은 유지하되 폭을 좁혀 사라지지 않게 한다.
const MIN_STROKE_SCALE: f64 = 0.75;

/// `stroke_width`의 기준 해상도.
///
/// stroke-width는 **viewBox 단위**라 그림에 대한 상대적 굵기가 작업 이미지
/// 크기에 따라 달라진다. 자동 크롭이 걸린 인물은 viewBox가 243, 크롭이 없는
/// 일러스트는 800이었는데, 같은 "2.0"이 각각 그림 폭의 0.82%와 0.25%였다.
/// 실측 잉크 커버리지도 5.56% 대 2.22%로 2.5배 차이났다 — 일러스트가
/// 철사처럼 얇게 보인 이유다.
///
/// 다른 기준값(`skeleton::min_branch_pixels`·`simplify::scaled_epsilon`·
/// `selection::min_length`)과 같은 규칙을 적용해, 슬라이더 값이
/// "그림 대비 상대 굵기"를 뜻하게 만든다.
const STROKE_REFERENCE_DIMENSION: f64 = 300.0;

/// Stroke 슬라이더의 기준값. 선화 경로에서 이 값이면 원본 획 두께를 그대로 쓴다.
const STROKE_SLIDER_NEUTRAL: f64 = 2.0;

/// 선화 경로에서 허용하는 최소 굵기(px). 아주 얇은 획도 보이게 한다.
const MIN_INK_STROKE: f64 = 1.0;

/// 슬라이더 값을 작업 이미지 크기에 비례한 viewBox 단위 굵기로 바꾼다.
pub fn scaled_width(base: f64, width: u32, height: u32) -> f64 {
    let dimension = width.max(height) as f64;
    base * dimension / STROKE_REFERENCE_DIMENSION
}

/// 선택된 폴리라인들의 stroke 굵기. 입력과 같은 순서로 돌려준다.
pub fn weights(
    selected: &[&[Point]],
    weighting: &Weighting,
    width: u32,
    height: u32,
    slider: f64,
) -> Vec<f64> {
    let averages: Vec<f64> = selected
        .iter()
        .map(|polyline| weighting.average_along(polyline, width))
        .collect();

    // 선화 경로에서는 값이 이미 '획 두께의 절반(px)'이다. 정규화하면 그 정보가
    // 날아가므로 그대로 굵기로 쓴다 — 원본의 굵은 획은 굵게, 얇은 획은 얇게.
    if weighting.is_ink() {
        let boost = slider / STROKE_SLIDER_NEUTRAL;
        return averages
            .iter()
            .map(|&radius| (2.0 * radius * boost).max(MIN_INK_STROKE))
            .collect();
    }

    let base_stroke = scaled_width(slider, width, height);

    // 임계값을 넘은 에지들만 남아 magnitude가 서로 비슷하므로
    // 0..max가 아니라 min..max 구간으로 정규화해야 강약이 드러난다.
    let Some(normalized) = normalize::min_max(&averages) else {
        return vec![base_stroke; selected.len()];
    };

    normalized
        .iter()
        .map(|&n| base_stroke * (MIN_STROKE_SCALE + (1.0 - MIN_STROKE_SCALE) * n))
        .collect()
}
