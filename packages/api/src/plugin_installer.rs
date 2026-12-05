//! This module has 2 functions:
//! -one to check whether an installation has ever previously taken place (if an install-info.txt file even exists)
//! or if the plugin has since been updates by the developer, in which case the version field of the manifest will have changed
//!
//! -the second for the actual installation process, if the first function returns true

use crate::models::{
    InstallMethod::{self, Python, Script},
    Plugin,
};
use dioxus::prelude::*;
#[cfg(target_os = "linux")]
use landlock::{
    path_beneath_rules, Access, AccessFs, Ruleset, RulesetAttr, RulesetCreated, RulesetCreatedAttr,
    RulesetError, ABI,
};
use std::fs::{self, read_to_string};
#[cfg(target_os = "linux")]
use std::os::unix::process::CommandExt;
use std::path::Path;
use std::process::Command;
use thiserror::Error;

const INSTALL_INFO_FILE: &str = "install-info.txt";

#[derive(Error, Debug)]
pub enum InstallError {
    #[error("File system error: {0}")]
    FileError(#[from] std::io::Error),

    #[error("Script failed to run: {0}")]
    ScriptFailure(String),

    #[cfg(target_os = "linux")]
    #[error("Sandbox setup failed: {0}")]
    Sandbox(#[from] landlock::RulesetError),
}

///install plugin when path doesn't exist (first install)or when the last saved
/// version number doesn't match the current plugin's one
pub fn needs_install (plugin: &Plugin) -> bool {
    let install_info_path = Path::new(&plugin.plugin_folder_name).join(INSTALL_INFO_FILE);
    match read_to_string(install_info_path) {
        Err(_) => true,
        Ok(content) => content.trim() != &plugin.manifest.description.version,
    }
}




#[cfg(target_os = "linux")]
fn build_ruleset (plugin_folder: &Path) -> Result<RulesetCreated, RulesetError> {
    let abi = ABI::V2;
    let resolv_conf = std::fs::canonicalize("/etc/resolv.conf").unwrap_or_else(|_| "/etc/resolv.conf".into());
    let uv = which::which("uv")
        .ok()
        .and_then(|path | std::fs::canonicalize(path).ok());

    Ruleset::default()
        .handle_access(AccessFs::from_all(abi))?
        .create()?
        .add_rules(path_beneath_rules(&[plugin_folder], AccessFs::from_all(abi)))?
        .add_rules(path_beneath_rules(&[resolv_conf], AccessFs::from_read(abi)))?
        .add_rules(path_beneath_rules(&["/dev/null"], AccessFs::from_file(abi)))?
        .add_rules(path_beneath_rules(uv.iter(), AccessFs::from_read(abi)))?
        .add_rules(path_beneath_rules(&["/usr", "/lib", "/lib64", "/bin", "/etc"], AccessFs::from_read(abi)))
}

///Runs 'cmd'  inside the plugin folder, restricted to it through Linux's Landlock,
/// with temp files and caches redirected into the plugin folder.

fn run_sandboxed(mut cmd: Command, plugin: &Plugin) -> Result<(), InstallError> {
    let plugin_folder = Path::new(&plugin.plugin_folder_name);
    let tmp_dir = plugin_folder.join("tmp");
    fs::create_dir_all(&tmp_dir)?;

    cmd.current_dir(plugin_folder)
        .env("TMPDIR", &tmp_dir)
        .env("PIP_NO_CACHE_DIR", "1")
        .env("UV_CACHE_DIR", tmp_dir.join("uv-cache"))
        .env(
            "UV_PYTHON_INSTALL_DIR",
            plugin_folder.join(".salus").join("python"),
        );

    #[cfg(target_os = "linux")]
    {
        let mut ruleset = Some(build_ruleset(plugin_folder)?);
        unsafe {
            cmd.pre_exec(move || {
                let ruleset = ruleset
                    .take()
                    .ok_or_else(|| std::io::Error::other("sandbox already applied"))?;
                ruleset.restrict_self().map_err(std::io::Error::other)?;
                Ok(())
            });
        }
    }

    let status = cmd.status()?;
    if !status.success() {
        return Err(InstallError::ScriptFailure(format!(
            "{}: {:?} exited with {}",
            plugin.identifier(),
            cmd.get_program(),
            status
        )));
    }
    Ok(())
}

/// Runs the plugin's install script (if it has one) and records the installed
/// version in "install-info.txt". Returns an error if the script can't be
/// started or exits unsuccessfully; in that case nothing is recorded.
pub fn install(plugin: &Plugin) -> Result<(), InstallError> {
    info!("Installing plugin: {}", plugin.identifier());

    let plugin_folder = Path::new(&plugin.plugin_folder_name);
    match &plugin.manifest.backend_specs.install_method {
        None => {}

        Some(Script(script)) => {
            run_sandboxed(Command::new(plugin_folder.join(script)), plugin)?;
        }

        Some(Python {
            version,
            requirements,
        }) => {
            let uv = which::which("uv").map_err(|_| {
                InstallError::ScriptFailure(format!("{}: uv is not installed", plugin.identifier()))
            })?;
            let venv_dir = plugin_folder.join("backend").join(".venv");

            // Start from a clean venv, e.g. after a version change
            if venv_dir.exists() {
                fs::remove_dir_all(&venv_dir)?;
            }

            // 1. Create the venv with the requested Python (uv downloads it if missing)
            let mut create_venv = Command::new(&uv);
            create_venv
                .arg("venv")
                .arg("--python")
                .arg(version)
                .arg(&venv_dir);
            run_sandboxed(create_venv, plugin)?;

            // 2. Install the requirements into it
            let mut install_packages = Command::new(&uv);
            install_packages
                .args(["pip", "install", "--python"])
                .arg(&venv_dir)
                .arg("-r")
                .arg(plugin_folder.join(requirements));
            run_sandboxed(install_packages, plugin)?;
        }
    }

    let install_info_path = plugin_folder.join(INSTALL_INFO_FILE);
    fs::write(install_info_path, &plugin.manifest.description.version)?;
    info!("Installed plugin: {}", plugin.identifier());
    Ok(())
}
