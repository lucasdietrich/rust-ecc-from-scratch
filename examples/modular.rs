use crypto::{bn::Bn, modular::Residue};

fn main() {
    let p: Bn = 43.into();
    println!("{}", p);

    let a = Residue::new(&17.into(), &p);
    let b = Residue::new(&18.into(), &p);
    println!("{}", b.add_inv());

    let c = a - b;
    println!("{c}");
}