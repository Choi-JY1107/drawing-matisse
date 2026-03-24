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
