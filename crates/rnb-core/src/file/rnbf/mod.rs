mod save;
pub use save::save_to_bytes;

pub const MIMETYPE_FULL: &[u8] = b"mimetypeapplication/vnd.crazymusicboy44.rnbf+zip";
pub const MIMETYPE: &[u8] = MIMETYPE_FULL.split_at(8).1;
