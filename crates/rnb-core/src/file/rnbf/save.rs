use crate::{
    Song,
    rnbf::{MIMETYPE, error::SaveError},
};
use std::io::{Cursor, Write};
use zip::{CompressionMethod, ZipWriter, write::SimpleFileOptions};

///
/// # Errors
/// returns a zip error if anything in the process does
pub fn save_to_bytes(_song: &Song) -> Result<Vec<u8>, SaveError> {
    let mut writer = ZipWriter::new(Cursor::new(Vec::new()));
    let mimetype_options =
        SimpleFileOptions::default().compression_method(CompressionMethod::Stored);
    writer
        .start_file("mimetype", mimetype_options)
        .map_err(SaveError::MimetypeInit)?;
    writer
        .write_all(MIMETYPE)
        .map_err(SaveError::MimetypeWrite)?;
    writer
        .finish()
        .map(Cursor::into_inner)
        .map_err(SaveError::Finalize)
}
