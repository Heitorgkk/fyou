mod circle;
mod line;
mod point;
mod rectangle;
mod triangle;

use crate::circle::Circle;
use point::Point;

fn main() {
    let ponto = Point::new(0.0, 0.0);

    let circulo = Circle::new(ponto, 1.0);
}
