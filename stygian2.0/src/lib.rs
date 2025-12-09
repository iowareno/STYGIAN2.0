use anyhow::Result;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};

/// Resolve the Stygian home directory.
/// Preference:
/// 1) STYGIAN_HOME env var if set. export $STYGIAN_HOME=$(pwd) to force 
/// 2) Parent of the current executable (works when run from anywhere).
pub fn stygian_home() -> Result<PathBuf> {
    // 1. Check for STYGIAN_HOME environment variable first.
    let root = if let Ok(root) = env::var("STYGIAN_HOME") {
        PathBuf::from(root)
    } else {
        // 2. Fall back to the parent directory of the current executable.
        let exe_path = env::current_exe()?; 
        exe_path.parent()
            .map(|p| p.to_path_buf())
            // Fallback to the current directory if the parent can't be found.
            .unwrap_or_else(|| PathBuf::from("."))
    };

    // 3. Ensure the resolved directory exists (recursively).
    ensure_dir(&root)?;

    // 4. Return the path wrapped in Ok.
    Ok(root)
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