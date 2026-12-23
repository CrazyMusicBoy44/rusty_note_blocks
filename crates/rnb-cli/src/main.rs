mod cli;
use crate::cli::{Action, Cli, Format, format_extensions};
use anyhow::{Context, Error, bail};
use clap::Parser;
use hound::WavWriter;
use indicatif::{ProgressBar, ProgressStyle};
use rayon::prelude::*;
use rnb_audio::Mixer;
use rnb_core::{decode_bytes, save_to_bytes};
use std::{ffi::OsStr, fs, path::PathBuf};

fn main() -> Result<(), Error> {
    let cli = Cli::parse();

    match cli.action {
        Action::Render { file, output_file } => {
            if let Some(p) = output_file {
                eprintln!("{}", p.display());
            }
            let path = file.unwrap_or_else(|| PathBuf::from("."));
            if path.is_file() {
                return render_file(&path);
            }
            if !path.is_dir() {
                bail!("{} is neither a file nor a directory", path.display());
            }

            for entry in fs::read_dir(&path)
                .with_context(|| format!("couldn't read directory {}", path.display()))?
            {
                let entry = entry.with_context(|| "couldn't read directory entry")?;
                let sub_path = entry.path();
                if sub_path.is_file() && sub_path.extension() == Some(OsStr::new("nbs")) {
                    render_file(&sub_path)?;
                }
            }
            Ok(())
        }
        Action::Convert {
            file,
            output_file: opt_output_file,
            format: opt_format,
        } => {
            let format = opt_format.unwrap_or(Format::Rnbf);
            let output_file =
                opt_output_file.unwrap_or_else(|| file.with_extension(format_extensions(format)));
            convert_file_to_format(file, &output_file, format)
        }
    }
}

fn render_file(file: &PathBuf) -> Result<(), Error> {
    let bytes = fs::read(file).with_context(|| format!("Couldn't read {}", file.display()))?;
    let song = rnb_core::decode_bytes(&bytes).with_context(|| "Song decoding failed")?;
    let mixer = Mixer::new(&song);
    let progress_bar = ProgressBar::new(mixer.length_in_samples().to_u64())
        .with_style(
            ProgressStyle::with_template("{wide_bar} {percent}% {msg}")
                .unwrap_or_else(|_| ProgressStyle::default_bar()),
        )
        .with_message(format!("Mixing song {}", song.metadata.name));
    // println!("length is {}", mixer.length_in_samples());
    // println!("length of longest sound is {}", mixer.longest_in_samples());
    let new_file = file.with_extension("wav");

    let chunks: Vec<Vec<f32>> = (0..=(mixer.length_in_samples() / BUFFER_LENGTH))
        .into_par_iter()
        .map(|i| {
            let mut samples = vec![0.0; BUFFER_LENGTH * 2];
            mixer.fill_samples_at_offset(i.saturating_mul(BUFFER_LENGTH), &mut samples);
            progress_bar.inc(BUFFER_LENGTH.to_u64());
            samples
        })
        .collect();

    let max_peak = chunks
        .iter()
        .flatten()
        .map(|&s| s.abs())
        .fold(0.0, f32::max);
    let scalar = TARGET_PEAK / max_peak.max(TARGET_PEAK);

    progress_bar.finish_and_clear();

    let progress_bar_2 = ProgressBar::new(mixer.length_in_samples().to_u64())
        .with_style(
            ProgressStyle::with_template("{wide_bar} {percent}% {msg}")
                .unwrap_or_else(|_| ProgressStyle::default_bar()),
        )
        .with_message(format!("Writing to {}", new_file.display()));

    let mut writer =
        WavWriter::create(&new_file, WAV_SPEC).with_context(|| "Couldn't write file")?;

    let total_i16_samples: u32 = (chunks.len().saturating_mul(BUFFER_LENGTH).saturating_mul(2))
        .try_into()
        .unwrap_or(u32::MAX);

    let mut fast_writer = writer.get_i16_writer(total_i16_samples);

    for samples in chunks {
        for sample in samples {
            fast_writer.write_sample(sample.to_i16_sample_with_scalar(scalar));
        }
        progress_bar_2.inc(BUFFER_LENGTH.to_u64());
    }

    progress_bar_2.finish_and_clear();

    fast_writer
        .flush()
        .context("flushing of fast writer failed")?;

    writer
        .finalize()
        .with_context(|| "Finalizing file failed")?;

    eprintln!("Successfully wrote:");
    println!("{}", new_file.display());

    Ok(())
}

fn convert_file_to_format(
    file: PathBuf,
    output_file: &PathBuf,
    output_format: Format,
) -> Result<(), Error> {
    println!("{}", file.display());
    println!("{}", output_file.display());
    println!("{output_format:?}");
    let bytes = fs::read(file).context("Reading file failed")?;
    let song = decode_bytes(&bytes).context("Decoding song failed")?;
    let saved_bytes =
        save_to_bytes(&song, output_format.into()).context("Reencoding song failed")?;
    fs::write(output_file, saved_bytes)
        .with_context(|| format!("Failed while writing {} to disk", output_file.display()))?;
    Ok(())
}

const WAV_SPEC: hound::WavSpec = hound::WavSpec {
    channels: 2,
    sample_rate: 48000,
    bits_per_sample: 16,
    sample_format: hound::SampleFormat::Int,
};

const BUFFER_LENGTH: usize = 1 << 11;
const TARGET_PEAK: f32 = 0.891_250_94;

trait F32SampleToI16 {
    fn to_i16_sample_with_scalar(&self, scalar: f32) -> i16;
}

impl F32SampleToI16 for f32 {
    #[allow(clippy::cast_possible_truncation, clippy::as_conversions)]
    fn to_i16_sample_with_scalar(&self, scalar: f32) -> i16 {
        (*self * Self::from(i16::MAX) * scalar) as i16
    }
}

trait ToU64 {
    fn to_u64(&self) -> u64;
}

impl ToU64 for usize {
    #[allow(clippy::as_conversions)]
    fn to_u64(&self) -> u64 {
        *self as u64
    }
}
