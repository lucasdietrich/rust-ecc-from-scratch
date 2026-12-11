use crypto::{
    elem::Elem,
    groups::fp::FpGroup,
    maths::{Inv, Modular},
};

fn main() {
    let p = FpGroup::prime25519();
    println!("{}", p.modulus());

    let a = Elem::new(17.into(), &p);
    println!("a: {}", a);
    let b = Elem::new(2.into(), &p);
    println!("b: {}", b);

    let zero = Elem::new(0.into(), &p);

    println!("-b: {}", -b.clone());

    println!("b⁻¹: {}", b.inv());

    let c = a - &b;
    println!("c = a - b = {c}");

    let d = c + &b;
    println!("d = c + b = (a - b) + b = {d}");

    let e = d * &b;
    println!("e = d * b = {e}");

    println!("e / b = {}", e / &b);

    // panic
    // println!("0⁻¹: {}", zero.inv())
}
