use crypto::bn::{BigNum, Bn, LIMB_SIZE_BITS};

fn main() {
    // let a = Bn::zero_with_capacity(129);
    // let a = Bn::new_from_raw(vec![1, u64::MAX, u64::MAX >> 1]);

    // let b = Bn::new_from_raw(vec![1, u64::MAX]);
    
    // let mut rng = rand::rng();
    
    // println!("{a}");
    // println!("{b}");
    // println!("{}", &a + &b);
    // println!("{}", Bn::random(&mut rng, 256));
    
    let a = Bn::new_from_raw(vec![u64::MAX]);

    for (i, b) in a.bits_iter().enumerate() {
        println!("{i}: {b}");
    }
}
