use crate::{
    bits::BitsIterator,
    maths::{Field, Group, Inv, Monoid, Ring, Scalar, Semigroup},
};
use std::{
    fmt::Display,
    ops::{Add, Div, Mul, Neg, Sub},
};

#[derive(Debug, Clone)]
pub struct Elem<'g, G: Semigroup> {
    number: G::Elem,
    group: &'g G,
}

// implement AsRef<BigNum> if G type is Elem
impl<'g, G: Semigroup> AsRef<G::Elem> for Elem<'g, G> {
    fn as_ref(&self) -> &G::Elem {
        &self.number
    }
}

impl<'g, G: Semigroup> Elem<'g, G> {
    pub fn new<T: Into<G::Elem>>(number: T, group: &'g G) -> Elem<'g, G> {
        Elem {
            number: number.into(),
            group,
        }
    }

    pub fn group(&self) -> &'g G {
        self.group
    }

    pub fn inner(&self) -> &G::Elem {
        &self.number
    }
}

impl<'g, G: Monoid> Elem<'g, G> {
    pub fn is_zero(&self) -> bool {
        self.number == self.group.identity()
    }
}

impl<'a, G: Group, T: AsRef<G::Elem>> Add<T> for &Elem<'a, G> {
    type Output = Elem<'a, G>;

    fn add(self, rhs: T) -> Self::Output {
        let sum = self.group.op(&self.number, rhs.as_ref());
        Elem::new(sum, self.group)
    }
}

impl<'a, G: Group, T: AsRef<G::Elem>> Sub<T> for &Elem<'a, G> {
    type Output = Elem<'a, G>;

    fn sub(self, rhs: T) -> Self::Output {
        let inv_rhs = self.group.inverse(rhs.as_ref());
        let sub = self.group.op(&self.number, &inv_rhs);
        Elem::new(sub, self.group)
    }
}

impl<'g, G: Group> Neg for &Elem<'g, G> {
    type Output = Elem<'g, G>;

    fn neg(self) -> Elem<'g, G> {
        let inv = self.group.inverse(&self.number);
        Elem::new(inv, self.group)
    }
}

impl<'a, R: Ring, T: AsRef<R::Elem>> Mul<T> for &Elem<'a, R> {
    type Output = Elem<'a, R>;

    fn mul(self, rhs: T) -> Self::Output {
        let product = self.group.multiplicative().op(&self.number, rhs.as_ref());
        Elem::new(product, self.group)
    }
}

impl<'a, F: Field, T: AsRef<F::Elem>> Div<T> for &Elem<'a, F> {
    type Output = Elem<'a, F>;

    fn div(self, rhs: T) -> Self::Output {
        let inv_rhs = self.group.inv(rhs.as_ref()).expect("division by zero");
        let quotient = self.group.multiplicative().op(&self.number, &inv_rhs);
        Elem::new(quotient, self.group)
    }
}

impl<'a, F: Field> Inv for Elem<'a, F> {
    type Output = Elem<'a, F>;

    fn inv(&self) -> Self::Output {
        let inv = self.group.inv(&self.number).expect("division by zero");
        Elem::new(inv, self.group)
    }
}

impl<G: Semigroup> Display for Elem<'_, G>
where
    G: Display,
    G::Elem: Display,
{
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} [{}]", &self.number, self.group)
    }
}

impl<'a, G: Semigroup> PartialEq for Elem<'a, G> {
    fn eq(&self, other: &Self) -> bool {
        self.number.eq(&other.number)
    }
}

impl<'a, G: Semigroup> Eq for Elem<'a, G> {}

// & additions, sub, ....

impl<'a, G: Group, T: AsRef<G::Elem>> Add<T> for Elem<'a, G> {
    type Output = Elem<'a, G>;

    fn add(self, rhs: T) -> Self::Output {
        &self + rhs
    }
}

impl<'a, G: Group, T: AsRef<G::Elem>> Sub<T> for Elem<'a, G> {
    type Output = Elem<'a, G>;

    fn sub(self, rhs: T) -> Self::Output {
        &self - rhs
    }
}

impl<'g, G: Group> Neg for Elem<'g, G> {
    type Output = Elem<'g, G>;

    fn neg(self) -> Elem<'g, G> {
        -&self
    }
}

impl<'a, R: Ring, T: AsRef<R::Elem>> Mul<T> for Elem<'a, R> {
    type Output = Elem<'a, R>;

    fn mul(self, rhs: T) -> Self::Output {
        &self * rhs
    }
}

impl<'a, F: Field, T: AsRef<F::Elem>> Div<T> for Elem<'a, F> {
    type Output = Elem<'a, F>;

    fn div(self, rhs: T) -> Self::Output {
        &self / rhs
    }
}

impl<'a, G: Semigroup> Scalar for Elem<'a, G>
where
    G::Elem: Scalar,
{
    fn iter_bits_msb(&self) -> impl BitsIterator {
        self.number.iter_bits_msb()
    }
}

#[cfg(test)]
#[path = "modular_tests.rs"]
mod tests;
