use thiserror::Error;

#[derive(Debug, Error)]
pub enum LoadError {
    #[error("These bytes are not a zip file (do not start with `PK\x03\x04`)")]
    NotZipFile,
}

#[derive(Debug, Error)]
pub enum SaveError {

}
