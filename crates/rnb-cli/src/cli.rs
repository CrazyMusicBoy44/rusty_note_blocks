use std::path::PathBuf;
use clap::{Parser, Subcommand};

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
}
