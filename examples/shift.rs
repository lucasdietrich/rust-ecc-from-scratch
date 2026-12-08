use crypto::bn::BigNum;

fn main() {
    let mut a = BigNum::new_from_raw(vec![0xFF00FF00, 0x5]);
    let zero = BigNum::zero();
    println!("{}", zero == a.clone() >> a.bits());

    for _i in 0..=10 {
        a = a << 1;
        println!("{}", a);
    }

    for i in 0..=a.bits() {
        a = a >> 1;
        println!("{} is zero: {}", a, a == zero);
    }

    let b = BigNum::new_from_raw(vec![0xFF00FF00, 0x4]);

    println!("{}", a > b)
}