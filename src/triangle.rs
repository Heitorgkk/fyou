use crate::{line::Line, point::Point};

pub struct Triangle {
    pub p1: Point,
    pub p2: Point,
    pub p3: Point,
}

impl Triangle {
    pub fn new(p1: Point, p2: Point, p3: Point) -> Triangle {
        Triangle {
            p1: p1,
            p2: p2,
            p3: p3,
        }
    }

    pub fn sides(&self) -> [Line; 3] {
        [
            Line::new(self.p1, self.p2),
            Line::new(self.p2, self.p3),
            Line::new(self.p3, self.p1),
        ]
    }

    pub fn translate(&mut self, dx: f32, dy: f32) {
        self.p1.translate(dx, dy);
        self.p2.translate(dx, dy);
        self.p3.translate(dx, dy);
    }
}
