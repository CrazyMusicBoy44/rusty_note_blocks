pub enum FileFormat {
    Rnbf,
    Nbs,
    Midi,
}

const ZIP_MAGIC: &[u8] = b"PK\x03\x04";

fn probe_bytes(bytes: &[u8]) -> Option<FileFormat> {
    
}
