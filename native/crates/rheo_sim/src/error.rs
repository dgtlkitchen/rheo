//! `SimError`: the error enum of `rheo_sim` (RQ-19). The crate returns it and never panics.

/// Everything that can go wrong in the deterministic core.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum SimError {
    /// A division or remainder by zero.
    #[error("division by zero")]
    DivisionByZero,
    /// A result left the range of its type. The payload names the operation.
    #[error("overflow in {0}")]
    Overflow(&'static str),
    /// An input lay outside the range its function states. The payload names the input.
    #[error("{0} is out of range")]
    OutOfRange(&'static str),
    /// An id that no table holds.
    #[error("unknown id")]
    UnknownId,
    /// An id that breaks the `snake_case` rule for stable ids.
    #[error("id is not snake_case")]
    InvalidId,
}
