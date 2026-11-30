use anyhow::{Context, Error};
use clap::{Parser, Subcommand};
use std::{fs, path::PathBuf};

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
    let bytes = fs::read(file).with_context(|| format!("Couldn't read {}", file.display()))?;
    let song = rnb_core::nbs::load_from_bytes(&bytes).with_context(|| "Song decoding failed")?;
    println!("Song name is \"{}\"", song.metadata.name);
    let _ = rnb_audio::SoundCache::new(&song.instruments);
    Ok(())
}
