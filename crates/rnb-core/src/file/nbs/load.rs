use crate::{
    Instrument, Instruments, LayerData, NoteGrid, Pan, Pitch, RawImage, RawSound, Song,
    SongMetadata, Tempo, Volume,
    error::PitchError,
    file::{
        error::IndexError,
        nbs::error::{
            DeltaError, HeaderError, InstrumentError, InstrumentSectionError,
            LayerError, LayerLockError, LayerSectionError, NoteReadError,
            NoteSectionError, NumberReadError, StringReadError,
        },
    },
    nbs::{NBSNote, error::LoadError},
};

/// Parses a nbs file from a byte array
///
/// # Errors
///
/// This function will return a [`LoadError`] if the contents end early or are malformed
/// Uses a [`LoadErrorKind::Unsupported`] if the version is below 4 or above 6
pub fn load_from_bytes(bytes: &[u8]) -> Result<Song, LoadError> {
    let mut index = 0;

    let (metadata, song_length, vanilla_instrument_count, layer_count) =
        parse_header(bytes, &mut index)?;

    let note_grid = parse_notes(bytes, &mut index, song_length)?;

    let layer_data = parse_layers(bytes, &mut index, layer_count)?;

    let instruments = parse_instruments(bytes, &mut index)?;

    let notes = NoteGrid::from_nbs(
        note_grid,
        layer_data,
        &instruments,
        vanilla_instrument_count,
    );

    Ok(Song {
        metadata,
        notes,
        instruments,
    })
}

fn parse_header(
    bytes: &[u8],
    index: &mut usize,
) -> Result<(SongMetadata, u16, u8, u16), HeaderError> {
    if nbs_number::<i16>(bytes, index).map_err(HeaderError::InitialBytes)? != 0 {
        return Err(HeaderError::DidNotBeginWithZero);
    }

    let nbs_version = nbs_number::<i8>(bytes, index).map_err(HeaderError::NbsVersion)?;
    if !(4..=6).contains(&nbs_version) {
        return Err(HeaderError::UnsupportedNbsVersion(nbs_version));
    }
    let vanilla_instrument_count: u8 =
        nbs_number(bytes, index).map_err(HeaderError::VanillaInstrumentCount)?;
    let song_length: u16 = nbs_number(bytes, index).map_err(HeaderError::SongLength)?;
    let layer_count: u16 = nbs_number(bytes, index).map_err(HeaderError::LayerCount)?;
    let name: String = nbs_string(bytes, index).map_err(HeaderError::Name)?;
    let author: String = nbs_string(bytes, index).map_err(HeaderError::Author)?;
    let original_author: String =
        nbs_string(bytes, index).map_err(HeaderError::OriginalAuthor)?;
    let description: String = nbs_string(bytes, index).map_err(HeaderError::Description)?;
    let raw_song_tempo: u16 = nbs_number(bytes, index).map_err(HeaderError::RawSongTempo)?;
    let tempo: Tempo = Tempo::from_tps(f64::from(raw_song_tempo) / 100.0);
    let _auto_saving: i8 = nbs_number(bytes, index).map_err(HeaderError::AutoSaving)?;
    let _auto_saving_interval: i8 =
        nbs_number(bytes, index).map_err(HeaderError::AutoSavingInterval)?;
    let _time_signature: i8 = nbs_number(bytes, index).map_err(HeaderError::TimeSignature)?;
    let _minutes_spent: i32 = nbs_number(bytes, index).map_err(HeaderError::MinutesSpent)?;
    let _left_clicks: i32 = nbs_number(bytes, index).map_err(HeaderError::LeftClicks)?;
    let _right_clicks: i32 = nbs_number(bytes, index).map_err(HeaderError::RightClicks)?;
    let _note_blocks_added: i32 =
        nbs_number(bytes, index).map_err(HeaderError::NoteBlocksAdded)?;
    let _note_blocks_removed: i32 =
        nbs_number(bytes, index).map_err(HeaderError::NoteBlocksRemoved)?;
    let _imported_file_name: String =
        nbs_string(bytes, index).map_err(HeaderError::ImportedFileName)?;
    let _loop_enabled: i8 = nbs_number(bytes, index).map_err(HeaderError::LoopEnabled)?;
    let _max_loop_count: i8 = nbs_number(bytes, index).map_err(HeaderError::MaxLoopCount)?;
    let _loop_start_tick: i16 = nbs_number(bytes, index).map_err(HeaderError::LoopStartTick)?;

    let metadata = SongMetadata {
        name,
        author,
        original_author,
        description,
        tempo,
    };
    Ok((metadata, song_length, vanilla_instrument_count, layer_count))
}

