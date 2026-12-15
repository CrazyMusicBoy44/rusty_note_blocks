use crate::NumberError;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LoadErrorKind {
    Unsupported,
    InvalidData,
    UnexpectedEof,
    Number(NumberError),
    ShouldNotBePossible,
}

#[derive(Debug)]
pub struct LoadError {
    pub kind: LoadErrorKind,
    pub message: String,
}

impl LoadError {
    pub fn new(kind: LoadErrorKind, message: impl Into<String>) -> Self {
        Self {
            kind,
            message: message.into(),
        }
    }
}

impl std::fmt::Display for LoadError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:?}: {}", self.kind, self.message)
    }
}

impl std::error::Error for LoadError {}

pub type LoadResult<T> = Result<T, LoadError>;

#[derive(Debug, thiserror::Error)]
pub enum NbsLoadError {
    #[error("Error while loading header")]
    Header(#[from] NbsHeaderError),
}

#[derive(Debug, thiserror::Error)]
pub enum NbsHeaderError {
    #[error("Error while reading Name")]
    Name(#[source] NbsStringReadError),
}

#[derive(Debug, thiserror::Error)]
pub enum NbsNumberReadError {
    #[error("Recieved invalid data while parsing bytes into {0}")]
    InvalidData(&'static str),

    #[error("Unexpected End of File ({0}) while reading NBS Number")]
    UnexpectedEof(usize),
}

#[derive(Debug, thiserror::Error)]
pub enum NbsStringReadError {
    #[error("NBS String had negative length ({0})")]
    NegativeLength(i32),

    #[error("The length prefix to the string was unreadable")]
    LengthNumber(#[source] NbsNumberReadError),

    #[error("Unexpected End of File ({0}) while reading NBS String")]
    UnexpectedEof(usize),
}
