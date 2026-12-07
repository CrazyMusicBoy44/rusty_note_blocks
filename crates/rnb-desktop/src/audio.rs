use rnb_audio::Mixer;
use rnb_gui::AudioSession;
use tinyaudio::{OutputDevice, OutputDeviceParameters, run_output_device};

pub struct DesktopAudio {
    _device: Option<OutputDevice>,
}

impl DesktopAudio {
    pub fn new(mixer: Mixer) -> Self {
        let mut offset = 0;
        Self {
            _device: run_output_device(OUTPUT_PARAMS, move |samples| {
                mixer.fill_samples_at_offset(offset, samples);
                offset =  offset.saturating_add(samples.len() / 2);
            })
            .ok(),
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
