use rnb_audio::Mixer;
use rnb_gui::AudioSession;
use tinyaudio::{OutputDevice, OutputDeviceParameters, run_output_device};

pub struct DesktopAudio {
    _device: Option<OutputDevice>,
    _mixer: Mixer,
}

impl DesktopAudio {
    pub fn new(mixer: Mixer) -> Self {
        Self {
            _device: run_output_device(OUTPUT_PARAMS, |_samples| {}).ok(),
            _mixer: mixer,
        }
    }
}

impl AudioSession for DesktopAudio {
    fn is_done(&self) -> bool {
        false
    }
}

const OUTPUT_PARAMS: OutputDeviceParameters = OutputDeviceParameters {
    channels_count: 2,
    sample_rate: 48000,
    channel_sample_count: 4096,
};
