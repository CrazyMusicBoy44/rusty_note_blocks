use crate::{
    Song,
    file::error::{DecodeError, EncodeError},
    nbs,
    rnbf::{self, MIMETYPE_FULL, ZIP_MAGIC},
};

#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub enum FileFormat {
    Rnbf,
    Nbs,
    Midi,
}

const MIDI_MAGIC: &[u8] = b"MThd";

#[must_use]
pub fn probe_bytes(bytes: &[u8]) -> Option<FileFormat> {
    if bytes.starts_with(ZIP_MAGIC)
        && let Some(mime_slice) = bytes.get(30..)
        && mime_slice.starts_with(MIMETYPE_FULL)
    {
        Some(FileFormat::Rnbf)
    } else if bytes.starts_with(MIDI_MAGIC) {
        Some(FileFormat::Midi)
    } else if bytes.starts_with(&[0x00, 0x00])
        && bytes.get(2).is_some_and(|byte| (4..=6).contains(byte))
    {
        Some(FileFormat::Nbs)
    } else {
        None
    }
}

/// Probes the bytes to determine the format, then runs the appropriate decoder
///
/// # Errors
/// Returns [`DecodeError::NoFormatFound`] if the prober didn't recognize the file, and propagates
/// errors from the decoders
pub fn decode_bytes(bytes: &[u8]) -> Result<Song, DecodeError> {
    match probe_bytes(bytes).ok_or(DecodeError::NoFormatFound)? {
        FileFormat::Rnbf => Ok(rnbf::load_from_bytes(bytes)?),
        FileFormat::Nbs => Ok(nbs::load_from_bytes(bytes)?),
        FileFormat::Midi => todo!(),
    }
}

/// Saves the [`Song`] into a `Vec<u8>` of the given format if it succeeds
///
/// # Errors
/// It returns an error if the chosen encoder returns an error
pub fn save_to_bytes(song: &Song, format: FileFormat) -> Result<Vec<u8>, EncodeError> {
    match format {
        FileFormat::Rnbf => Ok(rnbf::save_to_bytes(song)?),
        FileFormat::Nbs => todo!(),
        FileFormat::Midi => todo!(),
    }
}
