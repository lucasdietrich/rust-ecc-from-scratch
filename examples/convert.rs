use std::str::FromStr;

use crypto::bn::Bn;

fn main() {
    let bn = Bn::from_str("0x8AF88").expect("failed to parse");

    println!("{:#?}", bn);
    println!("{bn}");

    println!("2: {}", bn.to_base(2, true).unwrap());
    println!("2: {}", bn.to_base(2, false).unwrap());
    println!("8: {}", bn.to_base(8, true).unwrap());
    println!("8: {}", bn.to_base(8, false).unwrap());
    println!("10: {}", bn.to_base(10, true).unwrap());
    println!("10: {}", bn.to_base(10, false).unwrap());
    println!("16: {}", bn.to_base(16, true).unwrap());
    println!("16: {}", bn.to_base(16, false).unwrap());
}
