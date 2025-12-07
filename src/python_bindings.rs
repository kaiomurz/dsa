use pyo3::prelude::*;

#[cfg(feature = "pyo3")]
use crate::algos::binary_search;

#[cfg(feature = "pyo3")]
use crate::ds::ds_py_bindings::bloom_filter::PyBloomFilter;

#[pymodule]
mod pyrads {
    #[pymodule_export]
    use super::algos;

    #[pymodule_export]
    use super::ds;
}

// *************************** algos ***************************

#[pymodule]
mod algos {
    #[pymodule_export]
    use super::py_binary_search;
}

#[pyfunction]
#[pyo3(name = "binary_search")]
fn py_binary_search(slc: Vec<i64>, val: i64) -> Option<usize> {
    binary_search(&slc, &val)
}

// **************************** ds ****************************

#[pymodule]
mod ds {
    #[pymodule_export]
    use super::PyBloomFilter;
}