#[expect(
    clippy::type_complexity,
    reason = "its just immediately ?ed and then passed onto the notegrid parser"
)]
fn parse_notes(
    bytes: &[u8],
    index: &mut usize,
    song_length: u16,
) -> Result<Vec<Option<Vec<(u32, NBSNote)>>>, NoteSectionError> {
    let mut notes: Vec<Option<Vec<(u32, NBSNote)>>> =
        Vec::with_capacity(usize::from(song_length).saturating_add(1));

    let mut tick: i32 = -1;

    loop {
        match nbs_number::<i16>(bytes, index)
            .map_err(DeltaError::Read)
            .map_err(NoteSectionError::TickDelta)?
        {
            ..0 => {
                return Err(NoteSectionError::TickDelta(DeltaError::Negative));
            }
            0 => break,
            val => {
                tick = tick
                    .checked_add(i32::from(val))
                    .ok_or(NoteSectionError::TickDelta(DeltaError::Overflow))?;
            }
        }
        let mut layer: i16 = -1;
        let mut tick_notes: Vec<(u32, NBSNote)> = Vec::with_capacity(16);
        loop {
            match nbs_number::<i16>(bytes, index)
                .map_err(DeltaError::Read)
                .map_err(NoteSectionError::LayerDelta)?
            {
                ..0 => {
                    return Err(NoteSectionError::LayerDelta(DeltaError::Negative));
                }
                0 => break,
                val => {
                    layer = layer
                        .checked_add(val)
                        .ok_or(NoteSectionError::LayerDelta(DeltaError::Overflow))?;
                }
            }
            let note = NBSNote {
                instrument: nbs_number(bytes, index).map_err(|err| NoteSectionError::Note {
                    source: NoteReadError::Instrument(err),
                    tick,
                    layer,
                })?,
                key: nbs_number(bytes, index).map_err(|err| NoteSectionError::Note {
                    source: NoteReadError::Key(err),
                    tick,
                    layer,
                })?,
                velocity: nbs_number(bytes, index).map_err(|err| NoteSectionError::Note {
                    source: NoteReadError::Velocity(err),
                    tick,
                    layer,
                })?,
                pan: nbs_number(bytes, index).map_err(|err| NoteSectionError::Note {
                    source: NoteReadError::Pan(err),
                    tick,
                    layer,
                })?,
                pitch: nbs_number(bytes, index).map_err(|err| NoteSectionError::Note {
                    source: NoteReadError::Pitch(err),
                    tick,
                    layer,
                })?,
            };
            tick_notes.push((
                u32::try_from(layer).map_err(|_| {
                    NoteSectionError::NegativeLayerOrTick(i32::from(layer), "layer")
                })?,
                note,
            ));
        }

        let safe_tick: usize = tick
            .try_into()
            .map_err(|_| NoteSectionError::NegativeLayerOrTick(tick, "tick"))?;

        let value = Some(tick_notes);
        if let Some(slot) = notes.get_mut(safe_tick) {
            *slot = value;
        } else {
            notes.resize_with(safe_tick, || None);
            notes.push(value);
        }
    }

    Ok(notes)
}

