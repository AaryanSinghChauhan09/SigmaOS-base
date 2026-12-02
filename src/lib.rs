#![forbid(unsafe_code)]
#![allow(non_snake_case)]

//! SigmaOS Base integration component
//!
//! Provides LibreOffice Base configuration and database management for SigmaOS.

use std::path::PathBuf;

/// Base configuration
#[derive(Debug, Clone)]
pub struct BaseConfig {
    pub config_path: PathBuf,
    pub database_path: PathBuf,
}

impl Default for BaseConfig {
    fn default() -> Self {
        Self {
            config_path: PathBuf::from("~/.config/libreoffice/4/user"),
            database_path: PathBuf::from("~/Documents/Databases"),
        }
    }
}

impl BaseConfig {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_config_path(mut self, path: impl Into<PathBuf>) -> Self {
        self.config_path = path.into();
        self
    }
}

/// Check if LibreOffice Base is installed
pub fn is_base_installed() -> bool {
    std::process::Command::new("libreoffice")
        .arg("--base")
        .arg("--version")
        .output()
        .is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_base_config_default() {
        let config = BaseConfig::new();
        assert_eq!(
            config.config_path,
            PathBuf::from("~/.config/libreoffice/4/user")
        );
    }
}
