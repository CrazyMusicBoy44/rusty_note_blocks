mod error;
mod file;
mod grid;
mod instrument;
mod note;
mod song;
pub(crate) mod vanilla_instrument;

pub use instrument::Instrument;
pub use instrument::Instruments;
pub use instrument::RawImage;
pub use instrument::RawSound;

pub use file::LoadError;
pub use file::LoadErrorKind;
pub use file::LoadResult;
pub use file::NbsLoadError;
pub use file::FileFormat;
pub use file::probe_bytes;
pub use file::nbs;
pub use file::rnbf;

pub use note::InstrumentIndex;
pub use note::Note;
pub use note::NumberError;
pub use note::Pan;
pub use note::Pitch;
pub use note::PitchOffset;
pub use note::ToUsize;
pub use note::Volume;

pub use song::Song;
pub use song::SongMetadata;
pub use song::Tempo;

pub use grid::GridPoint;
pub use grid::GridRect;
pub use grid::LayerData;
pub use grid::NoteGrid;
pub use grid::TickNotes;

pub use vanilla_instrument::NUM_VANILLA_INSTRUMENTS;

pub use error::RnbError;
