use std::fmt::Display;

use crypto::{bn::BigNum, maths::{GroupElem, group_scalar_pow}};


#[derive(Clone, PartialEq)]
pub enum P {
    ONE,
    N(BigNum)
}

impl P {
    pub fn to_bn(&self) -> BigNum  {
        match self {
            P::ONE => BigNum::new(vec![1]),
            P::N(bn) => bn.clone(),
        }
    }
}

impl GroupElem for P {
    const ZERO: Self = P::ONE;

    fn op(&self, rhs: &Self) -> Self {
        match (self, rhs) {
            (P::ONE, P::ONE) => P::ONE,
            (P::ONE, b) => b.clone(),
            (a, P::ONE) => a.clone(),
            (P::N(a), P::N(b)) => P::N(a * b)
        }
    }
}

fn pow(base: &BigNum, p: u64) -> BigNum {
    let p = BigNum::new(vec![p]);
    let base = P::N(base.clone());
    group_scalar_pow(&p, &base).to_bn()
}

fn main() {
    // build 2**255 - 19
    let two = BigNum::new(vec![2]);
    let k = 255;

    let p = &pow(&two, k) - 19u64;
    println!("p: {}", p);
}