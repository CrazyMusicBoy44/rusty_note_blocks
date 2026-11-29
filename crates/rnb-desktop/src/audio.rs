pub struct DesktopAudio {
    _device: tinyaudio::OutputDevice,
}

impl DesktopAudio {
    pub fn new() -> Self {
        Self {
            _device: tinyaudio::run_output_device(OUTPUT_PARAMS, |_samples| {})
                .expect("output device wasn't made i guess"),
        }
    }
}

impl rnb_gui::AudioSession for DesktopAudio {
    fn is_done(&self) -> bool {
        false
    }
}

const OUTPUT_PARAMS: tinyaudio::OutputDeviceParameters = tinyaudio::OutputDeviceParameters {
    channels_count: 2,
    sample_rate: 48000,
    channel_sample_count: 4096,
};
