use crypto::{bn::BigNum, maths::{Group, Semigroup}, zp};


fn main() {
    let group = zp::ZpGroup::prime25519();
    println!("prime (2²⁵⁵ - 19): {}", group.prime);

    let a = BigNum::from(7);

    let inv_a = group.inverse(&a);

    println!("a  : {}", a);
    println!("a⁻1: {}", inv_a);

    let one = group.op(&a, &inv_a);
    println!("a * a⁻1: {}", one);
}