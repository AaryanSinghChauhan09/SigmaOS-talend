#![forbid(unsafe_code)]
#![allow(non_snake_case)]

//! SigmaOS Talend integration component
//!
//! Provides Talend Open Studio configuration and job management for SigmaOS.

use std::path::PathBuf;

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
        Self {
            workspace_path: home_dir().join("TalendStudio-workspace"),
            job_path: home_dir().join("TalendStudio-workspace/Jobs"),
        }
    }
}

impl TalendConfig {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_workspace_path(mut self, path: impl Into<PathBuf>) -> Self {
        self.workspace_path = path.into();
        self
    }
}

/// Check if Talend Studio is installed
pub fn is_talend_installed() -> bool {
    std::process::Command::new("talend")
        .arg("--version")
        .output()
        .is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_talend_config_default() {
        let config = TalendConfig::new();
        assert_eq!(
            config.workspace_path,
            home_dir().join("TalendStudio-workspace")
        );
    }
}
