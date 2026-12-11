use crypto::{bn::BigNum, geometry::{GroupPoint}, groups::fp::FpGroup, weierstrass::Weierstrass};

fn main() {
    let fp = FpGroup::prime25519();
    let w = Weierstrass::new(&fp, 2, 2);
    let p: BigNum = 17.into();

    let n = 1000u64;
    for i in 0..n {
        for j in 0..n {
            let p = GroupPoint::new(&fp, i, j);
            if w.contains(p) {
                println!("({}, {}) in {}", i, j, w);
            }
        }
    }
}
