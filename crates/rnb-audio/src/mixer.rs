use std::collections::HashMap;

use rnb_core::{InstrumentIndex, Instruments, Note, Song};

pub struct Mixer {
    sound_cache: SoundCache,
}

impl Mixer {

}

#[derive(Default)]
pub struct SoundCache {
    sounds: HashMap<InstrumentIndex, ()>,
}

impl SoundCache {
    pub fn new(instruments: &Instruments) -> Self {
        Self::default()
    }
}
