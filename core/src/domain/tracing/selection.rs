use crate::domain::point::Point;

pub fn select_top_polylines(polylines: &[Vec<Point>], max_count: usize) -> Vec<&Vec<Point>> {
    let mut scored: Vec<(f64, &Vec<Point>)> = polylines
        .iter()
        .map(|p| (compute_polyline_length(p), p))
        .collect();

    scored.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(std::cmp::Ordering::Equal));

    scored.into_iter().take(max_count).map(|(_, p)| p).collect()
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
