use crate::domain::point::Point;
use std::collections::HashMap;

const GRID_COLS: u32 = 4;
const GRID_ROWS: u32 = 4;

/// 선으로 그릴 가치가 있는 최소 길이(px). 이보다 짧은 조각은
/// 셀 대표로도 뽑지 않는다 — 30개 슬롯을 몇 px짜리 점에 낭비하지 않기 위함.
const MIN_LENGTH: f64 = 24.0;

/// 공간 분산 선택: 격자 기반으로 골고루 뽑은 뒤, 남은 할당량을 길이순으로 채움
pub fn select_distributed(
    polylines: &[Vec<Point>],
    max_count: usize,
    width: u32,
    height: u32,
) -> Vec<usize> {
    if polylines.is_empty() {
        return vec![];
    }

    let lengths: Vec<f64> = polylines
        .iter()
        .map(|p| compute_polyline_length(p))
        .collect();
    let scored: Vec<(usize, f64, u32)> = polylines
        .iter()
        .enumerate()
        .map(|(i, p)| (i, lengths[i], compute_cell(p, width, height)))
        .collect();

    // 너무 짧은 조각은 후보에서 제외. 전부 짧으면 필터를 포기해 빈 결과를 피한다.
    let long_enough: Vec<(usize, f64, u32)> = scored
        .iter()
        .filter(|&&(_, len, _)| len >= MIN_LENGTH)
        .copied()
        .collect();
    let pool = match long_enough.is_empty() {
        true => scored,
        false => long_enough,
    };

    // 각 셀별로 가장 긴 선 1개씩 우선 선택
    let mut cell_best: HashMap<u32, (usize, f64)> = HashMap::new();
    for &(i, len, cell) in &pool {
        let entry = cell_best.entry(cell).or_insert((i, len));
        if len > entry.1 {
            *entry = (i, len);
        }
    }

    let mut selected: Vec<usize> = cell_best.values().map(|&(i, _)| i).collect();
    // 셀 대표를 길이순 정렬
    selected.sort_by(|&a, &b| {
        lengths[b]
            .partial_cmp(&lengths[a])
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    selected.truncate(max_count);

    if selected.len() >= max_count {
        return selected;
    }

    // 남은 할당량을 길이순으로 채움
    let mut remaining: Vec<(usize, f64)> = pool
        .iter()
        .filter(|(i, _, _)| !selected.contains(i))
        .map(|&(i, len, _)| (i, len))
        .collect();
    remaining.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));

    let budget = max_count - selected.len();
    for (i, _) in remaining.into_iter().take(budget) {
        selected.push(i);
    }

    selected
}

fn compute_cell(polyline: &[Point], width: u32, height: u32) -> u32 {
    let (sum_x, sum_y) = polyline
        .iter()
        .fold((0.0, 0.0), |(sx, sy), p| (sx + p.x, sy + p.y));
    let n = polyline.len() as f64;
    let cx = sum_x / n;
    let cy = sum_y / n;

    let col = ((cx / width as f64) * GRID_COLS as f64).min(GRID_COLS as f64 - 1.0) as u32;
    let row = ((cy / height as f64) * GRID_ROWS as f64).min(GRID_ROWS as f64 - 1.0) as u32;
    row * GRID_COLS + col
}

fn compute_polyline_length(points: &[Point]) -> f64 {
    if points.len() < 2 {
        return 0.0;
    }

    let mut length = 0.0;
    for i in 1..points.len() {
        length += points[i].distance_to(&points[i - 1]);
    }
    length
}
