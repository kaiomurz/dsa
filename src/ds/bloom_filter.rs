// A simple [bloom filter](https://www.baeldung.com/cs/bloom-filter) implementation exposing a Guava-like API described [here](https://www.baeldung.com/guava-bloom-filter).
// equivalent of filter.create() with number of values held in filter, and probability of false positive.
// filter.put()
// filter.might_contain()
// Aspirational - [custom funnels](https://gemini.google.com/app/c2a548d8e2137c87) for serialising different types.
// [Hashing in Rust](https://doc.rust-lang.org/std/hash/index.html)

use bincode::config;
use bitvec::prelude::*;
use serde::Serialize;
use simplehash::murmurhash3_128;

use std::f64::consts::LN_2;
pub struct BloomFilter {
    bit_array: BitVec<u8, Lsb0>,
    array_size: usize,
    hash_count: usize,
}

impl BloomFilter {
    pub fn new(capacity: usize, fp_prob: f64) -> Self {
        let array_size: usize = (-(capacity as f64) * fp_prob.ln() / (LN_2 * LN_2)).ceil() as usize;
        let bit_array: BitVec<u8, Lsb0> = bitvec::vec::BitVec::repeat(false, array_size);
        let hash_count = ((array_size as f64 / capacity as f64) * LN_2).ceil() as usize;
        println!(
            "creating new bloom filter with array size: {} and hash count {}",
            array_size, hash_count
        );
        BloomFilter {
            bit_array,
            array_size,
            hash_count,
        }
    }

    ///Accepts bytes and adds value to BloomFilter
    pub fn put<S: Serialize>(&mut self, s: &S) {
        let index_vals = self.get_index_vals(s);
        for index_val in index_vals {
            self.bit_array.set(index_val, true);
        }
    }

    ///Accepts bytes and returns bool for whether the BloomFilter might contain the data.
    pub fn might_contain<S: Serialize>(&self, s: &S) -> bool {
        let index_vals = self.get_index_vals(s);

        for index_val in index_vals {
            if !self.bit_array[index_val] {
                return false;
            }
        }
        true
    }

    fn get_index_vals<S: Serialize>(&self, s: &S) -> Vec<usize> {
        let mut index_vals = vec![0; self.hash_count];
        let config = config::standard();
        let serialized_s = bincode::serde::encode_to_vec(&s, config).unwrap();
        for k in 0..self.hash_count {
            let hash128 = murmurhash3_128(&serialized_s, k as u32) as usize;
            index_vals[k] = (hash128 % self.array_size) as usize
        }
        index_vals
    }
}

// TODO
// add tests
// change ceil to floor
// rewrite as canonical rust
//      https://chat.deepseek.com/a/chat/s/aae35f6a-e1ff-4a1f-9056-6506d8969dc5
//      https://grok.com/c/abea93f2-41d7-40b9-96c6-128741cbcfde
//      https://gemini.google.com/app/94b863190c193c4d
