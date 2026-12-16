mod save;
pub use save::save_to_bytes;

const MIMETYPE_FULL: &[u8] = b"mimetypeapplication/vnd.crazymusicboy44.rnbf+zip";
const MIMETYPE: &[u8] = MIMETYPE_FULL.split_at(8).1;
