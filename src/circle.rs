use crate::point::Point;

pub struct Circle {
    pub center: Point,
    pub radius: f32,
}

impl Circle {
    pub fn new(center: Point, radius: f32) -> Circle {
        Circle {
            center: center,
            radius: radius,
        }
    }

    pub fn translate(&mut self, dx: f32, dy: f32) {
        self.center.translate(dx, dy);
    }

    pub fn grow(&mut self, dr: f32) {
        self.radius += dr;
    }
}
