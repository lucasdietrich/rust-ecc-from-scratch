use std::fmt::Display;

use crate::{
    curves::EcParam,
    elem::Elem,
    geometry::{GroupPoint, Point},
    groups::fp::FpGroup,
    maths::{Group, Monoid, Semigroup},
};

pub struct EcGroup<'p> {
    param: &'p EcParam,
}

impl<'p> EcGroup<'p> {
    pub fn new(param: &'p EcParam) -> EcGroup<'p> {
        EcGroup { param }
    }

    pub fn generator(&self) -> Elem<'_, EcGroup<'_>> {
        Elem::new(self.param.generator(), self)
    }

    // Point at infinity
    pub fn infinity(&self) -> GroupPoint<'p, FpGroup> {
        self.identity()
    }
}

impl<'p> Semigroup for EcGroup<'p> {
    type Elem = GroupPoint<'p, FpGroup>;

    // cases:
    //  p + Id = p
    //  Id + q = q
    //  p + p => lambda = (3x² + a) / (2y)
    //  p + q => lambda = (y2 - y1) / (x2 - x1)
    fn op(&self, p: &Self::Elem, q: &Self::Elem) -> Self::Elem {
        let inf = &self.infinity();
        if q == inf {
            p.clone()
        } else if p == inf {
            q.clone()
        } else {
            let (x1, y1) = (p.x(), p.y());
            let (x2, y2) = (q.x(), q.y());

            // P + (-P) = O: vertical line, meets the curve "at infinity".
            // Also covers doubling a point with y = 0 (2-torsion), where 2y = 0.
            if x1 == x2 && (y1 + y2) == *inf.y() {
                return inf.clone();
            }

            let lambda = if p == q {
                let xsquared = x1 * x1;
                let threexsquared = &xsquared + &xsquared + xsquared;
                let twoy = y1 + y1;
                let weierstrass = self.param.weierstrass();
                (threexsquared + weierstrass.a()) / twoy
            } else {
                (y2 - y1) / (x2 - x1)
            };
            let lambda_squared = &lambda * &lambda;

            let x = lambda_squared - x1 - x2;
            let y = lambda * (&x - x1) + y1;
            let pdotq = (x, -y).into();
            pdotq
        }
    }
}

// point at infinity (zero) is represented as (0, 0)
impl<'p> Monoid for EcGroup<'p> {
    fn identity(&self) -> Self::Elem {
        GroupPoint::new(self.param.fpgroup(), 0, 0)
    }
}

impl<'p> Group for EcGroup<'p> {
    fn inverse(&self, _a: &Self::Elem) -> Self::Elem {
        // uncomputable complexity, EcGroup is indeed a Group but finding an element inverse requires solving DLP
        panic!("uncomputable complexity");
    }
}

impl<'g> Display for GroupPoint<'g, FpGroup> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "(x: {} y: {})", self.x(), self.y())
    }
}
