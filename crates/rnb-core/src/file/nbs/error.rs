use thiserror::Error;

use crate::{
    InstrumentIndex,
    error::{PanError, PitchError, VolumeError},
    file::error::IndexError,
};

#[derive(Debug, Error)]
pub enum LoadError {
    #[error("Error while loading header")]
    Header(#[from] HeaderError),

    #[error("Error while loading notes")]
    Notes(#[from] NoteSectionError),

    #[error("Error while loading layers")]
    Layers(#[from] LayerSectionError),

    #[error("Error while loading custom instruments")]
    Instruments(#[from] InstrumentSectionError),
}

#[derive(Debug, Error)]
pub enum HeaderError {
    #[error("Error while reading the initial bytes that should be zero")]
    InitialBytes(#[source] NumberReadError),

    #[error("The file did not begin 0x0000 (if this is a classic nbs file, that is unsupported)")]
    DidNotBeginWithZero,

    #[error("Error while reading the nbs version number")]
    NbsVersion(#[source] NumberReadError),

    #[error("The nbs version `{0}` is not supported, only versions 4-6 are")]
    UnsupportedNbsVersion(i8),

    #[error("Error while reading Vanilla Instrument Count")]
    VanillaInstrumentCount(#[source] NumberReadError),

    #[error("Error while reading Song Length")]
    SongLength(#[source] NumberReadError),

    #[error("Error while reading Layer Count")]
    LayerCount(#[source] NumberReadError),

    #[error("Error while reading Name")]
    Name(#[source] StringReadError),

    #[error("Error while reading Author")]
    Author(#[source] StringReadError),

    #[error("Error while reading Original Author")]
    OriginalAuthor(#[source] StringReadError),

    #[error("Error while reading Description")]
    Description(#[source] StringReadError),

    #[error("Error while reading Raw Song Tempo")]
    RawSongTempo(#[source] NumberReadError),

    #[error("Error while reading Auto Saving")]
    AutoSaving(#[source] NumberReadError),

    #[error("Error while reading Auto Saving Interval")]
    AutoSavingInterval(#[source] NumberReadError),

    #[error("Error while reading time signature")]
    TimeSignature(#[source] NumberReadError),

    #[error("Error while reading minutes spent")]
    MinutesSpent(#[source] NumberReadError),

    #[error("Error while reading left clicks")]
    LeftClicks(#[source] NumberReadError),

    #[error("Error while reading right clicks")]
    RightClicks(#[source] NumberReadError),

    #[error("Error while reading note blocks added")]
    NoteBlocksAdded(#[source] NumberReadError),

    #[error("Error while reading note blocks removed")]
    NoteBlocksRemoved(#[source] NumberReadError),

    #[error("Error while reading imported file name")]
    ImportedFileName(#[source] StringReadError),

    #[error("Error while reading loop enabled")]
    LoopEnabled(#[source] NumberReadError),

    #[error("Error while reading max loop count")]
    MaxLoopCount(#[source] NumberReadError),

    #[error("Error while reading Loop start tick")]
    LoopStartTick(#[source] NumberReadError),
}

#[derive(Debug, Error)]
pub enum NoteSectionError {
    #[error("Error with the tick delta")]
    TickDelta(#[source] DeltaError),

    #[error("Error with the layer delta")]
    LayerDelta(#[source] DeltaError),

    #[error("Error with note at tick {tick}, layer {layer}")]
    Note {
        source: NoteReadError,
        tick: i32,
        layer: i16,
    },

    #[error(
        "This should be impossible, this must be a bug then, the {1} counter ended up negative (`{0}`)"
    )]
    NegativeLayerOrTick(i32, &'static str),
}

#[derive(Debug, Error)]
pub enum DeltaError {
    #[error("Error while reading the delta")]
    Read(#[from] NumberReadError),

    #[error("Delta was negative")]
    Negative,

    #[error("Delta overflowed (nbs songs shouldn't go that big anyways)")]
    Overflow,
}

#[derive(Debug, Error)]
pub enum NoteReadError {
    #[error("Error while reading pitch")]
    Pitch(#[source] NumberReadError),

    #[error("Error while reading key")]
    Key(#[source] NumberReadError),

    #[error("Error while reading pan")]
    Pan(#[source] NumberReadError),

    #[error("Error while reading velocity")]
    Velocity(#[source] NumberReadError),

    #[error("Error while reading instrument")]
    Instrument(#[source] NumberReadError),
}

#[derive(Debug, Error)]
pub enum InstrumentSectionError {
    #[error("Error while reading the number of custom instruments")]
    InstrumentCount(#[source] NumberReadError),

    #[error("Error while reading instrument {index}")]
    CustomInstrumentError {
        source: InstrumentError,
        index: u8,
    },
}

#[derive(Debug, Error)]
pub enum InstrumentError {
    #[error("Error while reading custom instrument name")]
    Name(#[source] StringReadError),

    #[error("Error while reading custom instrument sound file")]
    SoundFile(#[source] StringReadError),

    #[error("Error while reading custom instrument key")]
    Key(#[source] NumberReadError),

    #[error("Error while reading should_press_piano_key")]
    ShouldPressPianoKey(#[source] NumberReadError),

    #[error("Error while converting nbs key to rnb pitch")]
    Pitch(#[from] PitchError),
}

#[derive(Debug, Error)]
pub enum NoteError {
    #[error("Error while decoding pitch")]
    Pitch(#[from] PitchError),

    #[error("Error while decoding pan")]
    Pan(#[from] PanError),

    #[error("Error while decoding volume")]
    Volume(#[from] VolumeError),

    #[error("Error while looking up instrument `{0:?}` for pitch center")]
    InstrumentLookup(InstrumentIndex),
}

#[derive(Debug, Error)]
#[error("Error while loading layer {index}")]
pub struct LayerSectionError {
    pub source: LayerError,
    pub index: u16,
}

#[derive(Debug, Error)]
pub enum LayerError {
    #[error("Error while reading layer name")]
    Name(#[from] StringReadError),

    #[error("Error while reading layer lock")]
    Lock(#[from] LayerLockError),

    #[error("Error while reading layer volume")]
    VolumeReading(#[source] NumberReadError),

    #[error("Error while decoding layer volume")]
    Volume(#[from] VolumeError),

    #[error("Error while reading layer pan")]
    PanReading(#[source] NumberReadError),

    #[error("Error while decoding layer pan")]
    Pan(#[from] PanError),
}

#[derive(Debug, Error)]
pub enum LayerLockError {
    #[error("Layer lock decoding errored")]
    Decoding(#[from] NumberReadError),

    #[error("Layer lock was too low")]
    Low,

    #[error("Layer lock was too high")]
    High,
}

#[derive(Debug, Error)]
pub enum NumberReadError {
    #[error("Received invalid data while parsing bytes into {0}")]
    InvalidData(&'static str),

    #[error("Index error while reading NBS Number")]
    Index(#[from] IndexError),
}

#[derive(Debug, Error)]
pub enum StringReadError {
    #[error("NBS String had negative length ({0})")]
    NegativeLength(i32),

    #[error("The length prefix to the string was unreadable")]
    LengthNumber(#[source] NumberReadError),

    #[error("Index error while reading NBS String")]
    Index(#[from] IndexError),
}
