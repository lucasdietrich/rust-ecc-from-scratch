use crypto::{
    bits::BitsIterator,
    bn::Bn,
    maths::{Group, Monoid, Scalar, Semigroup, group_scalar_pow},
};

pub struct S(u64);

impl Scalar for S {
    fn iter_bits_msb(&self) -> impl BitsIterator {
        let n = self.0;
        (0..64).rev().map(move |i| (n >> i & 1) != 0)
    }
}

#[derive(Clone)]
pub struct MyGroup {
    modulo: u64,
}

impl Default for MyGroup {
    fn default() -> Self {
        MyGroup { modulo: 17 }
    }
}

impl Semigroup for MyGroup {
    type Elem = u64;

    fn op(&self, lhs: &Self::Elem, rhs: &Self::Elem) -> Self::Elem {
        (*lhs + *rhs) % self.modulo
    }
}

impl Monoid for MyGroup {
    fn identity(&self) -> Self::Elem {
        0
    }
}

fn main() {
    let group = MyGroup::default();

    let k = S(3);
    let p = 7u64;

    let mult = group_scalar_pow(&group, &k, p);
    println!("k * p = {} * {} = {} [mod {}]", k.0, p, mult, group.modulo);
}
