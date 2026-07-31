//! 끊긴 가지를 하나의 스트로크로 잇는다.
//!
//! 가지 단위 추적은 분기점마다 선을 끊는다. 안경테 하나가 코받침·눈썹과
//! 만나는 지점에서 네다섯 조각이 되고, 에지 맵의 미세한 끊김이 조각을 더 늘린다.
//! 조각마다 짧아서 길이 점수도 낮고, 그려놓으면 얼굴이 아니라 부스러기로 보인다.
//!
//! 사람이 선을 그을 때는 분기점에서 멈추지 않고 곡률이 이어지는 쪽으로 계속 간다.
//! 끝점이 가깝고 진행 방향이 맞는 조각을 이어붙여 그 감각을 흉내낸다.

use crate::domain::point::Point;

/// 접선을 재는 데 쓰는 끝단 점 개수. 1~2점만 보면 픽셀 계단 때문에
/// 방향이 45도씩 튀어 각도 판정이 무의미해진다.
const TANGENT_SAMPLE: usize = 4;

/// 이어붙일 수 있는 최대 꺾임 — cos 0.6 ≈ 53도.
/// 이보다 크게 꺾이면 같은 스트로크의 연장이 아니라 다른 선이다.
const MIN_CONTINUATION_COS: f64 = 0.6;

/// 끝점이 `max_gap` 이내이고 방향이 이어지는 폴리라인들을 연결한다.
pub fn join_strokes(polylines: &[Vec<Point>], max_gap: f64) -> Vec<Vec<Point>> {
    let mut used = vec![false; polylines.len()];
    let mut strokes: Vec<Vec<Point>> = Vec::new();

    for start in 0..polylines.len() {
        if used[start] {
            continue;
        }

        used[start] = true;
        let mut stroke = polylines[start].clone();

        // 꼬리를 늘린 뒤 뒤집어 머리도 늘린다. 양쪽 다 막히면 끝난다.
        loop {
            let grew_tail = extend_tail(&mut stroke, polylines, &mut used, max_gap);
            stroke.reverse();
            let grew_head = extend_tail(&mut stroke, polylines, &mut used, max_gap);
            stroke.reverse();

            if !grew_tail && !grew_head {
                break;
            }
        }

        strokes.push(stroke);
    }

    strokes
}

/// 후보 하나를 꼬리에 붙인다. 붙였으면 true.
fn extend_tail(
    stroke: &mut Vec<Point>,
    polylines: &[Vec<Point>],
    used: &mut [bool],
    max_gap: f64,
) -> bool {
    let Some(&tail) = stroke.last() else {
        return false;
    };
    let heading = tail_direction(stroke);

    let mut best: Option<(usize, bool, f64)> = None;

    for (index, candidate) in polylines.iter().enumerate() {
        if used[index] || candidate.len() < 2 {
            continue;
        }

        for reversed in [false, true] {
            let Some(cost) = join_cost(tail, heading, candidate, reversed, max_gap) else {
                continue;
            };

            let better = match best {
                Some((_, _, best_cost)) => cost < best_cost,
                None => true,
            };

            if better {
                best = Some((index, reversed, cost));
            }
        }
    }

    let Some((index, reversed, _)) = best else {
        return false;
    };

    used[index] = true;
    append(stroke, &polylines[index], reversed);
    true
}

/// 이음새 비용. 붙일 수 없으면 None.
/// 간격이 좁고 덜 꺾일수록 작다.
fn join_cost(
    tail: Point,
    heading: (f64, f64),
    candidate: &[Point],
    reversed: bool,
    max_gap: f64,
) -> Option<f64> {
    let entry_point = match reversed {
        true => *candidate.last()?,
        false => *candidate.first()?,
    };

    let gap = tail.distance_to(&entry_point);
    if gap > max_gap {
        return None;
    }

    let entry = entry_direction(candidate, reversed);
    let alignment = heading.0 * entry.0 + heading.1 * entry.1;

    if alignment < MIN_CONTINUATION_COS {
        return None;
    }

    Some(gap - alignment * max_gap)
}

fn append(stroke: &mut Vec<Point>, piece: &[Point], reversed: bool) {
    let mut points: Vec<Point> = piece.to_vec();
    if reversed {
        points.reverse();
    }

    // 분기점에서 끊긴 조각은 시작점이 꼬리와 사실상 같은 픽셀이다
    let coincident = stroke
        .last()
        .map(|tail| tail.distance_to(&points[0]) < 1.5)
        .unwrap_or(false);

    let skip = match coincident {
        true => 1,
        false => 0,
    };

    stroke.extend_from_slice(&points[skip..]);
}

/// 끝점을 향하는 단위 벡터 (= 스트로크의 진행 방향)
fn tail_direction(points: &[Point]) -> (f64, f64) {
    let last = points[points.len() - 1];
    let step = TANGENT_SAMPLE.min(points.len() - 1);
    let back = points[points.len() - 1 - step];
    normalize(last.x - back.x, last.y - back.y)
}

/// 후보에 들어설 때의 진행 방향
fn entry_direction(points: &[Point], reversed: bool) -> (f64, f64) {
    match reversed {
        true => {
            let (dx, dy) = tail_direction(points);
            (-dx, -dy)
        }
        false => {
            let first = points[0];
            let step = TANGENT_SAMPLE.min(points.len() - 1);
            let forward = points[step];
            normalize(forward.x - first.x, forward.y - first.y)
        }
    }
}

fn normalize(dx: f64, dy: f64) -> (f64, f64) {
    let length = (dx * dx + dy * dy).sqrt();

    if length < 1e-10 {
        return (0.0, 0.0);
    }

    (dx / length, dy / length)
}
