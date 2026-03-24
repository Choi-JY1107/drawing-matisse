use crate::domain::point::Point;

pub fn catmull_rom_to_bezier_path(points: &[Point]) -> String {
    if points.len() < 2 {
        return String::new();
    }

    if points.len() == 2 {
        return format!(
            "M{:.1},{:.1}L{:.1},{:.1}",
            points[0].x, points[0].y, points[1].x, points[1].y
        );
    }

    let mut path = format!("M{:.1},{:.1}", points[0].x, points[0].y);

    for i in 0..points.len() - 1 {
        let (cp1, cp2) = compute_bezier_control_points(points, i);
        let end = &points[i + 1];
        path.push_str(&format!(
            "C{:.1},{:.1} {:.1},{:.1} {:.1},{:.1}",
            cp1.x, cp1.y, cp2.x, cp2.y, end.x, end.y
        ));
    }

    path
}

fn compute_bezier_control_points(points: &[Point], i: usize) -> (Point, Point) {
    let p0 = match i > 0 {
        true => &points[i - 1],
        false => &points[i],
    };
    let p1 = &points[i];
    let p2 = &points[i + 1];
    let p3 = match i + 2 < points.len() {
        true => &points[i + 2],
        false => &points[i + 1],
    };

    let cp1 = Point::new(p1.x + (p2.x - p0.x) / 6.0, p1.y + (p2.y - p0.y) / 6.0);

    let cp2 = Point::new(p2.x - (p3.x - p1.x) / 6.0, p2.y - (p3.y - p1.y) / 6.0);

    (cp1, cp2)
}
