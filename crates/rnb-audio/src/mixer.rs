use anyhow::{Context, Error, bail};
use rnb_core::{InstrumentIndex, Instruments, NUM_VANILLA_INSTRUMENTS, Song, ToUsize};
use std::{io::Cursor, num::NonZeroU32};
use symphonium::{DecodeConfig, error::LoadError};

pub struct Mixer {
    sound_cache: SoundCache,
    notes: NoteEventList,
}

impl Mixer {
    #[must_use]
    pub fn new(song: &Song) -> Self {
        let sound_cache = SoundCache::new(&song.instruments);
        Self::from_sound_cache(song, sound_cache)
    }

    #[must_use]
    pub fn from_sound_cache(song: &Song, sound_cache: SoundCache) -> Self {
        let notes = NoteEventList::new(song, &sound_cache);

        Self { sound_cache, notes }
    }

    /// Returns true to indicate that the song is done before or within this buffer
    pub fn fill_samples_at_offset(&self, offset: usize, samples: &mut [f32]) -> bool {
        samples.fill(0.0);
        let start_point = offset.saturating_sub(self.notes.longest_sound_length);
        let stopping_point = offset.saturating_add(samples.len());

        let start_idx = self
            .notes
            .notes
            .partition_point(|n| n.x_as_samples < start_point);
        let end_idx = self
            .notes
            .notes
            .partition_point(|n| n.x_as_samples <= stopping_point);

        let notes_to_reference = self.notes.notes.get(start_idx..end_idx).unwrap_or(&[]);

        notes_to_reference
            .iter()
            .filter_map(|&note_event| {
                Some((
                    note_event,
                    self.sound_cache.sounds.get(note_event.instrument_index)?,
                ))
            })
            .for_each(|(note_event, sound)| {
                samples.as_chunks_mut().0.iter_mut().enumerate().for_each(
                    |(i, [left_sample, right_sample])| {
                        let sample = sound
                            .get_interpolated(
                                note_event.pitch_as_mult
                                    * (offset.lossy_to_f32() + i.lossy_to_f32()
                                        - note_event.x_as_samples.lossy_to_f32()),
                            )
                            .unwrap_or_default();
                        *left_sample =
                            f32::mul_add(sample, note_event.stereo_gain.left, *left_sample);
                        *right_sample =
                            f32::mul_add(sample, note_event.stereo_gain.right, *right_sample);
                    },
                );
            });

        offset > self.notes.song_length
    }

    #[must_use]
    pub const fn length_in_samples(&self) -> usize {
        self.notes.song_length
    }

    #[must_use]
    pub const fn longest_in_samples(&self) -> usize {
        self.notes.longest_sound_length
    }
}

#[derive(Default, Clone)]
pub struct SoundCache {
    sounds: Vec<Vec<f32>>,
}

impl SoundCache {
    #[must_use]
    pub fn new(instruments: &Instruments) -> Self {
        let mut sounds = Vec::new();
        for (_index, instrument) in instruments.iter() {
            sounds.push(
                decode_audio(instrument.raw_sound.as_byte_ref())
                    .map_err(|err| {
                        println!(
                            "{:?}",
                            err.context(format!("Failed to decode {}", instrument.name))
                        )
                    })
                    .unwrap_or_default(),
            );
        }

        Self { sounds }
    }
}

fn decode_audio(data: &[u8]) -> Result<Vec<f32>, Error> {
    let cursor = Cursor::new(data.to_vec());
    if data.is_empty() {
        bail!("Audio data to decode is empty (check if the file exists)")
    }

    let probed = symphonium::probe_from_source(Box::new(cursor), None, None)
        .context("Failed probing audio")?;

    let audio = symphonium::decode_f32(
        probed,
        &DecodeConfig::default(),
        NonZeroU32::new(48000),
        None,
        None,
    )
    .context("Failed while decoding audio into f32s")?;

    audio
        .data
        .into_iter()
        .next()
        .ok_or(LoadError::NoAudioChannelsFound)
        .context("There weren't any audio channels (but on the last thing)")
}

struct NoteEventList {
    notes: Vec<NoteEvent>,
    longest_sound_length: usize,
    song_length: usize,
}

