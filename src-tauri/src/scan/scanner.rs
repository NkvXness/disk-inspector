use std::{
    fs,
    path::{Path, PathBuf},
};

use super::{
    errors::ScanError,
    model::{ScanRequest, ScanSummary},
};

pub fn scan_directory(request: &ScanRequest) -> Result<ScanSummary, ScanError> {
    validate_root(&request.root_path)?;

    let mut summary = ScanSummary::empty(request.root_path.clone());
    summary.directory_count = 1;

    scan_entries(&request.root_path, &mut summary)?;

    Ok(summary)
}

fn validate_root(root_path: &Path) -> Result<(), ScanError> {
    if !root_path.exists() {
        return Err(ScanError::RootNotFound {
            path: root_path.to_path_buf(),
        });
    }

    if !root_path.is_dir() {
        return Err(ScanError::RootNotDirectory {
            path: root_path.to_path_buf(),
        });
    }

    Ok(())
}

fn scan_entries(directory: &Path, summary: &mut ScanSummary) -> Result<(), ScanError> {
    let entries = fs::read_dir(directory).map_err(|error| map_io_error(directory, &error))?;

    for entry_result in entries {
        let entry = match entry_result {
            Ok(entry) => entry,
            Err(error) => {
                summary.skipped_entry_count += 1;
                return Err(map_io_error(directory, &error));
            }
        };

        let path = entry.path();
        let metadata = match fs::symlink_metadata(&path) {
            Ok(metadata) => metadata,
            Err(error) => {
                summary.skipped_entry_count += 1;
                return Err(map_io_error(&path, &error));
            }
        };

        let file_type = metadata.file_type();

        if file_type.is_symlink() {
            continue;
        }

        if metadata.is_dir() {
            summary.directory_count += 1;
            scan_entries(&path, summary)?;
        } else if metadata.is_file() {
            summary.file_count += 1;
            summary.total_size_bytes = summary.total_size_bytes.saturating_add(metadata.len());
        }
    }

    Ok(())
}

fn map_io_error(path: &Path, error: &std::io::Error) -> ScanError {
    if error.kind() == std::io::ErrorKind::PermissionDenied {
        ScanError::PermissionDenied {
            path: PathBuf::from(path),
        }
    } else {
        ScanError::io(path, error)
    }
}
