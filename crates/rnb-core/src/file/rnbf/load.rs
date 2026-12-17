use crate::{
    Song, rnbf::{ZIP_MAGIC, error::RnbfLoadError},
};

/// # Errors
/// returns descriptive errors if something went wrong
pub fn load_from_bytes(bytes: &[u8]) -> Result<Song, RnbfLoadError> {
    if !bytes.starts_with(ZIP_MAGIC) {
        return Err(RnbfLoadError::NotZipFile);
    }
    Ok(Song::default())
}
