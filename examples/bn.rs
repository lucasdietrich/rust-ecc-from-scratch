use crypto::bn::{BigNum, Bn, LIMB_SIZE_BITS};

fn main() {
    let a = Bn::new_from_raw(vec![4294967296]);
    let b = Bn::new_from_raw(vec![4294967296]);
    let c = Bn::new_from_raw(vec![1, u64::MAX, u64::MAX >> 1]);
    let d = Bn::new_from_raw(vec![1, u64::MAX, u64::MAX >> 1]);
    let e = Bn::new_from_raw(vec![1, u64::MAX, u64::MAX >> 1]);

    println!("{a}");
    println!("{b}");
    println!("{}", &a * &b);
}
