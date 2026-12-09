use crate::{bn::BigNum, groups::fp::FpGroup};

use super::Elem;

fn fp17() -> FpGroup {
    FpGroup { prime: 17.into() }
}

fn elem(n: u64, p: &FpGroup) -> Elem<'_, FpGroup> {
    Elem::new(n.into(), p)
}

#[test]
fn fp_add_sub_mul() {
    let p = fp17();

    assert_eq!((elem(12, &p) + elem(9, &p)).number, BigNum::from(4));
    assert_eq!((elem(3, &p) * elem(9, &p)).number, BigNum::from(10));
    assert_eq!((elem(5, &p) - elem(5, &p)).number, BigNum::zero());
}

#[test]
fn fp_div_is_inverse_of_mul() {
    let p = fp17();

    for a in 0..17 {
        for b in 1..17 {
            let q = (elem(a, &p) * elem(b, &p)) / elem(b, &p);
            assert_eq!(q.number, BigNum::from(a), "({a} * {b}) / {b}");
        }
    }
}

#[test]
#[should_panic(expected = "division by zero")]
fn fp_div_by_zero_panics() {
    let p = fp17();
    let _ = elem(3, &p) / elem(0, &p);
}
