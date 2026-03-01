//! MWire - Magenta Wire Format CLI Tools

mod encode;
mod decode;
mod inspect;
mod stress_test;
mod verify;
mod benchmark;
mod stats;
mod schema;

use clap::{Parser, Subcommand};
use anyhow::Result;

#[derive(Parser)]
#[command(name = "mwire")]
#[command(about = "MWire - High-performance schema-agnostic data format CLI", long_about = None)]
#[command(version)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Encode JSON telemetry to MTF binary format
    Encode {
        /// Input JSON file
        #[arg(short, long)]
        input: String,

        /// Output MTF file
        #[arg(short, long)]
        output: String,

        /// Enable LZ4 compression
        #[arg(long)]
        compress: bool,
    },

    /// Decode MTF binary to JSON
    Decode {
        /// Input MTF file
        #[arg(short, long)]
        input: String,

        /// Output JSON file
        #[arg(short, long)]
        output: String,

        /// Pretty-print JSON output
        #[arg(long)]
        pretty: bool,
    },

    /// Inspect MTF binary file
    Inspect {
        /// Input MTF file to inspect
        file: String,

        /// Show detailed field information
        #[arg(long)]
        verbose: bool,

        /// First packet to display (1-indexed, for framed streams)
        #[arg(long, default_value = "1")]
        first: usize,

        /// Last packet to display (for framed streams, 0 = show all)
        #[arg(long, default_value = "3")]
        last: usize,

        /// Show all packets with full details
        #[arg(long)]
        show_all: bool,
    },

    /// Stress test encoding/decoding performance
    StressTest {
        /// Number of iterations
        #[arg(short, long, default_value = "10000")]
        count: usize,

        /// Enable delta encoding
        #[arg(long)]
        delta: bool,

        /// Enable compression
        #[arg(long)]
        compress: bool,
    },

    /// Verify round-trip encode/decode integrity
    Verify {
        /// Input file (.json or .mtf)
        input: String,

        /// Strict verification against source file
        #[arg(long)]
        strict: bool,

        /// Source file for reconciling (.json)
        #[arg(short, long)]
        source: Option<String>,
    },

    /// Benchmark encoding/decoding performance
    Benchmark {
        /// Input file (.json or .mtf)
        input: String,

        /// Number of iterations
        #[arg(short = 'n', long, default_value = "1000")]
        iterations: usize,

        /// Enable compression for encoding
        #[arg(long)]
        compress: bool,

        /// Output results as JSON
        #[arg(long)]
        json: bool,
    },

    /// Show statistics for MTF file or dataset
    Stats {
        /// Input MTF file
        file: String,

        /// Output as JSON
        #[arg(long)]
        json: bool,
    },
}

fn main() -> Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Commands::Encode {
            input,
            output,
            compress,
        } => encode::run(&input, &output, compress),

        Commands::Decode {
            input,
            output,
            pretty,
        } => decode::run(&input, &output, pretty),

        Commands::Inspect { file, verbose, first, last, show_all } => {
            inspect::run(&file, verbose, first, last, show_all)
        }

        Commands::StressTest {
            count,
            delta,
            compress,
        } => stress_test::run(count, delta, compress),

        Commands::Verify { input, strict, source } => verify::run(&input, strict, source),

        Commands::Benchmark { input, iterations, compress, json } => {
            benchmark::run(&input, iterations, compress, json)
        }

        Commands::Stats { file, json } => stats::run(&file, json),
    }
}
