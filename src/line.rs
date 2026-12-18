use crate::point::Point;

pub struct Line {
    pub a: Point,
    pub b: Point,
}

impl Line {
    pub fn new(a: Point, b: Point) -> Line {
        Line { a: a, b: b }
    }

    pub fn length(&self) -> f32 {
        self.a.distance(&self.b)
    }

    pub fn translate(&mut self, dx: f32, dy: f32) {
        self.a.translate(dx, dy);
        self.b.translate(dx, dy);
    }
}
