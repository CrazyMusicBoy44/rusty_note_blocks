use crate::{nbs, rnbf};

#[derive(Debug, thiserror::Error)]
pub enum DecodeError {
    #[error("No format was found after probing file")]
    NoFormatFound,

    #[error("Error while decoding nbs file")]
    Nbs(#[from] nbs::error::LoadError),

    #[error("Error while decoding rnbf file")]
    Rnbf(#[from] rnbf::error::LoadError),
}

#[derive(Debug, thiserror::Error)]
pub enum EncodeError {
    #[error("Error while saving rnbf file")]
    Rnbf(#[from] rnbf::error::SaveError),
}

#[derive(Debug, thiserror::Error)]
pub enum IndexError {
    #[error("Trying to read that content would overflow usize")]
    Overflow,

    #[error("File is not long enough to read bytes at that index")]
    PastEndOfFile(usize),
}
