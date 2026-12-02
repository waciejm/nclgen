use std::path::PathBuf;

use anyhow::Context;

mod check;
mod generate;
mod imports;
mod nickel;
mod targets;

/// Module-based resource generation with Nickel.
#[derive(Debug, clap::Parser)]
#[command(version)]
pub struct Cli {
    /// Path to `nclgen` project root.
    ///
    /// If not specified `nclgen` will search the current and then parent directories
    /// until it finds a directory containing a `ncl.gen` subdirectory.
    #[arg(long, short = 'p', global = true)]
    project: Option<PathBuf>,

    /// Number of parallel jobs, defaults to # of CPUs.
    ///
    /// Values below 0 mean number of available CPUs plus the provided value.
    #[arg(long, short = 'j', global = true, default_value_t = 0)]
    jobs: isize,

    /// Increase logging verbosity.
    #[arg(long, short = 'v', global = true, action = clap::ArgAction::Count)]
    verbose: u8,

    /// Decrease logging verbosity.
    #[arg(long, short = 'q', global = true, action = clap::ArgAction::Count)]
    quiet: u8,

    #[command(subcommand)]
    subcommand: Subcommand,
}

#[derive(Debug, clap::Subcommand)]
pub enum Subcommand {
    /// Generate resources.
    Generate(generate::GenerateCommand),
    /// Check if generated resources and are up-to-date.
    Check(check::CheckCommand),
    /// Print a colon-separated list of import directories.
    Imports(imports::ImportsCommand),
    // Print a list of available targets.
    Targets(targets::TargetsCommand),
    /// Run a Nickel command with arguments provided by a target's config.
    Nickel(nickel::NickelCommand),
}

impl Cli {
    pub fn exec(self) -> anyhow::Result<()> {
        let build_thread_pool = || build_thread_pool(self.jobs);
        match self.subcommand {
            Subcommand::Generate(generate) => generate.exec(self.project, build_thread_pool()?),
            Subcommand::Check(check) => check.exec(self.project, build_thread_pool()?),
            Subcommand::Imports(imports) => imports.exec(self.project),
            Subcommand::Targets(targets) => targets.exec(self.project),
            Subcommand::Nickel(nickel) => nickel.exec(self.project),
        }
    }

    pub fn log_level(&self) -> tracing::Level {
        use tracing::Level;
        match i16::from(self.verbose).saturating_sub(i16::from(self.quiet)) {
            ..=-2 => Level::ERROR,
            -1 => Level::WARN,
            0 => Level::INFO,
            1 => Level::DEBUG,
            2.. => Level::TRACE,
        }
    }
}

fn build_thread_pool(jobs: isize) -> anyhow::Result<rayon::ThreadPool> {
    let num_threads: usize = match jobs {
        positive @ 1.. => positive as usize,
        below_zero @ ..=0 => {
            let available = match std::thread::available_parallelism() {
                Ok(non_zero) => non_zero.get(),
                Err(error) => {
                    tracing::warn!(
                        error = &error as &(dyn std::error::Error + Send + Sync),
                        "could not determine the number of available CPUs, using 1 thread",
                    );
                    1
                }
            };
            available.saturating_add_signed(below_zero).max(1)
        }
    };
    assert!(num_threads > 0);

    tracing::debug!(num_threads, "starting thread pool");
    rayon::ThreadPoolBuilder::new()
        .num_threads(num_threads)
        .build()
        .context("failed to initialize thread pool")
}
