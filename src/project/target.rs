use std::{
    collections::{BTreeMap, BTreeSet},
    ffi::OsStr,
    path::{Path, PathBuf},
    rc::Rc,
};

use anyhow::{self, Context};

use crate::{
    external::nickel,
    project::{config::ConfigTarget, outputs::TargetOutputs},
};

#[derive(Debug)]
pub struct ProjectTarget {
    common_inputs: Rc<BTreeSet<PathBuf>>,
    import_dirs: Rc<BTreeSet<PathBuf>>,
    apply_contracts: Rc<BTreeSet<PathBuf>>,
    inputs: BTreeSet<PathBuf>,
    outputs_field: Option<String>,
    outputs_dir: PathBuf,
}

impl ProjectTarget {
    pub fn resolve(
        project_root: &Path,
        common_inputs: Rc<BTreeSet<PathBuf>>,
        import_dirs: Rc<BTreeSet<PathBuf>>,
        apply_contracts: Rc<BTreeSet<PathBuf>>,
        config: &ConfigTarget,
    ) -> anyhow::Result<Self> {
        let initial_current_dir = std::env::current_dir().context("failed to get current dir")?;
        std::env::set_current_dir(project_root).with_context(|| {
            format!(
                "failed to change current dir to project root: {:?}",
                project_root
            )
        })?;
        let restore_current_dir_guard = scopeguard::guard((), |()| {
            let _ = std::env::set_current_dir(&initial_current_dir);
        });

        let inputs = super::resolve_file_patterns(&config.inputs, &config.inputs_exclude)
            .context("failed to resolve inputs")?;

        drop(restore_current_dir_guard);

        Ok(Self {
            common_inputs,
            import_dirs,
            apply_contracts,
            inputs,
            outputs_field: if config.outputs_field.is_empty() {
                None
            } else {
                Some(config.outputs_field.clone())
            },
            outputs_dir: project_root.join(&config.outputs_dir),
        })
    }

    pub fn build_outputs(&self) -> anyhow::Result<TargetOutputs> {
        let nickel_export_output = nickel::exec(
            "export",
            self.import_dirs.iter(),
            self.get_inputs(),
            self.apply_contracts.iter(),
            self.outputs_field.as_deref(),
            [] as [&OsStr; 0],
        )
        .context("failed to generate outputs with nickel export")?;
        let raw_outputs = serde_json::from_slice::<BTreeMap<PathBuf, String>>(
            &nickel_export_output,
        )
        .context(
            "failed to parse nickel export output, expecting a record of strings ({ _ | String })",
        )?;
        let outputs = TargetOutputs::build(self.outputs_dir.clone(), raw_outputs)
            .context("failed to build target outputs")?;
        Ok(outputs)
    }

    pub(crate) fn exec_nickel(
        &self,
        subcommand: &str,
        args: &[impl AsRef<OsStr>],
    ) -> anyhow::Result<Vec<u8>> {
        nickel::exec(
            subcommand,
            self.import_dirs.iter(),
            self.get_inputs(),
            self.apply_contracts.iter(),
            None,
            args,
        )
    }

    pub fn debug_eval(&self, field: Option<&str>) -> anyhow::Result<String> {
        let output = nickel::exec(
            "eval",
            self.import_dirs.iter(),
            self.get_inputs(),
            [] as [&Path; 0],
            field,
            [] as [&OsStr; 0],
        )
        .context("debug evaluation failed")?;
        Ok(String::from_utf8_lossy(&output).into_owned())
    }

    fn get_inputs(&self) -> impl Iterator<Item = &PathBuf> {
        self.common_inputs.iter().chain(&self.inputs)
    }
}
