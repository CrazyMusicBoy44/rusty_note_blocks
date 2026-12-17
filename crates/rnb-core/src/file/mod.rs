mod error;

pub mod nbs;
pub mod rnbf;

mod probe;
pub use probe::FileFormat;
pub use probe::decode_bytes;
pub use probe::save_to_bytes;
pub use probe::probe_bytes;
