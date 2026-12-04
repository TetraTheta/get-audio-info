use clap::{Parser, Subcommand};
use std::path::PathBuf;
use std::process;

mod audio;
mod commands;

use commands::{length, tag};

#[derive(Parser)]
#[command(version, about = "Prints information about an audio file.", long_about = None)]
struct Args {
  #[command(subcommand)]
  command: Command,
}

#[derive(Subcommand)]
enum Command {
  /// Print the duration of an audio file
  Length {
    /// Target audio file
    file: PathBuf,
    /// Use fast duration calculation
    #[arg(long)]
    fast: bool,
    /// Select an audio track by its zero-based index (0 selects the default track)
    #[arg(short, long, default_value_t = 0)]
    track: usize,
    /// Output duration in JSON format
    #[arg(short, long)]
    json: bool,
  },
  /// Print the tags of an audio file
  Tag {
    /// Target audio file
    file: PathBuf,
    /// Select an audio track by its zero-based index (0 selects the default track)
    #[arg(short, long, default_value_t = 0)]
    track: usize,
    /// Output tags in JSON format
    #[arg(short, long)]
    json: bool,
  },
}

fn main() {
  let args = Args::parse();

  let result = match args.command {
    Command::Length { file, json, fast, track } => length::run(&file, json, fast, track),
    Command::Tag { file, json, track } => tag::run(&file, json, track),
  };

  if let Err(err) = result {
    eprintln!("\x1b[31mERROR\x1b[0m {}", err);
    process::exit(1);
  }
}
