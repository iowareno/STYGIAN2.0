use anyhow::Result;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};

/// Resolve the Stygian home directory.
/// Preference:
/// 1) STYGIAN_HOME env var if set.
/// 2) Parent of the current executable (works when run from anywhere).
pub fn stygian_home() -> Result<PathBuf> {
    if let Ok(root) = env::var("STYGIAN_HOME") {
        return Ok(PathBuf::from(root));
    }

    // Fall back to the crate root (where this code is built from).
    Ok(PathBuf::from(env!("CARGO_MANIFEST_DIR")))
}

/// Ensure a directory exists (recursively).
pub fn ensure_dir(path: &Path) -> Result<()> {
    fs::create_dir_all(path)?;
    Ok(())
}

/// Commonly used data paths under the Stygian home.
#[derive(Debug, Clone)]
pub struct DataRoots {
    pub backups: PathBuf,
    pub evidence: PathBuf,
    pub logs: PathBuf,
    pub cases: PathBuf,
}

/// Prepare core data directories so each module writes inside Stygian2.0.
pub fn prepare_data_roots() -> Result<DataRoots> {
    let root = stygian_home()?;
    let backups = root.join("backups");
    let evidence = root.join("evidence");
    let logs = root.join("logs");
    let cases = root.join("cases");

    for dir in [&backups, &evidence, &logs, &cases] {
        ensure_dir(dir)?;
    }

    Ok(DataRoots {
        backups,
        evidence,
        logs,
        cases,
    })
}

pub mod case;
