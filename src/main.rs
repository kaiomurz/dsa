use dsa::utils::helpers::calculate_hash;
use std::hash::{DefaultHasher, Hash, Hasher};

fn main() {
    let mut s = DefaultHasher::new();
    let int_hash = 1.hash(&mut s);
    println!("{:?}", s.finish());
}
