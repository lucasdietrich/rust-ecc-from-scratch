use crypto::{bn::BigNum, groups::cyclic::CyclicGroup, modular::Elem};

fn main() {
    let g = CyclicGroup::new(20.into());
    let a = Elem::new(BigNum::zero(), &g);

    for i in 0u64..30 {
        let b: BigNum = i.into();
        println!("a + {}: {}", i, a.clone() + &b);
    }
}