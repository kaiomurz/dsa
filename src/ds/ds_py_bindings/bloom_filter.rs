use crate::ds::bloom_filter::BloomFilter;
use pyo3::prelude::*;
use pyo3::types::{PyBytes, PyModule};

/// A simple [bloom filter](https://www.baeldung.com/cs/bloom-filter) implementation exposing a Guava-like API described [here](https://www.baeldung.com/guava-bloom-filter).
/// equivalent of filter.create() with number of values held in filter, and probability of false positive.
#[pyclass(name = "BloomFilter")]
pub struct PyBloomFilter {
    inner: BloomFilter,
}

#[pymethods]
impl PyBloomFilter {
    #[new]
    fn new(capacity: usize, fp_prob: f64) -> PyResult<Self> {
        let bf = BloomFilter::new(capacity, fp_prob)
            .map_err(|e| pyo3::exceptions::PyValueError::new_err(e.to_string()))?;

        Ok(PyBloomFilter { inner: bf })
    }

    ///Accepts any serializable object and adds value to BloomFilter
    fn put(&mut self, py: Python<'_>, obj: &Bound<'_, PyAny>) -> PyResult<()> {
        let bytes = serialize_object(py, obj)?;
        self.inner.put(&bytes);
        Ok(())
    }
    ///Accepts any serializable object and returns bool for whether the BloomFilter might contain the data.
    fn might_contain(&mut self, py: Python<'_>, obj: &Bound<'_, PyAny>) -> PyResult<bool> {
        let bytes = serialize_object(py, obj)?;
        Ok(self.inner.might_contain(&bytes))
    }
}

fn serialize_object(py: Python<'_>, obj: &Bound<'_, PyAny>) -> PyResult<Vec<u8>> {
    let pickle = PyModule::import(py, "pickle")?;
    let dumps = pickle.getattr("dumps")?;
    let py_bytes: Bound<'_, PyBytes> = dumps.call1((obj,))?.extract()?;
    Ok(py_bytes.as_bytes().to_vec())
}
