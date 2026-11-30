use std::path::PathBuf;

use clap::{Parser, Subcommand};

fn main() {
    let cli = Cli::parse();

    match cli.action {
        Action::Render { file } => render_file(file),
    }
}

#[derive(Parser)]
struct Cli {
    #[command(subcommand)]
    action: Action,
}


#[derive(Subcommand)]
enum Action {
    Render {
        file: PathBuf,
    },
}

fn render_file(file: PathBuf) {
}
