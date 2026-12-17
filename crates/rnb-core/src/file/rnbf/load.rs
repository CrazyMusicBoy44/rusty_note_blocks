use crate::{
    Song,
    rnbf::{ZIP_MAGIC, error::LoadError},
};

/// # Errors
/// returns descriptive errors if something went wrong
pub fn load_from_bytes(bytes: &[u8]) -> Result<Song, LoadError> {
    if !bytes.starts_with(ZIP_MAGIC) {
        return Err(LoadError::NotZipFile);
    }
    Ok(Song::default())
}
