use crate::{
    Song,
    rnbf::{RnbfLoadError, ZIP_MAGIC},
};

#[must_use]
pub fn load_from_bytes(bytes: &[u8]) -> Result<Song, RnbfLoadError> {
    if !bytes.starts_with(ZIP_MAGIC) {
        return Err(RnbfLoadError::NotZipFile);
    }
    Ok(Song::default())
}
