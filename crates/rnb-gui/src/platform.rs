use rnb_audio::Mixer;

pub trait Platform: Copy {
    type AudioSession: AudioSession;

    fn create_audio_session(self, mixer: Mixer) -> Self::AudioSession;

    fn pick_file(self) -> Option<(String, Vec<u8>)>;

    // /// Returns `Ok(())` if it succeeded
    // /// # Errors
    // /// Returns `Err(())` if it failed
    // fn save_file(&self, bytes: &[u8]) -> Result<(), ()>;
}

pub trait AudioSession {
    fn is_done(&self) -> bool;
}
