#![forbid(unsafe_code)]
#![allow(non_snake_case)]

//! SigmaOS Base integration component
//!
//! Locates LibreOffice Base (native `libreoffice`/`soffice` or the
//! `org.libreoffice.LibreOffice` Flatpak), reports its version, launches it
//! in Base mode with database files, and manages the per-user database
//! directory Base scans at startup.

use std::path::{Path, PathBuf};
use std::process::Command;

/// Errors returned by Base integration operations.
#[derive(Debug)]
pub enum BaseError {
    /// LibreOffice could not be found on this system.
    NotInstalled,
    /// A filesystem or process operation failed.
    Io(std::io::Error),
}

impl std::fmt::Display for BaseError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NotInstalled => write!(
                f,
                "libreoffice not installed (looked for 'libreoffice'/'soffice' on PATH and org.libreoffice.LibreOffice flatpak)"
            ),
            Self::Io(e) => write!(f, "io error: {e}"),
        }
    }
}

impl std::error::Error for BaseError {}

impl From<std::io::Error> for BaseError {
    fn from(e: std::io::Error) -> Self {
        Self::Io(e)
    }
}

/// Result alias for Base integration operations.
pub type BaseResult<T> = Result<T, BaseError>;

fn xdg_dir(env_var: &str, fallback: &str) -> PathBuf {
    std::env::var_os(env_var)
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(fallback)))
        .unwrap_or_else(|| PathBuf::from("/tmp").join(fallback))
}

/// How LibreOffice is installed on this system.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OfficeBackend {
    /// `libreoffice` or `soffice` resolved on `PATH`.
    Native(PathBuf),
    /// `org.libreoffice.LibreOffice` installed as a Flatpak.
    Flatpak,
}

/// Base configuration
#[derive(Debug, Clone)]
pub struct BaseConfig {
    pub config_path: PathBuf,
    pub database_path: PathBuf,
}

impl Default for BaseConfig {
    fn default() -> Self {
        Self {
            config_path: xdg_dir("XDG_CONFIG_HOME", ".config").join("libreoffice/4/user"),
            database_path: xdg_dir("XDG_DOCUMENTS_DIR", "Documents").join("Databases"),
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
    pub fn with_database_path(mut self, path: impl Into<PathBuf>) -> Self {
        self.database_path = path.into();
        self
    }

    /// Create the per-user database directory. Returns the path.
    pub fn ensure_database_dir(&self) -> BaseResult<PathBuf> {
        if !self.database_path.exists() {
            std::fs::create_dir_all(&self.database_path)?;
        }
        Ok(self.database_path.clone())
    }

    /// List `.odb` database files in the configured database path.
    /// Missing directory yields an empty list.
    pub fn list_databases(&self) -> BaseResult<Vec<PathBuf>> {
        let mut out = Vec::new();
        if !self.database_path.is_dir() {
            return Ok(out);
        }
        for entry in std::fs::read_dir(&self.database_path)? {
            let path = entry?.path();
            if path.is_file()
                && path
                    .extension()
                    .and_then(|e| e.to_str())
                    .is_some_and(|e| e == "odb")
            {
                out.push(path);
            }
        }
        out.sort();
        Ok(out)
    }
}

/// A located LibreOffice installation, bound to Base mode.
#[derive(Debug, Clone)]
pub struct Base {
    backend: OfficeBackend,
}

impl Base {
    /// Detect LibreOffice: `libreoffice` then `soffice` on PATH, then the
    /// `org.libreoffice.LibreOffice` Flatpak.
    pub fn detect() -> BaseResult<Self> {
        for name in ["libreoffice", "soffice"] {
            if let Ok(path) = find_on_path(name) {
                return Ok(Self {
                    backend: OfficeBackend::Native(path),
                });
            }
        }
        if flatpak_installed("org.libreoffice.LibreOffice") {
            return Ok(Self {
                backend: OfficeBackend::Flatpak,
            });
        }
        Err(BaseError::NotInstalled)
    }

    /// Whether any LibreOffice installation is present.
    pub fn is_installed() -> bool {
        Self::detect().is_ok()
    }

    /// The resolved backend.
    pub fn backend(&self) -> &OfficeBackend {
        &self.backend
    }

    /// Query `libreoffice --version` and return the first non-empty line.
    pub fn version(&self) -> BaseResult<String> {
        let output = self.base_command().arg("--version").output()?;
        let text = String::from_utf8_lossy(&output.stdout);
        text.lines()
            .map(str::trim)
            .find(|line| !line.is_empty())
            .map(str::to_owned)
            .ok_or(BaseError::NotInstalled)
    }

    /// Launch Base, optionally opening `.odb` database files. Returns the
    /// child process handle.
    pub fn launch(&self, files: &[impl AsRef<Path>]) -> BaseResult<std::process::Child> {
        let mut cmd = self.base_command();
        cmd.arg("--base");
        for file in files {
            cmd.arg(file.as_ref());
        }
        Ok(cmd.spawn()?)
    }

    fn base_command(&self) -> Command {
        match &self.backend {
            OfficeBackend::Native(path) => Command::new(path),
            OfficeBackend::Flatpak => {
                let mut cmd = Command::new("flatpak");
                cmd.args(["run", "org.libreoffice.LibreOffice"]);
                cmd
            }
        }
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

fn flatpak_installed(app_id: &str) -> bool {
    Command::new("flatpak")
        .args(["info", "--user", app_id])
        .output()
        .map(|out| out.status.success())
        .unwrap_or(false)
        || Command::new("flatpak")
            .args(["info", app_id])
            .output()
            .map(|out| out.status.success())
            .unwrap_or(false)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_config_default_paths() {
        let config = BaseConfig::new();
        assert!(config.config_path.ends_with("libreoffice/4/user"));
        assert!(config.database_path.ends_with("Documents/Databases"));
    }

    #[test]
    fn test_ensure_database_dir() {
        let tmp = std::env::temp_dir().join(format!("base-db-{}", std::process::id()));
        let config = BaseConfig::new().with_database_path(&tmp);
        let dir = config.ensure_database_dir().unwrap();
        assert_eq!(dir, tmp);
        assert!(tmp.is_dir());
        std::fs::remove_dir_all(&tmp).ok();
    }

    #[test]
    fn test_list_databases_filters_odb() {
        let tmp = std::env::temp_dir().join(format!("base-list-{}", std::process::id()));
        std::fs::create_dir_all(&tmp).unwrap();
        std::fs::write(tmp.join("contacts.odb"), b"x").unwrap();
        std::fs::write(tmp.join("notes.txt"), b"x").unwrap();
        let config = BaseConfig::new().with_database_path(&tmp);
        let dbs = config.list_databases().unwrap();
        assert_eq!(dbs.len(), 1);
        assert!(dbs[0].ends_with("contacts.odb"));
        std::fs::remove_dir_all(&tmp).ok();
    }

    #[test]
    fn test_list_databases_missing_dir_empty() {
        let config = BaseConfig::new().with_database_path("/nonexistent/base-db-xyz");
        assert!(config.list_databases().unwrap().is_empty());
    }

    #[test]
    fn test_builder_methods() {
        let config = BaseConfig::new()
            .with_config_path("/a")
            .with_database_path("/b");
        assert_eq!(config.config_path, PathBuf::from("/a"));
        assert_eq!(config.database_path, PathBuf::from("/b"));
    }
}
