//! Money as integer cents, and how to split it without losing one.
#![deny(
    clippy::arithmetic_side_effects,
    clippy::disallowed_types,
    clippy::float_arithmetic,
    clippy::indexing_slicing,
    clippy::integer_division_remainder_used
)]

#[cfg(test)]
mod tests {
    #[test]
    fn broken_on_purpose() {
        assert_eq!(1,   2);
    }
}
