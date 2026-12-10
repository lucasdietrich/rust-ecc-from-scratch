use crate::bn::BigNum;

#[test]
fn big_prime() {
    // build 2**255 - 19
    let one = BigNum::one();
    let two = &one + one.clone();
    println!("2: {}", two);
    let p = BigNum::zero();
}
