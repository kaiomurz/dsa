use crate::ds::bloom_filter::BloomFilter;
use pyo3::prelude::*;
use serde::Serialize;

#[pyclass(name = "BloomFilter")]
pub struct PyBloomFilter {
    inner: BloomFilter,
}

#[pymethods]
impl PyBloomFilter {
    #[new]
    fn new(capacity: usize, fp_prob: f64) -> PyResult<Self> {
        Ok(PyBloomFilter {
            inner: BloomFilter::new(capacity, fp_prob),
        })
    }
    fn put(&mut self, s: String) -> PyResult<()> {
        self.inner.put(&s);
        Ok(())
    }
    fn might_contain(&mut self, s: String) -> PyResult<bool> {
        Ok(self.inner.might_contain(&s))
    }
    // fn __repr__(&self) -> String {
    //     format!("BloomFilter(len={})", self.bit_array.len())
    // }
}
