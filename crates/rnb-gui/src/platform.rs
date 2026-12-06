use rnb_audio::Mixer;

pub trait Platform {
    type AudioSession: AudioSession;

    fn create_audio_session(&self, mixer: Mixer) -> Self::AudioSession;
    fn pick_file(&self) -> Option<(String, Vec<u8>)>;
}

pub trait AudioSession {
    fn is_done(&self) -> bool;
}
