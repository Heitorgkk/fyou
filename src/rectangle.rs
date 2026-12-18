use crate::{line::Line, point::Point};

pub struct Rectangle {
    pub p1: Point,
    pub p2: Point,
    pub p3: Point,
    pub p4: Point,
}

impl Rectangle {
    pub fn new(p1: Point, p2: Point, p3: Point, p4: Point) -> Rectangle {
        Rectangle {
            p1: p1,
            p2: p2,
            p3: p3,
            p4: p4,
        }
    }

    pub fn sides(&self) -> [Line; 4] {
        [
            Line::new(self.p1, self.p2),
            Line::new(self.p2, self.p3),
            Line::new(self.p3, self.p4),
            Line::new(self.p4, self.p1),
        ]
    }

    pub fn tranlate(&mut self, dx: f32, dy: f32) {
        self.p1.translate(dx, dy);
        self.p2.translate(dx, dy);
        self.p3.translate(dx, dy);
        self.p4.translate(dx, dy);
    }

    pub fn area(&self) -> f32 {
        self.p1.distance(&self.p2) * self.p2.distance(&self.p3)
    }
}
