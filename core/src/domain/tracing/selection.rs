use crate::domain::point::Point;
use crate::domain::preprocessing::edge;
use std::collections::HashMap;

/// 격자를 4x4에서 6x6으로 좁혔다. 얼굴은 화면의 좁은 영역에 몰려 있어서
/// 굵은 격자에서는 눈·코·입이 한두 셀에 전부 들어가 셀당 상한에 걸렸다.
/// 셀이 작아지면 특징마다 자기 셀을 갖고 각각 뽑힐 수 있다.
const GRID_COLS: u32 = 6;
const GRID_ROWS: u32 = 6;

/// 선으로 그릴 가치가 있는 최소 길이를 이미지 한 변의 비율로 정한다.
///
/// 예전에는 24px 고정이었다. 800px 사진에서는 타당하지만, 자동 크롭으로
/// 300px 영역만 남으면 눈·콧구멍·입은 길이가 10~30px이라 통째로 걸러졌다.
/// 얼굴이 윤곽만 남고 이목구비가 사라진 가장 직접적인 원인이다.
const MIN_LENGTH_RATIO: f64 = 0.03;
const MIN_LENGTH_FLOOR: f64 = 10.0;

/// 한 셀에서 뽑을 수 있는 최대 선 개수.
/// **하한이 아니라 상한**이라는 점이 중요하다. 예전 방식은 셀마다 대표를
/// 1개씩 보장했는데, 빈 벽·천장이 넓은 사진에서는 그 보장이 배경 선을
/// 강제로 끌어들였다. 상한만 두면 한쪽 몰림도 막고 강제 배정도 없다.
const MAX_PER_CELL: usize = 3;

/// 길이 점수의 지수. 1.0(길이에 정비례)이면 길이가 점수를 독점한다.
/// 천장 몰딩 450px과 눈 20px은 22배 차이라 강도·곡률·중심 가중치를
/// 다 합쳐도 역전이 불가능했다. 0.4로 낮추면 같은 차이가 3.5배로 줄어
/// 나머지 신호가 실제로 순위를 결정한다.
const LENGTH_EXPONENT: f64 = 0.4;

/// 이 값 이상의 wiggle(경로 길이 / 양 끝점 거리)이면 완전한 곡선으로 본다.
/// 천장 몰딩·벽 이음새 같은 배경 직선은 wiggle이 1.0에 가깝다.
const WIGGLE_FULL: f64 = 2.5;

/// 화면 가장자리에 있는 선이 받는 점수 배율.
/// 에지 강도와 직선성만으로는 천장 몰딩(강한 직선)과 집 지붕선(강한 직선)을
/// 구분할 수 없다. 사진은 피사체를 가운데 두는 경향이 있고 배경 구조물은
/// 테두리에 붙는다는 사전 지식을 약한 saliency 신호로 쓴다.
const EDGE_OF_FRAME_WEIGHT: f64 = 0.25;

struct Candidate {
    index: usize,
    cell: u32,
    score: f64,
}

/// 공간 분산 선택: 길이·에지 강도·곡률을 합친 점수로 정렬한 뒤
/// 셀당 상한을 지키며 뽑고, 자리가 남으면 상한을 풀어 채운다.
pub fn select_distributed(
    polylines: &[Vec<Point>],
    magnitudes: &[f64],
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
    let strengths = normalized_strengths(polylines, magnitudes, width);
    let longest = lengths.iter().cloned().fold(1.0_f64, f64::max);

    let build = |min_length: f64| -> Vec<Candidate> {
        polylines
            .iter()
            .enumerate()
            .filter(|(i, _)| lengths[*i] >= min_length)
            .map(|(i, p)| Candidate {
                index: i,
                cell: compute_cell(p, width, height),
                score: compute_score(
                    lengths[i] / longest,
                    strengths[i],
                    curviness(p, lengths[i]),
                    centrality(p, width, height),
                ),
            })
            .collect()
    };

    // 전부 짧으면 필터를 포기해 빈 결과를 피한다.
    let mut candidates = build(min_length(width, height));
    if candidates.is_empty() {
        candidates = build(0.0);
    }

    candidates.sort_by(|a, b| {
        b.score
            .partial_cmp(&a.score)
            .unwrap_or(std::cmp::Ordering::Equal)
    });

    let mut per_cell: HashMap<u32, usize> = HashMap::new();
    let mut selected: Vec<usize> = Vec::new();

    // 1차: 셀당 상한을 지키며 점수순 선택
    for candidate in &candidates {
        if selected.len() >= max_count {
            return selected;
        }

        let count = per_cell.entry(candidate.cell).or_insert(0);
        if *count >= MAX_PER_CELL {
            continue;
        }

        *count += 1;
        selected.push(candidate.index);
    }

    // 2차: 자리가 남았으면 상한을 무시하고 점수순으로 채움
    for candidate in &candidates {
        if selected.len() >= max_count {
            return selected;
        }

        if selected.contains(&candidate.index) {
            continue;
        }

        selected.push(candidate.index);
    }

    selected
}

