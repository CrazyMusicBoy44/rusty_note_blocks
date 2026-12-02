use anyhow::{Context, Error};
use clap::{Parser, Subcommand};
use hound::WavWriter;
use indicatif::ProgressBar;
use rnb_audio::Mixer;
use std::{fs, path::PathBuf};
use rayon::prelude::*;

fn main() -> Result<(), Error> {
    let cli = Cli::parse();

    match cli.action {
        Action::Render { file } => render_file(&file),
    }
}

#[derive(Parser)]
struct Cli {
    #[command(subcommand)]
    action: Action,
}

#[derive(Subcommand)]
enum Action {
    Render { file: PathBuf },
}

fn render_file(file: &PathBuf) -> Result<(), Error> {
    let progress_bar = ProgressBar::new(2_400_000);

    let bytes = fs::read(file).with_context(|| format!("Couldn't read {}", file.display()))?;
    let song = rnb_core::nbs::load_from_bytes(&bytes).with_context(|| "Song decoding failed")?;
    println!("Song name is \"{}\"", song.metadata.name);
    let mixer = Mixer::new(&song);
    let new_file = file.with_extension("wav");

    let mut writer =
        WavWriter::create(new_file, WAV_SPEC).with_context(|| "Couldn't write file")?;

    let mut done = false;
    let mut offset: usize = 0;
    while !done {
        let mut samples = [0.0; BUFFER_LENGTH * 2];
        done = mixer.fill_samples_at_offset(offset, &mut samples);
        for (i, sample) in samples.iter().enumerate() {
            writer
                .write_sample(sample.to_i16_sample())
                .with_context(|| format!("Sample {i} failed to write"))?;
        }
        progress_bar.inc(BUFFER_LENGTH as u64);
        offset = offset.saturating_add(BUFFER_LENGTH);
    }

    writer
        .finalize()
        .with_context(|| "Finalizing file failed")?;

    println!("Successfully wrote file");
    Ok(())
}

const WAV_SPEC: hound::WavSpec = hound::WavSpec {
    channels: 2,
    sample_rate: 48000,
    bits_per_sample: 16,
    sample_format: hound::SampleFormat::Int,
};

const BUFFER_LENGTH: usize = 8096;

trait F32SampleToI16 {
    fn to_i16_sample(&self) -> i16;
}

impl F32SampleToI16 for f32 {
    #[allow(clippy::cast_possible_truncation, clippy::as_conversions)]
    fn to_i16_sample(&self) -> i16 {
        (*self * Self::from(i16::MAX)) as i16
    }
}
