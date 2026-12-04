# pyrads

A personal practice library of classic **data structures and algorithms**, written in Rust and exposed to Python as the `pyrads` extension module via [PyO3](https://pyo3.rs/) and [maturin](https://www.maturin.rs/).

The goal is to implement each structure/algorithm from scratch, keep the Rust API idiomatic, and make it usable from Python with the same semantics.

## Contents

| Module | Item | Status | Notes |
| --- | --- | --- | --- |
| `algos` | `binary_search` | Implemented | Iterative search on a sorted slice of `i64` |
| `ds` | `BloomFilter` | Implemented | Configurable capacity and false-positive rate |
| `ds` | `SinglyLinkedList` | Planned | Design notes only |
| `utils` | `calculate_hash` | Implemented | Rust-only helper |

## Requirements

- Rust (edition 2024 toolchain)
- Python **3.12** (the project currently pins `>=3.12, <3.13`)
- [maturin](https://www.maturin.rs/) for building the Python extension

## Building and installing the Python package

The recommended setup uses [uv](https://docs.astral.sh/uv/) for the virtual environment:

```bash
uv venv --python 3.12
source .venv/bin/activate
uv pip install maturin

# Build the extension in place and install it into the active environment
maturin develop
```

For an optimized build, use `maturin develop --release`. To produce a wheel for distribution instead, run `maturin build --release` and install the resulting `.whl` from `target/wheels/`.

## Python usage

### Binary search

```python
from pyrads import algos

values = [1, 2, 3, 4, 5, 6]

print(algos.binary_search(values, 5))  # 4 (zero-based index)
print(algos.binary_search(values, 7))  # None (not found)
```

The input list **must already be sorted**; the function does not sort it for you.

### Bloom filter

```python
from pyrads import ds

bf = ds.BloomFilter(capacity=10_000, fp_prob=0.001)

bf.put("hello")
print(bf.might_contain("hello"))    # True
print(bf.might_contain("goodbye"))  # False (most likely)
```

- `capacity` is the expected number of items (must be a positive integer below `1_000_000`).
- `fp_prob` is the target false-positive probability (must be between `0` and `1`).
- `put` / `might_contain` accept **any picklable Python object** (strings, numbers, tuples, custom classes, etc.). Objects are pickled before hashing.
- `might_contain` can return `True` for items that were never added (a false positive); it never returns `False` for an item that was added.

### Quick smoke test

A small end-to-end example lives in [`sb.py`](sb.py):

```bash
python sb.py
```

## Rust usage

The crate is a normal Rust library (`rlib`) as well as a Python extension (`cdylib`). Add it as a path dependency or work inside the repository:

```rust
use pyrads::algos::binary_search;
use pyrads::ds::bloom_filter::BloomFilter;

fn main() {
    let values = [1, 3, 5, 7, 9];
    assert_eq!(binary_search(&values, &5), Some(2));
    assert_eq!(binary_search(&values, &4), None);

    let mut bf = BloomFilter::new(1_000, 0.001).unwrap();
    bf.put(&"hello");
    assert!(bf.might_contain(&"hello"));
}
```

`put` and `might_contain` are generic over `serde::Serialize`, so any serializable value works. The Python bindings are gated behind the `pyo3` feature, which is enabled by default; build with `--no-default-features` if you only need the pure Rust API.

Run the Rust demo and tests with:

```bash
cargo run
cargo test
```

## Project layout

```
src/
├── algos/                 # Algorithms
│   ├── binary_search.rs
│   └── mod.rs
├── ds/                    # Data structures
│   ├── bloom_filter.rs
│   ├── singly_linked_list.rs   # planned
│   ├── ds_py_bindings/    # Python wrappers for data structures
│   └── mod.rs
├── utils/                 # Shared helpers
├── python_bindings.rs     # Root `pyrads` Python module
├── lib.rs
└── main.rs                # Rust demo binary
```

## Roadmap

- Generalize `binary_search` to any `Ord` type and add tests/benchmarks.
- Accept comparable Python objects in the Python binding.
- Implement `SinglyLinkedList` (`new`, `insert`, `remove`, `reverse`, traversal).
- Expand docstrings and surface signatures in the Python module.
- Add property-based and performance tests (proptest/criterion are already dev-dependencies).

## License

Licensed under either of [MIT](https://opensource.org/licenses/MIT) or [Apache-2.0](https://www.apache.org/licenses/LICENSE-2.0), at your option.
