//! Parsing for trusted rows compiled into the executable. Never use for user input.
/// Enforce exact width without allocating a temporary vector for every row.
#[track_caller]
pub fn fixed<T, const N: usize>(mut fields: impl Iterator<Item = T>) -> [T; N] {
    let row = std::array::from_fn(|_| fields.next().expect("missing curriculum field"));
    assert!(fields.next().is_none(), "unexpected curriculum field");
    row
}
