use std::io::{self, Write};

use pyrads::algos::binary_search::binary_search;
use pyrads::ds::bloom_filter::BloomFilter;

fn main() {
    let mut bf = BloomFilter::new(1000, 0.001).unwrap();
    let val = "hello".to_string();
    bf.put(&val);
    let mc = bf.might_contain(&val);
    println!("bf might contain 'hello': {mc}")
    // println!("enter value to search");
    // io::stdout().flush().unwrap();
    // let mut input = String::new();
    // io::stdin()
    //     .read_line(&mut input)
    //     .expect("failed to read input");

    // let test_vec = vec![1, 2, 3, 4, 6];
    // let val: i64 = input.trim().parse().expect("enter a valid integer");
    // let search_result = binary_search(&test_vec, &val);
    // match search_result {
    //     Some(int) => println!("{val} is in position {int}"),
    //     None => println!("array does not contain {val}"),
    // }
}
