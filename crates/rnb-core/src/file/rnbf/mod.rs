mod save;
pub use save::save_to_bytes;

mod load;
pub use load::load_from_bytes;

mod error;
pub use error::RnbfLoadError;

pub const ZIP_MAGIC: &[u8] = b"PK\x03\x04";
pub const MIMETYPE_FULL: &[u8] = b"mimetypeapplication/vnd.crazymusicboy44.rnbf+zip";
pub const MIMETYPE: &[u8] = MIMETYPE_FULL.split_at(8).1;
