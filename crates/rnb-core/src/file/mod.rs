mod error;
pub use error::LoadError;
pub use error::LoadErrorKind;
pub use error::LoadResult;

pub use nbs::error::NbsLoadError;

pub mod nbs;
pub mod rnbf;

mod probe;
pub use probe::FileFormat;
pub use probe::probe_bytes;
