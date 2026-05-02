#![forbid(unsafe_code)]

mod cli;
mod config;
mod error;
mod metadata;
mod output;
mod pattern;
mod pipeline;
mod preset;
mod progress;
mod undo;

#[cfg(feature = "video")]
mod video;

use clap::Parser;
use cli::Cli;

#[tokio::main]
async fn main() {
    let cli = Cli::parse();
    
    if let Err(e) = cli::run(cli).await {
        eprintln!("Error: {}", e);
        std::process::exit(e.exit_code());
    }
}
