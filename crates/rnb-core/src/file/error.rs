use crate::{
    InstrumentIndex, NumberError,
    error::{PanError, PitchError, VolumeError},
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LoadErrorKind {
    Unsupported,
    InvalidData,
    UnexpectedEof,
    Number(NumberError),
    ShouldNotBePossible,
}

#[derive(Debug)]
pub struct LoadError {
    pub kind: LoadErrorKind,
    pub message: String,
}

impl LoadError {
    pub fn new(kind: LoadErrorKind, message: impl Into<String>) -> Self {
        Self {
            kind,
            message: message.into(),
        }
    }
}

impl std::fmt::Display for LoadError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:?}: {}", self.kind, self.message)
    }
}

impl std::error::Error for LoadError {}

pub type LoadResult<T> = Result<T, LoadError>;

#[derive(Debug, thiserror::Error)]
pub enum NbsLoadError {
    #[error("Error while loading header")]
    Header(#[from] NbsHeaderError),

    #[error("Error while loading notes")]
    Notes(#[from] NbsNoteSectionError),

    #[error("Error while loading layers")]
    Layers(#[from] NbsLayerSectionError),

    #[error("Error while loading custom instruments")]
    Instruments(#[from] NbsInstrumentSectionError),
}

#[derive(Debug, thiserror::Error)]
pub enum NbsHeaderError {
    #[error("Error while reading the initial bytes that should be zero")]
    InitialBytes(#[source] NbsNumberReadError),

    #[error("The file did not begin 0x0000 (if this is a classic nbs file, that is unsupported)")]
    DidNotBeginWithZero,

    #[error("Error while reading the nbs version number")]
    NbsVersion(#[source] NbsNumberReadError),

    #[error("The nbs version `{0}` is not supported, only versions 4-6 are")]
    UnsupportedNbsVersion(i8),

    #[error("Error while reading Vanilla Instrument Count")]
    VanillaInstrumentCount(#[source] NbsNumberReadError),

    #[error("Error while reading Song Length")]
    SongLength(#[source] NbsNumberReadError),

    #[error("Error while reading Layer Count")]
    LayerCount(#[source] NbsNumberReadError),

    #[error("Error while reading Name")]
    Name(#[source] NbsStringReadError),

    #[error("Error while reading Author")]
    Author(#[source] NbsStringReadError),

    #[error("Error while reading Original Author")]
    OriginalAuthor(#[source] NbsStringReadError),

    #[error("Error while reading Description")]
    Description(#[source] NbsStringReadError),

    #[error("Error while reading Raw Song Tempo")]
    RawSongTempo(#[source] NbsNumberReadError),

    #[error("Error while reading Auto Saving")]
    AutoSaving(#[source] NbsNumberReadError),

    #[error("Error while reading Auto Saving Interval")]
    AutoSavingInterval(#[source] NbsNumberReadError),

    #[error("Error while reading time signature")]
    TimeSignature(#[source] NbsNumberReadError),

    #[error("Error while reading minutes spent")]
    MinutesSpent(#[source] NbsNumberReadError),

    #[error("Error while reading left clicks")]
    LeftClicks(#[source] NbsNumberReadError),

    #[error("Error while reading right clicks")]
    RightClicks(#[source] NbsNumberReadError),

    #[error("Error while reading note blocks added")]
    NoteBlocksAdded(#[source] NbsNumberReadError),

    #[error("Error while reading note blocks removed")]
    NoteBlocksRemoved(#[source] NbsNumberReadError),

    #[error("Error while reading imported file name")]
    ImportedFileName(#[source] NbsStringReadError),

    #[error("Error while reading loop enabled")]
    LoopEnabled(#[source] NbsNumberReadError),

    #[error("Error while reading max loop count")]
    MaxLoopCount(#[source] NbsNumberReadError),

    #[error("Error while reading Loop start tick")]
    LoopStartTick(#[source] NbsNumberReadError),
}

#[derive(Debug, thiserror::Error)]
pub enum NbsNoteSectionError {
    #[error("Error with the tick delta")]
    TickDelta(#[source] NbsDeltaError),

    #[error("Error with the layer delta")]
    LayerDelta(#[source] NbsDeltaError),

    #[error("Error with note at tick {tick}, layer {layer}")]
    Note {
        source: NbsNoteReadError,
        tick: i32,
        layer: i16,
    },

    #[error(
        "This should be impossible, this must be a bug then, the {1} counter ended up negative (`{0}`)"
    )]
    NegativeLayerOrTick(i32, &'static str),
}

#[derive(Debug, thiserror::Error)]
pub enum NbsDeltaError {
    #[error("Error while reading the delta")]
    Read(#[from] NbsNumberReadError),

    #[error("Delta was negative")]
    Negative,

    #[error("Delta overflowed (nbs songs shouldn't go that big anyways)")]
    Overflow,
}

#[derive(Debug, thiserror::Error)]
pub enum NbsNoteReadError {
    #[error("Error while reading pitch")]
    Pitch(#[source] NbsNumberReadError),

    #[error("Error while reading key")]
    Key(#[source] NbsNumberReadError),

    #[error("Error while reading pan")]
    Pan(#[source] NbsNumberReadError),

    #[error("Error while reading velocity")]
    Velocity(#[source] NbsNumberReadError),

    #[error("Error while reading instrument")]
    Instrument(#[source] NbsNumberReadError),
}

#[derive(Debug, thiserror::Error)]
pub enum NbsInstrumentSectionError {
    #[error("Error while reading the number of custom instruments")]
    InstrumentCount(#[source] NbsNumberReadError),

    #[error("Error while reading instrument {index}")]
    CustomInstrumentError {
        source: NbsInstrumentError,
        index: u8,
    },
}

#[derive(Debug, thiserror::Error)]
pub enum NbsInstrumentError {
    #[error("Error while reading custom instrument name")]
    Name(#[source] NbsStringReadError),

    #[error("Error while reading custom instrument sound file")]
    SoundFile(#[source] NbsStringReadError),

    #[error("Error while reading custom instrument key")]
    Key(#[source] NbsNumberReadError),

    #[error("Error while reading should_press_piano_key")]
    ShouldPressPianoKey(#[source] NbsNumberReadError),

    #[error("Error while converting nbs key to rnb pitch")]
    Pitch(#[from] PitchError),
}

#[derive(Debug, thiserror::Error)]
pub enum NbsNoteError {
    #[error("Error while decoding pitch")]
    Pitch(#[from] PitchError),

    #[error("Error while decoding pan")]
    Pan(#[from] PanError),

    #[error("Error while decoding volume")]
    Volume(#[from] VolumeError),

    #[error("Error while looking up instrument `{0:?}` for pitch center")]
    InstrumentLookup(InstrumentIndex),
}

#[derive(Debug, thiserror::Error)]
#[error("Error while loading layer {index}")]
pub struct NbsLayerSectionError {
    pub source: NbsLayerError,
    pub index: u16,
}

#[derive(Debug, thiserror::Error)]
pub enum NbsLayerError {
    #[error("Error while reading layer name")]
    Name(#[from] NbsStringReadError),

    #[error("Error while reading layer lock")]
    Lock(#[from] NbsLayerLockError),

    #[error("Error while reading layer volume")]
    VolumeReading(#[source] NbsNumberReadError),

    #[error("Error while decoding layer volume")]
    Volume(#[from] VolumeError),

    #[error("Error while reading layer pan")]
    PanReading(#[source] NbsNumberReadError),

    #[error("Error while decoding layer pan")]
    Pan(#[from] PanError),
}

#[derive(Debug, thiserror::Error)]
pub enum NbsLayerLockError {
    #[error("Layer lock decoding errored")]
    Decoding(#[from] NbsNumberReadError),

    #[error("Layer lock was too low")]
    Low,

    #[error("Layer lock was too high")]
    High,
}

#[derive(Debug, thiserror::Error)]
pub enum NbsNumberReadError {
    #[error("Recieved invalid data while parsing bytes into {0}")]
    InvalidData(&'static str),

    #[error("Index error while reading NBS Number")]
    Index(#[from] IndexError),
}

#[derive(Debug, thiserror::Error)]
pub enum NbsStringReadError {
    #[error("NBS String had negative length ({0})")]
    NegativeLength(i32),

    #[error("The length prefix to the string was unreadable")]
    LengthNumber(#[source] NbsNumberReadError),

    #[error("Index error while reading NBS String")]
    Index(#[from] IndexError),
}

#[derive(Debug, thiserror::Error)]
pub enum IndexError {
    #[error("Trying to read that content would overflow usize")]
    Overflow,

    #[error("File is not long enough to read bytes at that index")]
    PastEndOfFile(usize),
}
