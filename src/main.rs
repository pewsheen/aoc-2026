use std::fs;
use std::path::PathBuf;
use std::process;

use clap::Parser;

mod days;

#[derive(Parser, Debug)]
#[command(name = "aoc-2026", about = "Advent of Code 2026 solutions")]
struct Cli {
    /// Which day to run
    #[arg(short, long, value_parser = clap::value_parser!(u8).range(1..=25))]
    day: u8,

    /// Run using example input from examples/ instead of puzzle input from inputs/
    #[arg(short, long)]
    example: bool,
}

fn input_path(day: u8, example: bool) -> PathBuf {
    let dir = if example { "examples" } else { "inputs" };
    PathBuf::from(format!("{dir}/day{day:02}.txt"))
}

fn main() {
    let cli = Cli::parse();
    let path = input_path(cli.day, cli.example);

    let input = match fs::read_to_string(&path) {
        Ok(content) => content,
        Err(err) => {
            eprintln!("Error: failed to read input file '{}': {err}", path.display());
            process::exit(1);
        }
    };

    let mode = if cli.example { "example" } else { "input" };
    println!("=== Day {:02} ({mode}: {}) ===", cli.day, path.display());

    if let Err(err) = days::run(cli.day, &input) {
        eprintln!("Error: {err}");
        process::exit(1);
    }
}
