use pyo3::prelude::*;

#[cfg(feature = "pyo3")]
use crate::ds::py_bindings::*;

// #[cfg(feature = "pyo3")]
// use crate::algos::py_bindings as algo_bindings;

#[pymodule]
fn pyrads(py: Python, m: &Bound<PyModule>) -> PyResult<()> {
    let ds_module = PyModule::new(py, "ds")?;
    ds_module.add_class::<PyBloomFilter>()?;
    m.add_submodule(&ds_module)?;

    //TODO add code for algos

    Ok(())
}
