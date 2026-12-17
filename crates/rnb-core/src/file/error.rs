use crate::{nbs::error::NbsLoadError, rnbf::error::RnbfLoadError};

#[derive(Debug, thiserror::Error)]
pub enum DecodeError {
    #[error("No format was found after probing file")]
    NoFormatFound,

    #[error("Error while decoding nbs file")]
    Nbs(#[from] NbsLoadError),

    #[error("Error while decoding rnbf file")]
    Rnbf(#[from] RnbfLoadError),
}

#[derive(Debug, thiserror::Error)]
pub enum IndexError {
    #[error("Trying to read that content would overflow usize")]
    Overflow,

    #[error("File is not long enough to read bytes at that index")]
    PastEndOfFile(usize),
}
