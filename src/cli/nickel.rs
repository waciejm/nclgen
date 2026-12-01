use std::{collections::BTreeSet, ffi::OsString, io::Write, path::PathBuf};

use anyhow::Context;

use crate::project::Project;

#[derive(Debug, clap::Args)]
pub(crate) struct NickelCommand {
    /// Nickel subcommand to execute.
    subcommand: String,
    /// Target used to provide arguments to the nickel command.
    target: String,
    /// Additional arguments passed to the nickel command.
    args: Vec<OsString>,
}

impl NickelCommand {
    pub(crate) fn exec(self, project: Option<PathBuf>) -> anyhow::Result<()> {
        let project = Project::resolve(project, Some(&BTreeSet::from([self.target.clone()])))
            .context("failed to resolve project")?;
        let output = project.exec_nickel(&self.target, &self.subcommand, &self.args)?;
        std::io::stdout()
            .write_all(&output)
            .context("failed to write to stdout")?;
        Ok(())
    }
}
