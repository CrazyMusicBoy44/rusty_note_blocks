use std::num::NonZeroU16;

use crate::{
    InstrumentIndex, Instruments, Note, Pan, Pitch, PitchOffset, Volume, nbs::error::NbsNoteError,
};

pub(crate) mod error;
mod load;

pub use load::load_from_bytes;

pub const DEFAULT_PITCH_CENTER: Pitch = Pitch::from_u8(45);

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
    ) -> Result<Note, NbsNoteError> {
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
            .ok_or(NbsNoteError::InstrumentLookup(instrument_index))?;

        Ok(Note {
            instrument_index,
            volume: Volume::from_nbs(self.velocity)?,
            pitch: instrument
                .pitch_center
                .unwrap_or_default()
                .offset_clamped(PitchOffset::from_nbs(self.key, self.pitch)),
            pan: Pan::from_nbs(self.pan)?,
        })
    }
}
