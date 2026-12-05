use rnb_audio::Mixer;
use rnb_gui::Platform;
use crate::audio::DesktopAudio;

pub struct DesktopPlatform {}

impl Platform for DesktopPlatform {
    type AudioSession = DesktopAudio;

    fn create_audio_session(&self, mixer: Mixer) -> Self::AudioSession {
        Self::AudioSession::new(mixer)
    }

    fn pick_file(&self) -> Option<(String, Vec<u8>)> {
        None
    }
}
