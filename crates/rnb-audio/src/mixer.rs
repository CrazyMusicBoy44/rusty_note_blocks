use std::collections::HashMap;

use rnb_core::{InstrumentIndex, Note, Song};

pub struct Mixer {
    sound_cache: SoundCache,
}

impl Mixer {
    #[must_use]
    pub fn new() -> Self {
        Self {
            sound_cache: SoundCache::default(),
        }
    }
    pub fn get_sound_from_note(&mut self, note: &Note, song: &Song) -> Option<()> {
        self.sound_cache.get_sound_from_note(note, song)
    }
}

impl Default for Mixer {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Default)]
struct SoundCache {
    sounds: HashMap<InstrumentIndex, ()>,
}

impl SoundCache {
    fn get_sound_from_note(&mut self, note: &Note, song: &Song) -> Option<()> {
        self.get_sound(note.instrument_index, song)
    }

    fn get_sound(&mut self, instrument_index: InstrumentIndex, song: &Song) -> Option<()> {
        if let Some(sound) = self.sounds.get(&instrument_index) {
            return {
                let _: () = *sound;
                Some(())
            };
        }
        if let Some(_instrument) = song.instruments.get_instrument(instrument_index) {
            let sound = ();
            self.sounds.insert(instrument_index, sound);
            return Some(sound);
        }
        None
    }
}
