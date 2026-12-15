mod cli;
use crate::cli::{Action, Cli, Format};
use anyhow::{Context, Error};
use clap::Parser;
use hound::WavWriter;
use indicatif::{ProgressBar, ProgressStyle};
use rayon::prelude::*;
use rnb_audio::Mixer;
use std::{fs, path::PathBuf};

fn main() -> Result<(), Error> {
    let cli = Cli::parse();

    match cli.action {
        Action::Render { file, output_file } => {
            if let Some(output_pathbuf) = output_file {
                println!("{}", output_pathbuf.display());
            }

            let path = file.unwrap_or_else(|| PathBuf::from("."));
            match () {
                () if path.is_file() => render_file(&path),
                () if path.is_dir() => {
                    for sub_entry in
                        fs::read_dir(path).with_context(|| "directory could not be read")?
                    {
                        let sub_path_maybe = sub_entry.map(|entry| entry.path());
                        if let Ok(sub_path) = sub_path_maybe
                            && sub_path.is_file()
                            && sub_path
                                .extension()
                                .is_some_and(|ext| ext.to_str() == Some("nbs"))
                        {
                            render_file(&sub_path)?;
                        }
                    }
                    Ok(())
                }
                () => Err(Error::msg("Path invalid?")),
            }
        }
        Action::Convert {
            file,
            output_file: opt_output_file,
            format: opt_format,
        } => {
            let input_format = if file.extension().and_then(|os_str| os_str.to_str()) == Some("rnbf") {
                Format::Nbs
            } else {
                Format::Rnbf
            };
            let output_format = opt_format.unwrap_or_else(|| {
                opt_output_file.as_ref().map_or_else(
                    || {
                        match input_format {
                            Format::Nbs => Format::Rnbf,
                            Format::Rnbf => Format::Nbs,
                        }
                    },
                    |output_file| {
                        if output_file.extension().and_then(|os_str| os_str.to_str()) == Some("nbs")
                        {
                            Format::Nbs
                        } else {
                            Format::Rnbf
                        }
                    },
                )
            });
            let output_file = opt_output_file.unwrap_or_else(|| match output_format {
                Format::Rnbf => file.with_extension("rnbf"),
                Format::Nbs => file.with_extension("nbs"),
            });
            convert_file_to_format(file, output_file, input_format, output_format)
        }
    }
}

fn render_file(file: &PathBuf) -> Result<(), Error> {
    let bytes = fs::read(file).with_context(|| format!("Couldn't read {}", file.display()))?;
    let song = rnb_core::nbs::load_from_bytes(&bytes).with_context(|| "Song decoding failed")?;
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

    let mut writer =
        WavWriter::create(new_file.clone(), WAV_SPEC).with_context(|| "Couldn't write file")?;

    let chunks: Vec<Vec<f32>> = (0..=(mixer.length_in_samples() / BUFFER_LENGTH))
        .into_par_iter()
        .map(|i| {
            let mut samples = vec![0.0; BUFFER_LENGTH * 2];
            mixer.fill_samples_at_offset(i.saturating_mul(BUFFER_LENGTH), &mut samples);
            progress_bar.inc(BUFFER_LENGTH.to_u64());
            samples
        })
        .collect();

    progress_bar.finish_and_clear();

    let progress_bar_2 = ProgressBar::new(mixer.length_in_samples().to_u64())
        .with_style(
            ProgressStyle::with_template("{wide_bar} {percent}% {msg}")
                .unwrap_or_else(|_| ProgressStyle::default_bar()),
        )
        .with_message(format!("Writing to {}", new_file.display()));

    for samples in chunks {
        for sample in samples {
            writer
                .write_sample(sample.to_i16_sample())
                .with_context(|| "Sample failed to write")?;
        }
        progress_bar_2.inc(BUFFER_LENGTH.to_u64());
    }

    progress_bar_2.finish_and_clear();

    writer
        .finalize()
        .with_context(|| "Finalizing file failed")?;

    println!("Successfully wrote {}", new_file.display());

    Ok(())
}

fn convert_file_to_format(
    file: PathBuf,
    output_file: PathBuf,
    input_format: Format,
    output_format: Format,
) -> Result<(), Error> {
    println!("{}", file.display());
    println!("{}", output_file.display());
    println!("{input_format:?}");
    println!("{output_format:?}");
    let bytes = fs::read(file).context("Reading file failed")?;
    // let song = match format 
    Ok(())
}

const WAV_SPEC: hound::WavSpec = hound::WavSpec {
    channels: 2,
    sample_rate: 48000,
    bits_per_sample: 16,
    sample_format: hound::SampleFormat::Int,
};

const BUFFER_LENGTH: usize = 1 << 11;

trait F32SampleToI16 {
    fn to_i16_sample(&self) -> i16;
}

impl F32SampleToI16 for f32 {
    #[allow(clippy::cast_possible_truncation, clippy::as_conversions)]
    fn to_i16_sample(&self) -> i16 {
        (*self * Self::from(i16::MAX)) as i16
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
