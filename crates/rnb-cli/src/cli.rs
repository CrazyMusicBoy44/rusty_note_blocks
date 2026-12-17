use clap::{Parser, Subcommand, ValueEnum};
use rnb_core::FileFormat;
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

impl From<Format> for FileFormat {
    fn from(value: Format) -> Self {
        match value {
            Format::Rnbf => Self::Rnbf,
            Format::Nbs => Self::Nbs,
        }
    }
}

pub const fn format_extensions(format: Format) -> &'static str {
    match format {
        Format::Rnbf => "rnbf",
        Format::Nbs => "nbs",
    }
}
