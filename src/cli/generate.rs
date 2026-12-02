use std::path::PathBuf;

use anyhow::Context;

use crate::project::Project;

#[derive(Debug, clap::Args)]
pub struct GenerateCommand {
    #[arg(long)]
    preview: bool,
    /// Targets to generate. Will generate all targets if empty.
    #[arg()]
    targets: Vec<String>,
}

impl GenerateCommand {
    pub fn exec(
        self,
        project: Option<PathBuf>,
        thread_pool: rayon::ThreadPool,
    ) -> anyhow::Result<()> {
        let targets_filter = if self.targets.is_empty() {
            None
        } else {
            Some(self.targets.into_iter().collect())
        };
        let outputs = Project::resolve(project, targets_filter.as_ref())
            .context("failed to resolve project")?
            .build_outputs(&thread_pool)
            .context("failed to build project outputs")?;
        if self.preview {
            outputs.print();
        } else {
            outputs.write().context("failed to write outputs")?;
        }
        Ok(())
    }
}
