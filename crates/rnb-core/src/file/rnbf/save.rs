use crate::Song;
use std::io::Cursor;
use zip::{ZipWriter, result::ZipError};

///
/// # Errors
/// returns a zip error if anything in the process does
pub fn save_to_bytes(_song: &Song) -> Result<Vec<u8>, ZipError> {
    let writer = ZipWriter::new(Cursor::new(Vec::new()));
    writer.finish().map(Cursor::into_inner)
}
