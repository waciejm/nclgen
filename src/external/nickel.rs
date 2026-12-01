use std::{
    ffi::{OsStr, OsString},
    path::Path,
    process::{Command, Stdio},
};

use anyhow::Context;

pub(crate) fn exec(
    subcommand: &str,
    import_paths: impl IntoIterator<Item = impl AsRef<Path>>,
    inputs: impl IntoIterator<Item = impl AsRef<Path>>,
    apply_contracts: impl IntoIterator<Item = impl AsRef<Path>>,
    field: Option<&str>,
    extra_args: impl IntoIterator<Item = impl AsRef<OsStr>>,
) -> anyhow::Result<Vec<u8>> {
    let mut command = Command::new(nickel_cmd());
    command.arg(subcommand);

    for import_path in import_paths {
        command.arg("--import-path").arg(import_path.as_ref());
    }

    for apply_contract in apply_contracts {
        command.arg("--apply-contract").arg(apply_contract.as_ref());
    }

    if let Some(field) = field {
        command.arg("--field").arg(field);
    }

    for input in inputs {
        command.arg(input.as_ref());
    }

    // extra_args added last. Even if it contains "--", it won't affect the flags added by us.
    command.args(extra_args);

    command.stderr(Stdio::inherit());

    tracing::debug!("running command: {}", super::show_command(&command));

    let output = command
        .output()
        .with_context(|| format!("failed to run {:?} {}", command.get_program(), subcommand))?;

    if !output.status.success() {
        anyhow::bail!("nickel {} failed ({})", subcommand, output.status);
    }

    Ok(output.stdout)
}

fn nickel_cmd() -> OsString {
    if let Some(cmd) = std::env::var_os("NCLGEN_NICKEL_PATH") {
        cmd
    } else {
        "nickel".into()
    }
}
