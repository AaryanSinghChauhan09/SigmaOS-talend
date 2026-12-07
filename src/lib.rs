#![forbid(unsafe_code)]
#![allow(non_snake_case)]

//! SigmaOS Talend integration component
//!
//! Locates Talend Open Studio (native launcher or `TALEND_STUDIO_HOME`),
//! reports its version, launches the Studio with a workspace, and manages
//! the per-user workspace and job directories Talend scans for `.item`
//! job definitions.

use std::path::{Path, PathBuf};
use std::process::Command;

/// Errors returned by Talend integration operations.
#[derive(Debug)]
pub enum TalendError {
    /// Talend Studio could not be found on this system.
    NotInstalled,
    /// A filesystem or process operation failed.
    Io(std::io::Error),
}

impl std::fmt::Display for TalendError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NotInstalled => write!(
                f,
                "talend studio not installed (looked for 'talend'/'Talend-Studio' on PATH and TALEND_STUDIO_HOME)"
            ),
            Self::Io(e) => write!(f, "io error: {e}"),
        }
    }
}

impl std::error::Error for TalendError {}

impl From<std::io::Error> for TalendError {
    fn from(e: std::io::Error) -> Self {
        Self::Io(e)
    }
}

/// Result alias for Talend integration operations.
pub type TalendResult<T> = Result<T, TalendError>;

fn home_dir() -> PathBuf {
    std::env::var_os("HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("/tmp"))
}

/// Talend configuration
#[derive(Debug, Clone)]
pub struct TalendConfig {
    pub workspace_path: PathBuf,
    pub job_path: PathBuf,
}

impl Default for TalendConfig {
    fn default() -> Self {
        let workspace = home_dir().join("TalendStudio-workspace");
        Self {
            workspace_path: workspace.clone(),
            job_path: workspace.join("Jobs"),
        }
    }
}

impl TalendConfig {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn with_workspace_path(mut self, path: impl Into<PathBuf>) -> Self {
        let workspace = path.into();
        self.job_path = workspace.join("Jobs");
        self.workspace_path = workspace;
        self
    }
    pub fn with_job_path(mut self, path: impl Into<PathBuf>) -> Self {
        self.job_path = path.into();
        self
    }

    /// Create the workspace and job directories Talend expects.
    /// Returns the paths that exist afterwards.
    pub fn ensure_dirs(&self) -> TalendResult<Vec<PathBuf>> {
        for dir in [&self.workspace_path, &self.job_path] {
            if !dir.exists() {
                std::fs::create_dir_all(dir)?;
            }
        }
        Ok(vec![self.workspace_path.clone(), self.job_path.clone()])
    }

    /// List Talend job files (`.item`) directly under the job path.
    /// Missing directory yields an empty list.
    pub fn list_jobs(&self) -> TalendResult<Vec<PathBuf>> {
        let mut out = Vec::new();
        if !self.job_path.is_dir() {
            return Ok(out);
        }
        for entry in std::fs::read_dir(&self.job_path)? {
            let path = entry?.path();
            if path.is_file()
                && path
                    .extension()
                    .and_then(|e| e.to_str())
                    .is_some_and(|e| e == "item")
            {
                out.push(path);
            }
        }
        out.sort();
        Ok(out)
    }
}

/// A located Talend Studio installation.
#[derive(Debug, Clone)]
pub struct Talend {
    launcher: PathBuf,
}

impl Talend {
    /// Detect Talend Studio: `talend` or `Talend-Studio` on PATH, then a
    /// `talend`/`Talend-Studio` launcher inside `$TALEND_STUDIO_HOME`.
    pub fn detect() -> TalendResult<Self> {
        for name in ["talend", "Talend-Studio"] {
            if let Ok(path) = find_on_path(name) {
                return Ok(Self { launcher: path });
            }
        }
        if let Some(home) = std::env::var_os("TALEND_STUDIO_HOME") {
            let home = PathBuf::from(home);
            for name in ["talend", "Talend-Studio", "TalendStudio-win-x86_64.exe"] {
                let candidate = home.join(name);
                if candidate.is_file() {
                    return Ok(Self {
                        launcher: candidate,
                    });
                }
            }
        }
        Err(TalendError::NotInstalled)
    }

    /// Whether Talend Studio is installed.
    pub fn is_installed() -> bool {
        Self::detect().is_ok()
    }

    /// Path to the resolved launcher.
    pub fn launcher_path(&self) -> &Path {
        &self.launcher
    }

    /// Launch Talend Studio with the given workspace (`-data` argument,
    /// matching the Eclipse RCP launcher convention).
    pub fn launch(&self, workspace: &Path) -> TalendResult<std::process::Child> {
        Ok(Command::new(&self.launcher)
            .arg("-data")
            .arg(workspace)
            .spawn()?)
    }
}

fn find_on_path(name: &str) -> std::io::Result<PathBuf> {
    let path_var = std::env::var_os("PATH").unwrap_or_default();
    for dir in std::env::split_paths(&path_var) {
        let candidate = dir.join(name);
        if candidate.is_file() {
            return Ok(candidate);
        }
    }
    Err(std::io::Error::new(
        std::io::ErrorKind::NotFound,
        format!("{name} not found on PATH"),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_config_default_paths() {
        let config = TalendConfig::new();
        assert!(config.workspace_path.ends_with("TalendStudio-workspace"));
        assert!(config.job_path.ends_with("TalendStudio-workspace/Jobs"));
    }

    #[test]
    fn test_with_workspace_path_sets_job_path() {
        let config = TalendConfig::new().with_workspace_path("/tmp/talend-ws");
        assert_eq!(config.workspace_path, PathBuf::from("/tmp/talend-ws"));
        assert_eq!(config.job_path, PathBuf::from("/tmp/talend-ws/Jobs"));
    }

    #[test]
    fn test_ensure_dirs_creates_both() {
        let tmp = std::env::temp_dir().join(format!("talend-ws-{}", std::process::id()));
        let config = TalendConfig::new().with_workspace_path(&tmp);
        let dirs = config.ensure_dirs().unwrap();
        assert_eq!(dirs.len(), 2);
        assert!(config.workspace_path.is_dir());
        assert!(config.job_path.is_dir());
        std::fs::remove_dir_all(&tmp).ok();
    }

    #[test]
    fn test_list_jobs_filters_item() {
        let tmp = std::env::temp_dir().join(format!("talend-jobs-{}", std::process::id()));
        std::fs::create_dir_all(&tmp).unwrap();
        std::fs::write(tmp.join("MyJob_0.1.item"), b"x").unwrap();
        std::fs::write(tmp.join("notes.txt"), b"x").unwrap();
        let config = TalendConfig::new().with_job_path(&tmp);
        let jobs = config.list_jobs().unwrap();
        assert_eq!(jobs.len(), 1);
        assert_eq!(jobs[0].file_name().unwrap(), "MyJob_0.1.item");
        std::fs::remove_dir_all(&tmp).ok();
    }

    #[test]
    fn test_list_jobs_missing_dir_empty() {
        let config = TalendConfig::new().with_job_path("/nonexistent/talend-jobs-xyz");
        assert!(config.list_jobs().unwrap().is_empty());
    }
}
