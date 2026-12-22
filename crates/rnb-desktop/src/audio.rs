use cantrips::compressor::{Compressor, CompressorConfig};
use rnb_audio::Mixer;
use rnb_gui::AudioSession;
use tinyaudio::{OutputDevice, OutputDeviceParameters, run_output_device};

pub struct DesktopAudio {
    _device: Option<OutputDevice>,
}

impl DesktopAudio {
    pub fn new(mixer: Mixer) -> Self {
        let mut offset = 0;

        let mut config = CompressorConfig::new();
        config.threshold_db = -6.0;
        config.ratio = 4.0;
        config.attack_ms = 10.0;
        config.release_ms = 100.0;
        let mut compressor = Compressor::new(48_000, 2, config)
            .expect("compressor init failed");

        // Planar scratch buffers: one slice per channel.
        // Size matches tinyaudio's requested block size.
        let mut left  = vec![0.0_f32; OUTPUT_PARAMS.channel_sample_count];
        let mut right = vec![0.0_f32; OUTPUT_PARAMS.channel_sample_count];

        Self {
            _device: run_output_device(OUTPUT_PARAMS, move |samples| {
                // 1) Deterministic fill – may contain f32 values > 1.0
                mixer.fill_samples_at_offset(offset, samples);
                offset = offset.saturating_add(samples.len() / 2);

                let frames = samples.len() / 2;
                if frames > left.len() {
                    // Defensive fallback if the backend ever gives a larger block.
                    for s in samples.iter_mut() {
                        *s = s.clamp(-1.0, 1.0);
                    }
                    return;
                }

                // 2) Deinterleave: L,R,L,R…  ->  left[], right[]
                for (frame, chunk) in samples.chunks_exact_mut(2).enumerate() {
                    left[frame]  = chunk[0];
                    right[frame] = chunk[1];
                }

                // 3) Compress planar channels
                let mut channels: [&mut [f32]; 2] = [
                    &mut left[..frames],
                    &mut right[..frames],
                ];
                if compressor.process(&mut channels).is_err() {
                    // In production, avoid panicking on the audio thread.
                    // As a safe fallback, just clamp the original samples.
                    for s in samples.iter_mut() {
                        *s = s.clamp(-1.0, 1.0);
                    }
                    return;
                }

                // 4) Interleave back: left[], right[] -> L,R,L,R…
                for (frame, chunk) in samples.chunks_exact_mut(2).enumerate() {
                    chunk[0] = left[frame];
                    chunk[1] = right[frame];
                }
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
