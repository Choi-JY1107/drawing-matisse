use crate::domain::point::Point;

const ITERATIONS: usize = 2;

/// Chaikin's corner cutting: 꼭짓점을 반복적으로 깎아 부드러운 곡선 생성
pub fn chaikin_smooth(points: &[Point]) -> Vec<Point> {
    if points.len() < 3 {
        return points.to_vec();
    }

    let mut current = points.to_vec();

    for _ in 0..ITERATIONS {
        let mut smoothed = Vec::with_capacity(current.len() * 2);
        smoothed.push(current[0]);

        for i in 0..current.len() - 1 {
            let p0 = &current[i];
            let p1 = &current[i + 1];

            smoothed.push(Point::new(
                p0.x * 0.75 + p1.x * 0.25,
                p0.y * 0.75 + p1.y * 0.25,
            ));
            smoothed.push(Point::new(
                p0.x * 0.25 + p1.x * 0.75,
                p0.y * 0.25 + p1.y * 0.75,
            ));
        }

        smoothed.push(*current.last().unwrap());
        current = smoothed;
    }

    current
}
