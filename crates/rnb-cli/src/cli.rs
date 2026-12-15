use clap::{Parser, Subcommand, ValueEnum};
use std::path::PathBuf;

#[derive(Parser)]
pub struct Cli {
    #[command(subcommand)]
    pub action: Action,
}

#[derive(Subcommand)]
pub enum Action {
    Render {
        file: Option<PathBuf>,

        #[arg(long, short)]
        output_file: Option<PathBuf>,
    },
    Convert {
        file: PathBuf,

        #[arg(long, short)]
        output_file: Option<PathBuf>,

        #[arg(long, short, ignore_case = true)]
        format: Option<Format>,
    },
}

#[derive(ValueEnum, Clone, Copy, Debug)]
pub enum Format {
    Nbs,
    Rnbf,
}

pub const fn format_extensions(format: Format) -> &'static str {
    match format {
        Format::Rnbf => "rnbf",
        Format::Nbs => "nbs",
    }
}