impl NoteEventList {
    fn new(song: &Song, sound_cache: &SoundCache) -> Self {
        let longest_sound_length = sound_cache
            .sounds
            .iter()
            .map(Vec::len)
            .max()
            .unwrap_or_default()
            .saturating_mul(2);

        Self {
            notes: song
                .notes
                .iter()
                .map(|(point, note)| NoteEvent {
                    x_as_samples: round_f64_to_usize(
                        (f64::from(point.x) * 48_000.0 / song.metadata.tempo.as_tps()).round(),
                    ),
                    instrument_index: match note.instrument_index {
                        InstrumentIndex::Vanilla { index } => usize::from(index.get() - 1),
                        InstrumentIndex::Custom { index } => {
                            usize::from(index.get()) + NUM_VANILLA_INSTRUMENTS
                        }
                    },
                    stereo_gain: StereoGain::pan_gains(
                        note.pan.combine_normalized(
                            song.notes
                                .layer_data()
                                .get(point.y.to_usize())
                                .map_or_default(|layer| layer.pan),
                        ),
                    )
                    .scale(
                        note.volume.to_f32()
                            * song
                                .notes
                                .layer_data()
                                .get(point.y.to_usize())
                                .map_or_default(|layer| layer.volume.to_f32()),
                    ),
                    pitch_as_mult: ((note.pitch.to_f32()
                        - song
                            .instruments
                            .get_instrument_from_note(note)
                            .map_or_default(|inst| inst.pitch_center.to_f32()))
                        / 12.0)
                        .exp2(),
                })
                .collect(),
            longest_sound_length,
            #[allow(
                clippy::as_conversions,
                clippy::cast_possible_truncation,
                clippy::cast_sign_loss,
                clippy::cast_precision_loss
            )]
            song_length: (f64::from(song.notes.width()) * 48000.0 / song.metadata.tempo.as_tps()
                + longest_sound_length as f64) as usize,
        }
    }
}

#[derive(Clone, Copy, Debug)]
struct NoteEvent {
    x_as_samples: usize,
    instrument_index: usize,
    stereo_gain: StereoGain,
    pitch_as_mult: f32,
}

#[derive(Copy, Clone, Debug)]
struct StereoGain {
    pub left: f32,
    pub right: f32,
}

impl StereoGain {
    pub fn pan_gains(normalized_pan: f32) -> Self {
        let p = normalized_pan.clamp(-1.0, 1.0);
        let angle = (p + 1.0) * std::f32::consts::FRAC_PI_4;
        let (right, left) = angle.sin_cos();
        Self { left, right }
    }

    pub fn scale(self, factor: f32) -> Self {
        Self {
            left: self.left * factor,
            right: self.right * factor,
        }
    }
}

impl std::ops::Mul<Self> for StereoGain {
    type Output = Self;
    fn mul(self, rhs: Self) -> Self::Output {
        Self {
            left: self.left * rhs.left,
            right: self.right * rhs.right,
        }
    }
}

impl std::ops::Mul<f32> for StereoGain {
    type Output = Self;
    fn mul(self, rhs: f32) -> Self::Output {
        self.scale(rhs)
    }
}

#[expect(
    clippy::as_conversions,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "TPS is positive and sample count fits in u64"
)]
const fn round_f64_to_usize(val: f64) -> usize {
    val as usize
}

trait Interpolable<T> {
    fn get_interpolated(&self, index: f32) -> Option<T>;
}

impl Interpolable<f32> for Vec<f32> {
    fn get_interpolated(&self, index: f32) -> Option<f32> {
        if index < 0.0 || index.is_nan() {
            return None;
        }

        #[allow(
            clippy::as_conversions,
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss
        )]
        let floor = index.floor() as usize;
        let fract = index.fract();

        let before = *self.get(floor)?;
        if fract == 0.0 {
            return Some(before);
        }
        let after = *self.get(floor.saturating_add(1))?;
        #[allow(clippy::suboptimal_flops)]
        Some(before + fract * (after - before))
    }
}

trait LossyToF32 {
    fn lossy_to_f32(&self) -> f32;
}

impl LossyToF32 for usize {
    #[allow(clippy::cast_precision_loss, clippy::as_conversions)]
    fn lossy_to_f32(&self) -> f32 {
        *self as f32
    }
}