fn parse_layers(
    bytes: &[u8],
    index: &mut usize,
    layer_count: u16,
) -> Result<Vec<LayerData>, LayerSectionError> {
    let mut layer_data = Vec::new();
    for i in 0..layer_count {
        let mut func = || -> Result<(), LayerError> {
            let _layer_name = nbs_string(bytes, index).map_err(LayerError::Name)?;
            let (mute, solo): (bool, bool) =
                match nbs_number::<i8>(bytes, index).map_err(LayerLockError::Decoding)? {
                    0 => Ok((false, false)),
                    1 => Ok((true, false)),
                    2 => Ok((false, true)),
                    ..0 => Err(LayerLockError::Low),
                    3.. => Err(LayerLockError::High),
                }
                .map_err(LayerError::Lock)?;
            let volume =
                Volume::from_nbs(nbs_number(bytes, index).map_err(LayerError::VolumeReading)?)?;
            let pan = Pan::from_nbs(nbs_number(bytes, index).map_err(LayerError::PanReading)?)?;
            layer_data.push(LayerData {
                volume,
                pan,
                mute,
                solo,
            });
            Ok(())
        };
        func().map_err(|thing| LayerSectionError {
            source: thing,
            index: i,
        })?;
    }
    Ok(layer_data)
}

fn parse_instruments(
    bytes: &[u8],
    index: &mut usize,
) -> Result<Instruments, InstrumentSectionError> {
    let custom_instrument_count: u8 =
        nbs_number(bytes, index).map_err(InstrumentSectionError::InstrumentCount)?;

    let mut custom_instruments: Vec<Instrument> =
        Vec::with_capacity(usize::from(custom_instrument_count));

    for i in 0..custom_instrument_count {
        let mut func = || {
            let custom_instrument_name =
                nbs_string(bytes, index).map_err(InstrumentError::Name)?;
            let _custom_instrument_sound_file =
                nbs_string(bytes, index).map_err(InstrumentError::SoundFile)?;
            let custom_instrument_key: i8 =
                nbs_number(bytes, index).map_err(InstrumentError::Key)?;
            let _custom_instrument_should_press_piano_key: i8 =
                nbs_number(bytes, index).map_err(InstrumentError::ShouldPressPianoKey)?;

            let custom_instrument = Instrument {
                name: custom_instrument_name,
                pitch_center: Some(Pitch::from_nbs_custom_instrument(
                    u8::try_from(custom_instrument_key).map_err(|_| PitchError::Low)?,
                )),
                raw_image: RawImage::default(),
                raw_sound: RawSound::default(),
            };
            custom_instruments.push(custom_instrument);
            Ok(())
        };
        func().map_err(|err| InstrumentSectionError::CustomInstrumentError {
            source: err,
            index: i,
        })?;
    }

    Ok(Instruments::from_custom_instruments(custom_instruments))
}

fn nbs_number<T: FromLittleEndianBytes>(
    bytes: &[u8],
    index: &mut usize,
) -> Result<T, NumberReadError> {
    let end = index.checked_add(T::SIZE).ok_or(IndexError::Overflow)?;

    let slice = bytes
        .get(*index..end)
        .ok_or(IndexError::PastEndOfFile(end))?;

    let val = T::from_little_endian_slice(slice)?;

    *index = end;

    Ok(val)
}

fn nbs_string(bytes: &[u8], starting_index: &mut usize) -> Result<String, StringReadError> {
    let len: i32 = nbs_number(bytes, starting_index).map_err(StringReadError::LengthNumber)?;

    let len = usize::try_from(len).map_err(|_| StringReadError::NegativeLength(len))?;

    let end = starting_index
        .checked_add(len)
        .ok_or(IndexError::Overflow)?;

    let slice = bytes
        .get(*starting_index..end)
        .ok_or(IndexError::PastEndOfFile(end))?;

    *starting_index = end;

    Ok(String::from_utf8_lossy_owned(slice.to_vec()))
}

trait FromLittleEndianBytes: Sized {
    const SIZE: usize = std::mem::size_of::<Self>();
    const NAME: &'static str;
    fn from_little_endian_slice(slice: &[u8]) -> Result<Self, NumberReadError>;
}

macro_rules! impl_from_little_endian_bytes {
    ($($t:ty),*) => {
        $(
            impl FromLittleEndianBytes for $t {
                const NAME: &'static str = stringify!($t);

                fn from_little_endian_slice(slice: &[u8]) -> Result<Self, NumberReadError> {
                    let array: [u8; Self::SIZE] = slice
                        .try_into()
                        .map_err(|_| NumberReadError::InvalidData(Self::NAME))?;
                    Ok(<$t>::from_le_bytes(array))
                }
            }
        )*
    };
}

impl_from_little_endian_bytes!(i8, u8, i16, u16, i32, u32, i64, u64);
