pub enum FileFormat {
    Rnbf,
    Nbs,
    Midi,
}

const ZIP_MAGIC: &[u8] = b"PK\x03\x04";

#[must_use]
pub fn probe_bytes(bytes: &[u8]) -> Option<FileFormat> {
    if bytes.starts_with(ZIP_MAGIC) {
        return Some(FileFormat::Rnbf)
    }
    None
}