/// 약한 에지·직선·화면 가장자리에 감점을 준다.
/// 배경 구조물은 세 계수가 동시에 낮아 점수가 크게 떨어진다.
///
/// `relative_length`는 가장 긴 폴리라인을 1.0으로 정규화한 값이다.
/// 지수를 1보다 작게 두어 길이의 지배력을 눌렀다 — 짧아도 진하고
/// 구부러지고 가운데 있는 선(= 이목구비)이 이길 수 있어야 한다.
fn compute_score(relative_length: f64, strength: f64, curviness: f64, centrality: f64) -> f64 {
    relative_length.powf(LENGTH_EXPONENT)
        * (0.25 + 0.75 * strength)
        * (0.35 + 0.65 * curviness)
        * centrality
}

fn min_length(width: u32, height: u32) -> f64 {
    let dimension = width.max(height) as f64;
    (dimension * MIN_LENGTH_RATIO).max(MIN_LENGTH_FLOOR)
}

/// 1.0 = 화면 중앙, EDGE_OF_FRAME_WEIGHT = 테두리.
/// 중심에서 얼마나 벗어났는지를 가로·세로 중 더 큰 쪽으로 측정한다.
fn centrality(polyline: &[Point], width: u32, height: u32) -> f64 {
    if polyline.is_empty() {
        return EDGE_OF_FRAME_WEIGHT;
    }

    let n = polyline.len() as f64;
    let (sum_x, sum_y) = polyline
        .iter()
        .fold((0.0, 0.0), |(sx, sy), p| (sx + p.x, sy + p.y));

    let half_w = (width as f64 / 2.0).max(1.0);
    let half_h = (height as f64 / 2.0).max(1.0);
    let dx = ((sum_x / n) - half_w).abs() / half_w;
    let dy = ((sum_y / n) - half_h).abs() / half_h;
    let offset = dx.max(dy).clamp(0.0, 1.0);

    EDGE_OF_FRAME_WEIGHT + (1.0 - EDGE_OF_FRAME_WEIGHT) * (1.0 - offset)
}

/// 에지 강도를 전체 폴리라인 중 min..max 구간으로 정규화
fn normalized_strengths(polylines: &[Vec<Point>], magnitudes: &[f64], width: u32) -> Vec<f64> {
    let raw: Vec<f64> = polylines
        .iter()
        .map(|p| edge::average_magnitude(p, magnitudes, width))
        .collect();

    let min = raw.iter().cloned().fold(f64::MAX, f64::min);
    let max = raw.iter().cloned().fold(0.0_f64, f64::max);
    let range = max - min;

    if range < 1e-10 {
        return vec![1.0; raw.len()];
    }

    raw.iter().map(|&m| (m - min) / range).collect()
}

/// 0.0 = 완전한 직선, 1.0 = 충분히 구불구불하거나 닫힌 곡선
fn curviness(points: &[Point], length: f64) -> f64 {
    let (Some(first), Some(last)) = (points.first(), points.last()) else {
        return 0.0;
    };

    let span = first.distance_to(last);

    // 시작점과 끝점이 만나는 닫힌 곡선 — 얼굴·안경처럼 피사체일 확률이 높다
    if span < 1.0 {
        return 1.0;
    }

    let wiggle = length / span;
    ((wiggle - 1.0) / (WIGGLE_FULL - 1.0)).clamp(0.0, 1.0)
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
