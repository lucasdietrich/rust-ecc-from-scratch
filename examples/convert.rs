use std::str::FromStr;

use crypto::bn::Bn;

fn main() {
    let bn = Bn::from_str("0xFFFF").expect("failed to parse");

    println!("{:#?}", bn);
    println!("{bn}");
}
