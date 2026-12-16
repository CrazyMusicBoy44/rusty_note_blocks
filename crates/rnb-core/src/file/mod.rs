mod error;

pub use nbs::error::NbsLoadError;

pub mod nbs;
pub mod rnbf;

mod probe;
pub use probe::FileFormat;
pub use probe::probe_bytes;
pub use probe::decode_bytes;
