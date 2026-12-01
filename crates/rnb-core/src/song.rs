use crate::{Instruments, NoteGrid};

#[derive(Default, Clone, Debug)]
pub struct Song {
    pub metadata: SongMetadata,
    pub notes: NoteGrid,
    pub instruments: Instruments,
}

#[derive(Default, Clone, Debug)]
pub struct SongMetadata {
    pub name: String,
    pub author: String,
    pub original_author: String,
    pub description: String,
    pub tempo: f32, // ticks per second
}

pub struct Tempo(f32);

impl Tempo {
    pub const fn from_tps(tempo: f32) -> Self {
        Self(tempo)
    }

    pub const fn from_bpm(tempo: f32) -> Self {
        Self(tempo / 15.0)
    }
}

impl Default for Tempo {
    fn default() -> Self {
        Self(10.0)
    }
}
