//! How two numbers are aligned (JavaScript `unions/half-mode`).

/// How `compact_numbers` aligns two numbers of different lengths.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum HalfMode {
    /// Adds zeroes at the left of the shorter number (integers).
    Between,
    /// Adds zeroes at the right of the shorter number (fractions).
    Diverge,
}
