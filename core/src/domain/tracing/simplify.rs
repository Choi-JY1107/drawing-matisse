use crate::domain::point::Point;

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

pub fn filter_by_curvature(points: &[Point], max_angle_change: f64) -> Vec<Point> {
    if points.len() < 5 {
        return points.to_vec();
    }

    let mut result = vec![points[0]];
    let mut i = 1;

    while i < points.len() - 1 {
        let prev = result.last().unwrap();
        let curr = &points[i];
        let next = &points[i + 1];

        let angle = compute_angle_change(prev, curr, next);

        if angle.abs() < max_angle_change {
            result.push(*curr);
        }

        i += 1;
    }

    result.push(*points.last().unwrap());
    result
}

fn compute_angle_change(p1: &Point, p2: &Point, p3: &Point) -> f64 {
    let v1x = p2.x - p1.x;
    let v1y = p2.y - p1.y;
    let v2x = p3.x - p2.x;
    let v2y = p3.y - p2.y;

    let len1 = (v1x * v1x + v1y * v1y).sqrt();
    let len2 = (v2x * v2x + v2y * v2y).sqrt();

    if len1 < 1e-10 || len2 < 1e-10 {
        return 0.0;
    }

    let dot = v1x * v2x + v1y * v2y;
    let cos_angle = (dot / (len1 * len2)).clamp(-1.0, 1.0);
    cos_angle.acos()
}
