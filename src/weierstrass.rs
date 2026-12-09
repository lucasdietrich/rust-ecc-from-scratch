use std::fmt::Display;

use crate::{bn::BigNum, geometry::Point};

// y^2 = x^3 + ax + b
pub struct Weierstrass {
    a: BigNum,
    b: BigNum,
}

impl Weierstrass {
    pub fn new(a: BigNum, b: BigNum) -> Weierstrass {
        Weierstrass { a, b }
    }

    pub fn contains(&self, p: Point) -> bool {
        let y2 = p.y() * p.y();
        let x3 = &(p.x() * p.x()) * p.x();
        &(&(&x3 + &(&self.a * p.x())) + &self.b) == &y2
    }
}

impl Display for Weierstrass {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Weierstrass y^2 = x^3 + a.x + b")?;
        write!(f, "\ta: {}", self.a)?;
        write!(f, "\tb: {}", self.b)
    }
}