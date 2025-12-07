/// Binary search on a sorted slice.
///
/// * `slc` — a sorted slice of values implementing `Ord`
/// * `val` — the value to search for
///
/// Returns `Some(index)` if found, or `None` if not present.
///
/// # Examples
///
/// ```
/// use pyrads::algos::binary_search;
/// let slc = [1, 3, 5, 7, 9];
/// assert_eq!(binary_search(&slc, &5), Some(2));
/// assert_eq!(binary_search(&slc, &4), None);
/// ```
// pub fn binary_search<O: Ord>(slc: &[O], val: &O) -> Option<usize> {
pub fn binary_search(slc: &[i64], val: &i64) -> Option<usize> {
    if slc.len() == 0 {
        return None;
    }
    let mut begin_ind = 0;
    let mut end_ind = slc.len();

    while begin_ind < end_ind {
        let mid_point = begin_ind + (end_ind - begin_ind) / 2;

        match slc[mid_point].cmp(&val) {
            std::cmp::Ordering::Equal => return Some(mid_point),
            std::cmp::Ordering::Less => begin_ind = mid_point + 1,
            std::cmp::Ordering::Greater => end_ind = mid_point,
        }
    }

    None
}
