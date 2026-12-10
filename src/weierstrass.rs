use std::fmt::Display;

use crate::{bn::BigNum, elem::Elem, geometry::Point, groups::fp::FpGroup};

// y^2 = x^3 + ax + b
pub struct Weierstrass<'fp> {
    a: Elem<'fp, FpGroup>,
    b: Elem<'fp, FpGroup>,
    fp: &'fp FpGroup,
}

impl Weierstrass<'_> {
    pub fn new(fp: &FpGroup, a: impl Into<BigNum>, b: impl Into<BigNum>) -> Weierstrass<'_> {
        let a = Elem::new(a.into(), fp);
        let b = Elem::new(b.into(), fp);
        Weierstrass { a, b, fp }
    }

    pub fn contains(&self, p: Point) -> bool {
        let x = Elem::new(p.x().clone(), self.fp);
        let y = Elem::new(p.y().clone(), self.fp);
        let y2 = &y * &y;
        let x3 = &x * &x * &x;
        ((x3 + &self.a * x) + &self.b) == y2
    }
}

impl Display for Weierstrass<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        writeln!(f, "Weierstrass y^2 = x^3 + a.x + b")?;
        writeln!(f, "\ta: {}", self.a)?;
        writeln!(f, "\tb: {}", self.b)
    }
}
