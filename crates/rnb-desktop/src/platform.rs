use std::path::PathBuf;
use crate::audio::DesktopAudio;
use rnb_audio::Mixer;
use rnb_gui::Platform;

#[derive(Clone, Copy)]
pub struct DesktopPlatform {}

impl Platform for DesktopPlatform {
    type AudioSession = DesktopAudio;

    fn create_audio_session(&self, mixer: Mixer) -> Self::AudioSession {
        Self::AudioSession::new(mixer)
    }

    fn pick_file(&self) -> Option<(String, Vec<u8>)> {
        let file_pathbuf: PathBuf = rfd::FileDialog::new().pick_file()?;
        let file_string: String = file_pathbuf.to_string_lossy().into();
        let bytes: Vec<u8> = std::fs::read(file_pathbuf).ok()?;
        Some((file_string, bytes))
    }
}
