#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Point {
    pub x: f64,
    pub y: f64,
}

impl Point {
    pub fn new(x: f64, y: f64) -> Self {
        Self { x, y }
    }

    pub fn distance_to(&self, other: &Point) -> f64 {
        let dx = self.x - other.x;
        let dy = self.y - other.y;
        (dx * dx + dy * dy).sqrt()
    }

    pub fn perpendicular_distance(&self, line_start: &Point, line_end: &Point) -> f64 {
        let dx = line_end.x - line_start.x;
        let dy = line_end.y - line_start.y;
        let line_len_sq = dx * dx + dy * dy;

        if line_len_sq < 1e-10 {
            return self.distance_to(line_start);
        }

        let t = ((self.x - line_start.x) * dx + (self.y - line_start.y) * dy) / line_len_sq;
        let t_clamped = t.clamp(0.0, 1.0);

        let proj_x = line_start.x + t_clamped * dx;
        let proj_y = line_start.y + t_clamped * dy;

        ((self.x - proj_x).powi(2) + (self.y - proj_y).powi(2)).sqrt()
    }
}
