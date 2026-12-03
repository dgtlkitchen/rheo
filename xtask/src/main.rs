//! Rheo's task runner (RQ-27): `cargo xtask <command>`.

use clap::{Parser, Subcommand};

mod bench;
mod build;
mod check;
mod generate;
mod godot;
mod gpu_test;
mod hash;
mod locked;
mod new_example;
mod package;
mod test;

/// `cargo xtask <command>`.
#[derive(Parser)]
#[command(name = "xtask", about = "Rheo's task runner")]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

/// The commands. Each is filled in by the task named in `repository_layout.md`.
#[derive(Subcommand)]
enum Command {
    /// Build the host library into addons/rheo/bin/.
    Build {
        /// Build with the release profile.
        #[arg(long)]
        release: bool,
        /// macOS only: build arm64 and `x86_64` and join them into one library (RQ-17).
        #[arg(long)]
        universal: bool,
    },
    /// Build this platform's release libraries, or with `--from` pack the release zip.
    Package {
        /// A folder with `release/` and `debug/` libraries of all platforms: write the zip.
        #[arg(long)]
        from: Option<std::path::PathBuf>,
    },
    /// Run nextest, doctests, `GdUnit4` and `rheo_itest`.
    Test,
    /// Run the windowed kernel and image tests.
    GpuTest,
    /// Run CPU benches and GPU cost runs.
    Bench,
    /// Recompute the VERSION tree hash and write addons/rheo/VERSION.
    Hash {
        /// Compare VERSION with a fresh computation instead of writing it.
        #[arg(long)]
        check: bool,
    },
    /// Run Rheo's own checks: modules, names, references, size, crates (or one, or `all`).
    Check {
        /// One check, or `all` for these plus fmt, clippy, deny and gdtoolkit.
        which: Option<check::Which>,
    },
    /// Generate committed assets.
    Gen,
    /// Scaffold an example scene and its docs page.
    NewExample,
    /// Run a command while holding a named lock: `cargo xtask locked godot -- godot --headless ...`.
    Locked {
        /// The lock name: godot, gpu or build.
        name: String,
        /// The command and its arguments, after `--`.
        #[arg(last = true, required = true)]
        command: Vec<String>,
    },
}

fn main() -> std::process::ExitCode {
    let cli = Cli::parse();
    if let Command::Locked { name, command } = &cli.command {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
        return match locked::run(&root, name, command) {
            Ok(code) => std::process::ExitCode::from(u8::try_from(code).unwrap_or(1)),
            Err(message) => {
                eprintln!("xtask: {message}");
                std::process::ExitCode::FAILURE
            }
        };
    }
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let result = match cli.command {
        Command::Build { release, universal } => build::run(release, universal),
        Command::Hash { check } => hash::run(&root, check),
        Command::Package { from } => package::run(&root, from.as_deref()),
        Command::Check { which } => check::run(&root, which),
        Command::Test | Command::GpuTest | Command::Bench | Command::Gen | Command::NewExample => {
            Err("not implemented yet; see docs/plans/repository_layout.md".to_owned())
        }
        Command::Locked { .. } => unreachable!("handled above"),
    };
    match result {
        Ok(()) => std::process::ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("xtask: {message}");
            std::process::ExitCode::FAILURE
        }
    }
}
