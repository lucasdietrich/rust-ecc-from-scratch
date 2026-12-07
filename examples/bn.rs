use crypto::bn::Bn;

fn main() {
    let a = Bn::zero(129);
    let a = Bn::new_from_raw(vec![1, u64::MAX, u64::MAX >> 1]);
    
    let a = Bn::new_from_raw(vec![0, 1]);
    let b = Bn::new_from_raw(vec![1, u64::MAX]);
    println!("{a}");
    println!("{b}");
    println!("{}", &a + &b);
}
