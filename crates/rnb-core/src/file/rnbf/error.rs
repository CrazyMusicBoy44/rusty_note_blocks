use thiserror::Error;
use zip::result::ZipError;

#[derive(Debug, Error)]
pub enum LoadError {
    #[error("These bytes are not a zip file (do not start with `PK\x03\x04`)")]
    NotZipFile,
}

#[derive(Debug, Error)]
pub enum SaveError {
    #[error("Error regarding the zipping of the file")]
    Zip(#[from] ZipError),
}
