use thiserror::Error;
use zip::result::ZipError;

#[derive(Debug, Error)]
pub enum LoadError {
    #[error("These bytes are not a zip file (do not start with `PK\x03\x04`)")]
    NotZipFile,
}

#[derive(Debug, Error)]
pub enum SaveError {
    #[error("Error while making the mimetype field")]
    MimetypeInit(#[source] ZipError),

    #[error("Error while writing the mimetype field")]
    MimetypeWrite(#[source] std::io::Error),

    #[error("Error while finalizing the file")]
    Finalize(#[source] ZipError),
}
