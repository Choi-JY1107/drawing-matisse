//! min..max 구간 정규화.
//!
//! 임계값을 넘은 값들만 남으면 서로 비슷해지므로 0..max가 아니라 **min..max**
//! 구간으로 정규화해야 강약이 드러난다. 선 두께(`rendering::stroke`)와
//! 선 선택 점수(`tracing::selection`)가 이 규칙을 함께 쓴다.

/// 구간이 이보다 좁으면 정규화가 0으로 나누기가 된다.
const FLAT_RANGE: f64 = 1e-10;

/// 값들을 min..max 구간에서 0.0~1.0으로 옮긴다.
///
/// 구간이 사실상 0이면 `None` — 강약이 없다는 뜻이라 무엇을 돌려줄지는
/// 호출자가 정한다 (선 두께는 기본 굵기, 선 선택은 1.0).
pub fn min_max(values: &[f64]) -> Option<Vec<f64>> {
    let min = values.iter().cloned().fold(f64::MAX, f64::min);
    let max = values.iter().cloned().fold(0.0_f64, f64::max);
    let range = max - min;

    if range < FLAT_RANGE {
        return None;
    }

    Some(values.iter().map(|&v| (v - min) / range).collect())
}
