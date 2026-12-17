//! `cargo 4rust`: the 4rust host tool (directive §10).
//!
//! P0 implements `doctor` and `build`. Exit codes follow §10.2:
//! 0 success, 1 a problem was found, 2 usage error, 3 environment or
//! toolchain error, 4 internal error.

// ADR-4R-012: x86-64 Linux is the only supported host.
#[cfg(not(all(target_os = "linux", target_arch = "x86_64")))]
compile_error!("cargo-4rust supports only x86-64 Linux hosts (ADR-4R-012)");

mod build;
mod doctor;
mod env;
mod exit;
mod manifest;
mod stubs;

use clap::{Parser, Subcommand};
use exit::Failure;
use std::path::PathBuf;
use std::process::ExitCode;

/// Cargo passes the subcommand name as the first argument.
#[derive(Parser)]
#[command(name = "cargo", bin_name = "cargo")]
enum Cargo {
    #[command(name = "4rust", version, about = "Native Rust for PlayStation 4")]
    FourRust(Cli),
}

#[derive(clap::Args)]
struct Cli {
    /// 4rust installation root (defaults to $FOURRUST_HOME, then the nearest
    /// ancestor of the current directory holding targets/x86_64-sony-ps4.json).
    #[arg(long, global = true)]
    home: Option<PathBuf>,

    /// Output format.
    #[arg(long, global = true, value_enum, default_value_t = Format::Human)]
    format: Format,

    #[command(subcommand)]
    command: Command,
}

#[derive(Clone, Copy, PartialEq, Eq, clap::ValueEnum)]
enum Format {
    Human,
    Json,
}

#[derive(Subcommand)]
enum Command {
    /// Check the toolchain and write toolchain.lock.
    Doctor {
        /// Verify against the existing toolchain.lock instead of rewriting it.
        #[arg(long)]
        locked: bool,
    },
    /// Cross-build a console package to an ELF and a fake-signed eboot.bin.
    Build {
        /// Console workspace manifest.
        #[arg(long, default_value = "Cargo.toml")]
        manifest_path: PathBuf,
        /// Package to build.
        #[arg(short, long)]
        package: String,
        /// Build with the release profile.
        #[arg(long)]
        release: bool,
    },
}

fn main() -> ExitCode {
    let Cargo::FourRust(cli) = Cargo::parse();
    let result = run(cli);
    match result {
        Ok(code) => code,
        Err(failure) => {
            eprintln!("error: {:#}", failure.error);
            ExitCode::from(failure.code as u8)
        }
    }
}

fn run(cli: Cli) -> Result<ExitCode, Failure> {
    let home = env::resolve_home(cli.home.as_deref())?;
    match cli.command {
        Command::Doctor { locked } => doctor::run(&home, cli.format, locked),
        Command::Build {
            manifest_path,
            package,
            release,
        } => build::run(&home, cli.format, &manifest_path, &package, release),
    }
}
