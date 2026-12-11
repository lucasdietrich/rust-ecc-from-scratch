use std::fmt::Display;

use crate::{
    bn::BigNum,
    elem::Elem,
    geometry::{GroupPoint, Point},
    groups::fp::FpGroup,
};

// y^2 = x^3 + ax + b
pub struct Weierstrass<'fp> {
    a: Elem<'fp, FpGroup>,
    b: Elem<'fp, FpGroup>,
    // fp: &'fp FpGroup,
}

impl Weierstrass<'_> {
    pub fn new<T: Into<BigNum>>(fp: &FpGroup, a: T, b: T) -> Weierstrass<'_> {
        let a = Elem::new(a.into(), fp);
        let b = Elem::new(b.into(), fp);
        Weierstrass {
            a,
            b, /*, fp */
        }
    }

    pub fn contains<'fp, T: AsRef<GroupPoint<'fp, FpGroup>>>(&self, p: T) -> bool {
        let p = p.as_ref();
        let x = p.x().clone();
        let y = p.y().clone();
        let y2 = &y * &y;
        let x3 = &x * &x * &x;
        x3 + &self.a * x + &self.b == y2
    }

    pub fn a(&self) -> &Elem<'_, FpGroup> {
        &self.a
    }

    pub fn b(&self) -> &Elem<'_, FpGroup> {
        &self.b
    }
}

impl Display for Weierstrass<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        writeln!(f, "Weierstrass y^2 = x^3 + a.x + b")?;
        writeln!(f, "\ta: {}", self.a)?;
        writeln!(f, "\tb: {}", self.b)
    }
}
