use std::{fmt, path::PathBuf};

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", tag = "kind")]
pub enum ScanError {
    RootNotFound { path: PathBuf },
    RootNotDirectory { path: PathBuf },
    PermissionDenied { path: PathBuf },
    Io { path: PathBuf, message: String },
}

impl ScanError {
    pub fn io(path: impl Into<PathBuf>, error: &std::io::Error) -> Self {
        Self::Io {
            path: path.into(),
            message: error.to_string(),
        }
    }
}

impl fmt::Display for ScanError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::RootNotFound { path } => {
                write!(formatter, "scan root does not exist: {}", path.display())
            }
            Self::RootNotDirectory { path } => {
                write!(
                    formatter,
                    "scan root is not a directory: {}",
                    path.display()
                )
            }
            Self::PermissionDenied { path } => {
                write!(
                    formatter,
                    "permission denied while scanning: {}",
                    path.display()
                )
            }
            Self::Io { path, message } => {
                write!(formatter, "I/O error at {}: {message}", path.display())
            }
        }
    }
}

impl std::error::Error for ScanError {}
