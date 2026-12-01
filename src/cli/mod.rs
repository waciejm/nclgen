use std::path::PathBuf;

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
        match self.subcommand {
            Subcommand::Generate(generate) => generate.exec(self.project),
            Subcommand::Check(check) => check.exec(self.project),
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
