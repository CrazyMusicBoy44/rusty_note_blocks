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

    #[error("Error while loading custom instruments")]
    Instruments(#[from] NbsInstrumentSectionError)
}

#[derive(Debug, thiserror::Error)]
pub enum NbsHeaderError {
    #[error("Error while reading Name")]
    Name(#[source] NbsStringReadError),
}

#[derive(Debug, thiserror::Error)]
pub enum NbsInstrumentSectionError {

}

#[derive(Debug, thiserror::Error)]
pub enum NbsNumberReadError {
    #[error("Recieved invalid data while parsing bytes into {0}")]
    InvalidData(&'static str),

    #[error("Index error while reading NBS Number")]
    Index(#[from] IndexError),
}

#[derive(Debug, thiserror::Error)]
pub enum NbsStringReadError {
    #[error("NBS String had negative length ({0})")]
    NegativeLength(i32),

    #[error("The length prefix to the string was unreadable")]
    LengthNumber(#[source] NbsNumberReadError),

    #[error("Index error while reading NBS String")]
    Index(#[from] IndexError),
}

#[derive(Debug, thiserror::Error)]
pub enum IndexError {
    #[error("Trying to read that content would overflow usize")]
    Overflow,

    #[error("File is not long enough to read bytes at that index")]
    PastEndOfFile(usize),
}
