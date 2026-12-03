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
    /// An `.ovcd` file broke the container or kind rules (spec §4). `field` names the part of
    /// the file; the caller that knows the path adds it.
    #[error("{field}: {problem}")]
    Data {
        /// The field or part of the file, for example `"magic"` or `"FCON axis"`.
        field: &'static str,
        /// What is wrong with it.
        problem: DataProblem,
    },
}

/// What is wrong with a field of an `.ovcd` file.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum DataProblem {
    /// The bytes end before the field does.
    #[error("the file ends early")]
    Truncated,
    /// The magic or a four-letter kind is not one this reader knows.
    #[error("unknown value")]
    Unknown,
    /// A major version this reader does not accept.
    #[error("unsupported major version")]
    WrongVersion,
    /// A size or count disagrees with the bytes present or with another field.
    #[error("wrong size")]
    WrongSize,
    /// The SHA-256 trailer does not match the bytes before it.
    #[error("SHA-256 mismatch")]
    HashMismatch,
    /// A value outside the range the format allows.
    #[error("invalid value")]
    Invalid,
    /// The compressed payload could not be decoded.
    #[error("cannot decompress")]
    Decompress,
}

impl SimError {
    /// A `Data` error for `field`.
    #[must_use]
    pub const fn data(field: &'static str, problem: DataProblem) -> Self {
        Self::Data { field, problem }
    }
}
