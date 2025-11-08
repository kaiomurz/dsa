// A simple [bloom filter](https://www.baeldung.com/cs/bloom-filter) implementation exposing a Guava-like API described [here](https://www.baeldung.com/guava-bloom-filter).
// equivalent of filter.create() with number of values held in filter, and probability of false positive.
// filter.put()
// filter.might_contain()
// Aspirational - [custom funnels](https://gemini.google.com/app/c2a548d8e2137c87) for serialising different types.
// [Hashing in Rust](https://doc.rust-lang.org/std/hash/index.html)

use crate::utils::helpers::calculate_hash;
use std::hash::Hash;

pub struct BloomFilter {
    bit_array: Vec<bool>,
    array_size: usize,
}

impl BloomFilter {
    pub fn new(capacity: u8, fp_prob: f32) -> Self {
        let array_size = (-1 as f32 * capacity as f32 * fp_prob.ln()
            / ((2 as f32).ln().powf(2 as f32)))
        .ceil() as usize;
        let bit_array = vec![false; array_size];
        return BloomFilter {
            bit_array,
            array_size,
        };
    }
    pub fn put<T: Hash>(&mut self, t: &mut T) {
        let hash_value = calculate_hash(t);
        let index_val = (hash_value % self.array_size as u64) as usize;
        self.bit_array[index_val] = true;
    }
}
