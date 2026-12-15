use crate::{
    Instrument, InstrumentIndex, Instruments, LayerData, LoadError, LoadErrorKind, LoadResult,
    Note, NoteGrid, NumberError, Pan, Pitch, PitchOffset, RawImage, RawSound, Song, SongMetadata,
    Tempo, Volume,
    file::error::{
        IndexError, NbsInstrumentError, NbsInstrumentSectionError, NbsNumberReadError,
        NbsStringReadError,
    },
};
use std::num::NonZeroU16;

pub const DEFAULT_PITCH_CENTER: Pitch = Pitch::from_u8(45);

/// Parses a nbs file from a byte array
///
/// # Errors
///
/// This function will return a [`LoadError`] if the contents end early or are malformed
/// Uses a [`LoadErrorKind::Unsupported`] if the version is below 4 or above 6
pub fn load_from_bytes(bytes: &[u8]) -> LoadResult<Song> {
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

fn parse_header(bytes: &[u8], index: &mut usize) -> LoadResult<(SongMetadata, u16, u8, u16)> {
    if nbs_number::<i16>(bytes, index)? != 0 || !(4..=6).contains(&nbs_number::<i8>(bytes, index)?)
    {
        return Err(LoadError::new(
            LoadErrorKind::Unsupported,
            "Only NBS version 4 through 6 is supported",
        ));
    }
    let signed_vanilla_instrument_count: i8 = nbs_number(bytes, index)?;
    let vanilla_instrument_count: u8 =
        signed_vanilla_instrument_count.try_into().map_err(|_| {
            LoadError::new(
                LoadErrorKind::InvalidData,
                "Vanilla instrument count is negative",
            )
        })?;
    let song_length: u16 = nbs_number(bytes, index)?;
    let layer_count: u16 = nbs_number(bytes, index)?;
    let name: String = nbs_string(bytes, index)?;
    let author: String = nbs_string(bytes, index)?;
    let original_author: String = nbs_string(bytes, index)?;
    let description: String = nbs_string(bytes, index)?;
    let raw_song_tempo: u16 = nbs_number(bytes, index)?;
    let tempo: Tempo = Tempo::from_tps(f64::from(raw_song_tempo) / 100.0);
    let _auto_saving: i8 = nbs_number(bytes, index)?;
    let _auto_saving_interval: i8 = nbs_number(bytes, index)?;
    let _time_signature: i8 = nbs_number(bytes, index)?;
    let _minutes_spent: i32 = nbs_number(bytes, index)?;
    let _left_clicks: i32 = nbs_number(bytes, index)?;
    let _right_clicks: i32 = nbs_number(bytes, index)?;
    let _note_blocks_added: i32 = nbs_number(bytes, index)?;
    let _note_blocks_removed: i32 = nbs_number(bytes, index)?;
    let _imported_file_name: String = nbs_string(bytes, index)?;
    let _loop_enabled: i8 = nbs_number(bytes, index)?;
    let _max_loop_count: i8 = nbs_number(bytes, index)?;
    let _loop_start_tick: i16 = nbs_number(bytes, index)?;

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
) -> LoadResult<Vec<Option<Vec<(u32, NBSNote)>>>> {
    let mut notes: Vec<Option<Vec<(u32, NBSNote)>>> =
        Vec::with_capacity(usize::from(song_length).saturating_add(1));

    let mut tick: i32 = -1;

    loop {
        match nbs_number::<i16>(bytes, index)? {
            ..0 => {
                return Err(LoadError::new(
                    LoadErrorKind::Number(NumberError::WasNegative),
                    "Tick delta was negative",
                ));
            }
            0 => break,
            val => {
                tick = tick.checked_add(i32::from(val)).ok_or_else(|| {
                    LoadError::new(
                        LoadErrorKind::Number(NumberError::OutOfBounds),
                        "Tick delta overflowed",
                    )
                })?;
            }
        }
        let mut layer: i16 = -1;
        let mut tick_notes: Vec<(u32, NBSNote)> = Vec::with_capacity(16);
        loop {
            match nbs_number::<i16>(bytes, index)? {
                ..0 => {
                    return Err(LoadError::new(
                        LoadErrorKind::Number(NumberError::WasNegative),
                        "Layer delta was negative",
                    ));
                }
                0 => break,
                val => {
                    layer = layer.checked_add(val).ok_or_else(|| {
                        LoadError::new(
                            LoadErrorKind::Number(NumberError::OutOfBounds),
                            "Layer delta overflowed",
                        )
                    })?;
                }
            }
            let note = NBSNote {
                instrument: nbs_number(bytes, index)?,
                key: nbs_number(bytes, index)?,
                velocity: nbs_number(bytes, index)?,
                pan: nbs_number(bytes, index)?,
                pitch: nbs_number(bytes, index)?,
            };
            tick_notes.push((
                u32::try_from(layer).map_err(|_| {
                    LoadError::new(
                        LoadErrorKind::Number(NumberError::WasNegative),
                        "Somehow the layer ended up negative oop",
                    )
                })?,
                note,
            ));
        }

        let safe_tick: usize = tick.try_into().map_err(|_| {
            LoadError::new(
                LoadErrorKind::Number(NumberError::WasNegative),
                "Somehow the tick ended up negative oop",
            )
        })?;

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

fn parse_layers(bytes: &[u8], index: &mut usize, layer_count: u16) -> LoadResult<Vec<LayerData>> {
    let mut layer_data = Vec::new();
    for _ in 0..layer_count {
        let _layer_name = nbs_string(bytes, index)?;
        let (mute, solo) = match nbs_number::<i8>(bytes, index)? {
            0 => (false, false),
            1 => (true, false),
            2 => (false, true),
            ..0 => {
                return Err(LoadError {
                    kind: LoadErrorKind::Number(NumberError::WasNegative),
                    message: "Layer lock was negative".into(),
                });
            }
            3.. => {
                return Err(LoadError {
                    kind: LoadErrorKind::Number(NumberError::OutOfBounds),
                    message: "Layer lock was greater than 2".into(),
                });
            }
        };
        let volume = Volume::from_nbs(nbs_number(bytes, index)?).map_err(|err| LoadError {
            kind: LoadErrorKind::Number(err),
            message: "Layer volume was bad".into(),
        })?;
        let pan = Pan::from_nbs(nbs_number(bytes, index)?).map_err(|err| LoadError {
            kind: LoadErrorKind::Number(err),
            message: "Layer pan was bad".into(),
        })?;
        layer_data.push(LayerData {
            volume,
            pan,
            mute,
            solo,
        });
    }
    Ok(layer_data)
}

fn parse_instruments(
    bytes: &[u8],
    index: &mut usize,
) -> Result<Instruments, NbsInstrumentSectionError> {
    let custom_instrument_count: u8 =
        nbs_number(bytes, index).map_err(NbsInstrumentSectionError::InstrumentCount)?;

    let mut custom_instruments: Vec<Instrument> =
        Vec::with_capacity(usize::from(custom_instrument_count));

    for i in 0..custom_instrument_count {
        let func = || {
            let custom_instrument_name =
                nbs_string(bytes, index).map_err(NbsInstrumentError::Name)?;
            let _custom_instrument_sound_file =
                nbs_string(bytes, index).map_err(NbsInstrumentError::SoundFile)?;
            let custom_instrument_key: i8 =
                nbs_number(bytes, index).map_err(NbsInstrumentError::Key)?;
            let _custom_instrument_should_press_piano_key: i8 =
                nbs_number(bytes, index).map_err(NbsInstrumentError::ShouldPressPianoKey)?;

            let custom_instrument = Instrument {
                name: custom_instrument_name,
                pitch_center: Some(Pitch::from(u8::try_from(custom_instrument_key).map_err(
                    |_| {
                        LoadError::new(
                            LoadErrorKind::Number(NumberError::WasNegative),
                            "Custom Instrument key was negative",
                        )
                    },
                )?)),
                raw_image: RawImage::default(),
                raw_sound: RawSound::default(),
            };
            custom_instruments.push(custom_instrument);
            Ok(())
        };
        func().map_err(|err| NbsInstrumentSectionError::CustomInstrumentError {
            source: err,
            index: i,
        })?;
    }

    Ok(Instruments::from_custom_instruments(custom_instruments))
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) struct NBSNote {
    instrument: u8,
    key: i8,
    velocity: i8,
    pan: u8,
    pitch: i16,
}

impl NBSNote {
    pub fn to_note(
        self,
        instruments: &Instruments,
        vanilla_instrument_count: u8,
    ) -> LoadResult<Note> {
        let instrument_index = self
            .instrument
            .checked_sub(vanilla_instrument_count)
            .map_or_else(
                || InstrumentIndex::Vanilla {
                    index: NonZeroU16::MIN.saturating_add(u16::from(self.instrument)),
                },
                |custom_idx| InstrumentIndex::Custom {
                    index: NonZeroU16::MIN.saturating_add(u16::from(custom_idx)),
                },
            );
        let instrument = instruments
            .get_instrument(instrument_index)
            .ok_or_else(|| LoadError::new(LoadErrorKind::UnexpectedEof, "no instrument???"))?;

        Ok(Note {
            instrument_index,
            volume: Volume::from_nbs(self.velocity).map_err(|err| LoadError {
                kind: LoadErrorKind::Number(err),
                message: format!("Note volume was bad ({})", self.velocity),
            })?,
            pitch: instrument
                .pitch_center
                .unwrap_or_default()
                .offset_clamped(PitchOffset::from_nbs(self.key, self.pitch)),
            pan: Pan::from_nbs(self.pan).map_err(|err| LoadError {
                kind: LoadErrorKind::Number(err),
                message: format!("Note pan was bad ({})", self.pan),
            })?,
        })
    }
}

fn nbs_number<T: FromLittleEndianBytes>(
    bytes: &[u8],
    index: &mut usize,
) -> Result<T, NbsNumberReadError> {
    let end = index.checked_add(T::SIZE).ok_or(IndexError::Overflow)?;

    let slice = bytes
        .get(*index..end)
        .ok_or(IndexError::PastEndOfFile(end))?;

    let val = T::from_little_endian_slice(slice)?;

    *index = end;

    Ok(val)
}

fn nbs_string(bytes: &[u8], starting_index: &mut usize) -> Result<String, NbsStringReadError> {
    let len: i32 = nbs_number(bytes, starting_index).map_err(NbsStringReadError::LengthNumber)?;

    let len = usize::try_from(len).map_err(|_| NbsStringReadError::NegativeLength(len))?;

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
    fn from_little_endian_slice(slice: &[u8]) -> Result<Self, NbsNumberReadError>;
}

macro_rules! impl_from_little_endian_bytes {
    ($($t:ty),*) => {
        $(
            impl FromLittleEndianBytes for $t {
                const NAME: &'static str = stringify!($t);

                fn from_little_endian_slice(slice: &[u8]) -> Result<Self, NbsNumberReadError> {
                    let array: [u8; Self::SIZE] = slice
                        .try_into()
                        .map_err(|_| NbsNumberReadError::InvalidData(Self::NAME))?;
                    Ok(<$t>::from_le_bytes(array))
                }
            }
        )*
    };
}

impl_from_little_endian_bytes!(i8, u8, i16, u16, i32, u32, i64, u64);
