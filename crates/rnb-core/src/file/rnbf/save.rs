use crate::{Song, rnbf::error::SaveError};
use std::io::Cursor;
use zip::ZipWriter;

///
/// # Errors
/// returns a zip error if anything in the process does
pub fn save_to_bytes(_song: &Song) -> Result<Vec<u8>, SaveError> {
    let writer = ZipWriter::new(Cursor::new(Vec::new()));
    writer.finish().map(Cursor::into_inner).map_err(SaveError::Zip)
}
