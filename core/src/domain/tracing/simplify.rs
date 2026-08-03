use crate::domain::point::Point;

/// `epsilon`의 기준 해상도. UI가 넘기는 값은 이 크기에서의 값으로 보고
/// 실제 작업 이미지 크기에 비례해 줄인다.
///
/// 고정 epsilon은 크롭된 작은 영역에서 치명적이었다. 3.0은 800px 사진에서
/// 잔떨림만 걷어내지만, 300px 영역의 30px짜리 입·눈썹에서는 곡률을 통째로
/// 펴서 직선 조각으로 만들었다 — 얼굴이 부스러기처럼 보이던 이유다.
const EPSILON_REFERENCE_DIMENSION: f64 = 800.0;
const MIN_EPSILON: f64 = 0.5;

/// 슬라이더 값을 작업 이미지 크기에 비례한 epsilon으로 바꾼다.
pub fn scaled_epsilon(base: f64, width: u32, height: u32) -> f64 {
    let dimension = width.max(height) as f64;
    (base * dimension / EPSILON_REFERENCE_DIMENSION).max(MIN_EPSILON)
}

pub fn rdp_simplify(points: &[Point], epsilon: f64) -> Vec<Point> {
    if points.len() < 3 {
        return points.to_vec();
    }

    let (max_dist, max_idx) = find_farthest_point(points);

    if max_dist <= epsilon {
        return vec![points[0], *points.last().unwrap()];
    }

    let mut left = rdp_simplify(&points[..=max_idx], epsilon);
    let right = rdp_simplify(&points[max_idx..], epsilon);

    left.pop();
    left.extend(right);
    left
}

fn find_farthest_point(points: &[Point]) -> (f64, usize) {
    let first = &points[0];
    let last = points.last().unwrap();

    let mut max_dist = 0.0;
    let mut max_idx = 0;

    for (i, point) in points.iter().enumerate().skip(1).take(points.len() - 2) {
        let dist = point.perpendicular_distance(first, last);
        if dist > max_dist {
            max_dist = dist;
            max_idx = i;
        }
    }

    (max_dist, max_idx)
}
