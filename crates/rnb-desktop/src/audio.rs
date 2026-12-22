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
        let mut opt_compressor = Compressor::new(48_000, 2, config).ok();
        if opt_compressor.is_none() {
            eprintln!("Failed to initiate compressor");
        }

        // Planar scratch buffers: one slice per channel.
        // Size matches tinyaudio's requested block size.
        let mut left = vec![0.0_f32; OUTPUT_PARAMS.channel_sample_count];
        let mut right = vec![0.0_f32; OUTPUT_PARAMS.channel_sample_count];

        Self {
            _device: run_output_device(OUTPUT_PARAMS, move |samples| {
                // 1) Deterministic fill – may contain f32 values > 1.0
                mixer.fill_samples_at_offset(offset, samples);
                offset = offset.saturating_add(samples.len() / 2);

                // 2) Deinterleave: L,R,L,R…  ->  left[], right[]
                for ((l, r), &[left_sample, right_sample]) in left
                    .iter_mut()
                    .zip(right.iter_mut())
                    .zip(samples.as_chunks().0)
                {
                    *l = left_sample;
                    *r = right_sample;
                }

                // 3) Compress planar channels
                if opt_compressor.as_mut().is_none_or(|c| {
                    c.process(&mut [left.as_mut_slice(), right.as_mut_slice()])
                        .is_err()
                }) {
                    // fallback: clamp original samples
                    for s in samples.iter_mut() {
                        *s = s.clamp(-1.0, 1.0);
                    }
                    return;
                }

                // 4) Interleave back: left[], right[] -> L,R,L,R…
                for ((&l, &r), [left_sample, right_sample]) in
                    left.iter().zip(right.iter()).zip(samples.as_chunks_mut().0)
                {
                    *left_sample = l;
                    *right_sample = r;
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
