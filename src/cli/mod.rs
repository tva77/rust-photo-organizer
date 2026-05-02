#![forbid(unsafe_code)]

pub mod info;
pub mod preset;
pub mod run;

use clap::{Parser, Subcommand};
use crate::error::ForgError;

#[derive(Parser)]
#[command(name = "forg")]
#[command(about = "File organizer CLI - rename and move photos by EXIF metadata", long_about = None)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Subcommand)]
pub enum Commands {
    Run {
        source: String,
        #[arg(short, long)]
        dest: Option<String>,
        #[arg(short, long)]
        pattern: Option<String>,
        #[arg(long)]
        folder: Option<String>,
        #[arg(long)]
        preset: Option<String>,
        #[arg(long)]
        dry_run: bool,
        #[arg(short, long)]
        recursive: bool,
        #[arg(long)]
        copy: bool,
        #[arg(long)]
        on_conflict: Option<String>,
        #[arg(long)]
        threads: Option<usize>,
        #[arg(long, value_name = "N", help = "Max concurrent file I/O operations (default: 4)")]
        io_concurrency: Option<usize>,
        #[arg(long, value_name = "N", help = "Files per processing chunk (default: 1000)")]
        chunk_size: Option<usize>,
        #[arg(long)]
        undo_log: Option<String>,
        #[arg(long)]
        no_progress: bool,
    },
    Info {
        file: String,
        #[arg(long)]
        output: Option<String>,
    },
    Undo {
        #[arg(long)]
        undo_log: Option<String>,
        #[arg(long)]
        dry_run: bool,
        #[arg(long)]
        output: Option<String>,
    },
    Preset {
        #[command(subcommand)]
        subcommand: PresetCommands,
    },
}

#[derive(Subcommand)]
pub enum PresetCommands {
    Save {
        name: String,
        #[arg(long)]
        pattern: Option<String>,
        #[arg(long)]
        folder: Option<String>,
        #[arg(long)]
        dest: Option<String>,
        #[arg(long)]
        on_conflict: Option<String>,
    },
    List,
    Show {
        name: String,
    },
    Export {
        name: String,
    },
    Import {
        file: String,
    },
    Delete {
        name: String,
    },
}

pub async fn run(cli: Cli) -> Result<(), ForgError> {
    match cli.command {
        Commands::Run {
            source,
            dest,
            pattern,
            folder,
            preset,
            dry_run,
            recursive,
            copy,
            on_conflict,
            threads,
            io_concurrency,
            chunk_size,
            undo_log,
            no_progress,
        } => {
            run::handle_run(
                source,
                dest,
                pattern,
                folder,
                preset,
                dry_run,
                recursive,
                copy,
                on_conflict,
                threads,
                io_concurrency,
                chunk_size,
                undo_log,
                no_progress,
            ).await
        }
        Commands::Info { file, output } => {
            info::handle_info(file, output)
        }
        Commands::Undo { .. } => {
            // TODO: Implement undo command
            Err(ForgError::Fatal("Undo command not yet implemented".to_string()))
        }
        Commands::Preset { subcommand } => match subcommand {
            PresetCommands::Save {
                name,
                pattern,
                folder,
                dest,
                on_conflict,
            } => preset::handle_save(name, pattern, folder, dest, on_conflict),
            PresetCommands::List => preset::handle_list(),
            PresetCommands::Show { name } => preset::handle_show(name),
            PresetCommands::Export { name } => preset::handle_export(name),
            PresetCommands::Import { file } => preset::handle_import(file),
            PresetCommands::Delete { name } => preset::handle_delete(name),
        },
    }
}
