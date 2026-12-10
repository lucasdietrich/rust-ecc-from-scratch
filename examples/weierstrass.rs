use crypto::{bn::BigNum, geometry::Point, groups::fp::FpGroup, weierstrass::Weierstrass};

fn main() {
    let fp = FpGroup::prime25519();
    let w = Weierstrass::new(&fp, 2.into(), 2.into());
    let p: BigNum = 17.into();

    let n = 1000;
    for i in 0..n {
        for j in 0..n {
            let p = Point(i.into(), j.into());
            if w.contains(p) {
                println!("({}, {}) in {}", i, j, w);
            }
        }
    }
}
