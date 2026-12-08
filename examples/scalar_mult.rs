use crypto::{
    bits::BitsIterator,
    maths::{GroupElem, Scalar, group_scalar_pow1},
};

pub struct S(u64);

impl Scalar for S {
    fn iter_bits_msb(&self) -> impl BitsIterator {
        let n = self.0;
        (0..64).rev().map(move |i| (n >> i & 1) != 0)
    }
}

const MOD: u64 = 17;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct E(u64);

impl E {
    pub fn new(v: u64) -> E {
        E(v % MOD)
    }
}

impl GroupElem for E {
    const ZERO: Self = E(0);

    fn op(&self, rhs: &Self) -> Self {
        E((self.0 + rhs.0) % MOD)
    }
}

fn main() {
    let k = S(3);
    let p = E::new(7);

    let mult = group_scalar_pow1(&k, &p);
    println!("k * p = {} * {} = {} [mod {}]", k.0, p.0, mult.0, MOD);
}
