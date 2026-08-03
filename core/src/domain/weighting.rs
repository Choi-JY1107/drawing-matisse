//! 선 굵기와 선 선택 점수의 **근거가 되는 스칼라 필드**.
//!
//! 전처리(`preprocessing`)가 만들고 선 선택(`tracing::selection`)과
//! 선 두께(`rendering::stroke`)가 읽는다. 두 경로에서 값의 뜻이 다르므로
//! 필드를 날 슬라이스로 넘기지 않고 어느 경로의 값인지 함께 들고 다닌다.

use crate::domain::point::Point;

/// 선 굵기와 선 선택 점수를 정하는 근거. 경로마다 뜻이 다르다.
pub enum Weighting {
    /// 사진: gradient magnitude. 강한 에지를 굵게.
    EdgeStrength(Vec<f64>),
    /// 선화: 원본 획 두께의 절반(px). 굵은 획을 굵게 — 원본을 그대로 따른다.
    InkRadius(Vec<f64>),
}

impl Weighting {
    /// 선화 경로(잉크 골격)인지. 값의 뜻이 갈리는 분기점이다.
    pub fn is_ink(&self) -> bool {
        matches!(self, Weighting::InkRadius(_))
    }

    /// 폴리라인이 지나는 위치들의 필드 값 평균.
    /// 선 두께 계산과 선 선택 점수가 함께 쓴다.
    pub fn average_along(&self, polyline: &[Point], width: u32) -> f64 {
        if polyline.is_empty() {
            return 0.0;
        }

        let field = self.field();
        let w = width as usize;
        let sum: f64 = polyline
            .iter()
            .map(|p| {
                let idx = p.y as usize * w + p.x as usize;
                field.get(idx).copied().unwrap_or(0.0)
            })
            .sum();

        sum / polyline.len() as f64
    }

    fn field(&self) -> &[f64] {
        match self {
            Weighting::EdgeStrength(values) => values,
            Weighting::InkRadius(values) => values,
        }
    }
}
