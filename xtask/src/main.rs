//! Rheo's task runner (RQ-27): `cargo xtask <command>`.

use clap::{Parser, Subcommand};

mod bench;
mod build;
mod catalogue;
mod check;
mod ci;
mod generate;
mod godot;
mod gpu_test;
mod hash;
mod hooks;
mod locked;
mod new_example;
mod ovcd_dump;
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
    /// Run nextest, doctests and `rheo_itest`.
    Test,
    /// Run the windowed kernel and image tests (run under `locked gpu`).
    GpuTest {
        /// Suites, comma-separated: kernels, driver, images.
        #[arg(long, default_value = "kernels,images")]
        suite: String,
        /// Godot's render thread mode (default: the project's). The driver suite runs under both.
        #[arg(long, value_enum)]
        render_thread: Option<gpu_test::RenderThread>,
        /// The rendering driver (default: metal on macOS, d3d12 on Windows, vulkan on Linux).
        #[arg(long, value_enum)]
        driver: Option<gpu_test::Driver>,
        /// Overwrite the reference images of this back end with fresh captures.
        #[arg(long)]
        bless: bool,
        /// The JSON report path (default: $TMPDIR/rheo-gpu/<time>-<suites>.json).
        #[arg(long)]
        out: Option<std::path::PathBuf>,
    },
    /// Run GPU cost runs (run under `locked gpu`), or the CPU benches with `--cpu`.
    Bench {
        /// Run the divan and criterion benches instead of the GPU cost run.
        #[arg(long)]
        cpu: bool,
        /// The rendering driver (default: the host's, except on macOS, where it is vulkan, i.e.
        /// `MoltenVK`, until Godot 4.8: 4.7.2's Metal driver has no GPU timestamps).
        #[arg(long, value_enum)]
        driver: Option<gpu_test::Driver>,
        /// Frames measured per repeat.
        #[arg(long, default_value_t = 300)]
        frames: u32,
        /// Frames run before measuring.
        #[arg(long, default_value_t = 60)]
        warmup: u32,
        /// Repeats of the measurement.
        #[arg(long, default_value_t = 3)]
        repeats: u32,
        /// A scene to measure (every `rheo:<group>:begin/end` timestamp pair it captures)
        /// instead of the bench's own kernel.
        #[arg(long, conflicts_with = "example")]
        scene: Option<String>,
        /// An example to measure, such as EX-105: its scene, and for a **cost** example the
        /// budget of `--tier` from its docs page.
        #[arg(long)]
        example: Option<String>,
        /// The quality tier of `--example` (default: medium).
        #[arg(long, requires = "example", conflicts_with = "scene", value_parser = ["low", "medium", "high", "very_high", "ultra"])]
        tier: Option<String>,
        /// The JSON report path (default: $TMPDIR/rheo-gpu/<time>-cost.json).
        #[arg(long)]
        out: Option<std::path::PathBuf>,
    },
    /// Recompute the VERSION tree hash and write addons/rheo/VERSION.
    Hash {
        /// Compare VERSION with a fresh computation instead of writing it.
        #[arg(long)]
        check: bool,
    },
    /// Run Rheo's own checks: modules, names, references, size, crates, examples (or one, or
    /// `all`).
    Check {
        /// One check, or `all` for these plus fmt, clippy, deny and gdtoolkit.
        which: Option<check::Which>,
    },
    /// The steps CI runs, the timing audit and the manual runs (RQ-72).
    Ci {
        #[command(subcommand)]
        job: ci::Job,
    },
    /// Install the versioned git hooks, or with `pre-push` run that hook's checks (RQ-73).
    Hooks {
        #[command(subcommand)]
        action: Option<hooks::Action>,
    },
    /// Generate committed assets.
    Gen,
    /// Scaffold an example scene and its docs page.
    NewExample {
        /// The catalogue id, such as EX-102.
        id: String,
        /// The scene's file name after the number (default: from the catalogue name).
        #[arg(long)]
        slug: Option<String>,
    },
    /// Print an `.ovcd` file as text for reviews and diffs.
    OvcdDump {
        /// The file.
        file: std::path::PathBuf,
    },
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
        Command::Ci { job } => ci::run(&root, job),
        Command::Hooks { action } => hooks::run(&root, action),
        Command::GpuTest {
            suite,
            render_thread,
            driver,
            bless,
            out,
        } => gpu_test::run(
            &root,
            &gpu_test::Options {
                suites: suite,
                driver,
                bless,
                out,
                render_thread,
                extra: Vec::new(),
                command: typed_command(),
            },
        ),
        Command::Bench {
            cpu,
            driver,
            frames,
            warmup,
            repeats,
            scene,
            example,
            tier,
            out,
        } => bench::target(&root, scene, example.as_deref(), tier.as_deref()).and_then(|target| {
            bench::run(
                &root,
                cpu,
                &gpu_test::Options {
                    suites: "cost".to_owned(),
                    driver,
                    bless: false,
                    out,
                    render_thread: None,
                    extra: vec![
                        format!("--frames={frames}"),
                        format!("--warmup={warmup}"),
                        format!("--repeats={repeats}"),
                    ]
                    .into_iter()
                    .chain(target)
                    .collect(),
                    command: typed_command(),
                },
            )
        }),
        Command::NewExample { id, slug } => new_example::run(&root, &id, slug.as_deref()),
        Command::OvcdDump { file } => ovcd_dump::run(&file),
        Command::Test | Command::Gen => {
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

/// The command as typed, `cargo xtask ...`, for evidence rows.
fn typed_command() -> String {
    let args: Vec<String> = std::env::args().skip(1).collect();
    format!("cargo xtask {}", args.join(" "))
}
