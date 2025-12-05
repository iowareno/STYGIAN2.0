use anyhow::{Context, Result};
use chrono::{Local, SecondsFormat};
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};

use crate::{ensure_dir, prepare_data_roots};

/// Basic case container rooted under STYGIAN_HOME/cases/<name>.
#[derive(Debug, Clone)]
pub struct Case {
    pub name: String,
    root: PathBuf,
}

impl Case {
    pub fn new(name: impl Into<String>) -> Result<Self> {
        let name = name.into();
        let roots = prepare_data_roots()?;
        let root = roots.cases.join(&name);
        ensure_dir(&root)?;
        ensure_dir(&root.join("backups"))?;
        ensure_dir(&root.join("evidence"))?;
        ensure_dir(&root.join("reports"))?;
        ensure_dir(&root.join("logs"))?;
        Ok(Self { name, root })
    }

    /// For compatibility with Nemesis APIs; no-op beyond ensuring dirs.
    pub fn open(&self, _agent: &str) -> Result<()> {
        Ok(())
    }

    pub fn root_path(&self) -> &Path {
        &self.root
    }

    pub fn backup_path(&self) -> PathBuf {
        self.root.join("backups")
    }

    pub fn evidence_root(&self) -> PathBuf {
        self.root.join("evidence")
    }

    pub fn evidence_path(&self, sub: &str) -> PathBuf {
        self.evidence_root().join(sub)
    }

    pub fn reports_path(&self) -> PathBuf {
        self.root.join("reports")
    }

    pub fn log_path(&self) -> PathBuf {
        self.root.join("logs")
    }

    /// Generic path helper for subfolders under the case root.
    pub fn path(&self, sub: &str) -> PathBuf {
        self.root.join(sub)
    }

    /// Append a timestamped log line to case logs.
    pub fn log(&self, message: &str, detail: Option<&str>) -> Result<()> {
        let ts = Local::now().to_rfc3339_opts(SecondsFormat::Secs, true);
        let line = match detail {
            Some(d) => format!("[{}] {} — {}\n", ts, message, d),
            None => format!("[{}] {}\n", ts, message),
        };

        let log_file = self.log_path().join("case.log");
        ensure_dir(log_file.parent().unwrap_or_else(|| Path::new(".")))?;
        let mut file = OpenOptions::new()
            .create(true)
            .append(true)
            .open(&log_file)
            .with_context(|| format!("Failed to open log file {}", log_file.display()))?;
        file.write_all(line.as_bytes())?;
        Ok(())
    }

    /// Write helper for agent-specific logs.
    pub fn log_agent(&self, agent: &str, message: &str) -> Result<()> {
        let ts = Local::now().to_rfc3339_opts(SecondsFormat::Secs, true);
        let line = format!("[{}] {}\n", ts, message);
        let log_file = self.log_path().join(format!("{}.log", agent));
        ensure_dir(log_file.parent().unwrap_or_else(|| Path::new(".")))?;
        let mut file = OpenOptions::new()
            .create(true)
            .append(true)
            .open(&log_file)
            .with_context(|| format!("Failed to open log file {}", log_file.display()))?;
        file.write_all(line.as_bytes())?;
        Ok(())
    }

    /// Convenience for copying/exporting files under reports/evidence.
    pub fn write_file(&self, path: &Path, contents: impl AsRef<[u8]>) -> Result<()> {
        if let Some(parent) = path.parent() {
            ensure_dir(parent)?;
        }
        fs::write(path, contents)?;
        Ok(())
    }
}

