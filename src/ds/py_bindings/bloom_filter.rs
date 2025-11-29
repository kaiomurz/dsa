use crate::ds::bloom_filter::BloomFilter;
use pyo3::prelude::*;
use pyo3::types::{PyBytes, PyModule};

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

    fn put(&mut self, py: Python<'_>, obj: &Bound<'_, PyAny>) -> PyResult<()> {
        let bytes = serialize_object(py, obj)?;
        self.inner.put(&bytes);
        Ok(())
    }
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
