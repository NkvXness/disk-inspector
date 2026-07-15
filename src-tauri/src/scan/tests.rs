use std::path::PathBuf;

use super::{
    errors::ScanError,
    model::{FileEntry, NodeKind, ScanRequest, ScanSummary},
};

#[test]
fn scan_request_stores_root_path() {
    let request = ScanRequest::new(PathBuf::from("C:/Users/example"));

    assert_eq!(request.root_path, PathBuf::from("C:/Users/example"));
}

#[test]
fn empty_summary_uses_zero_counts() {
    let summary = ScanSummary::empty(PathBuf::from("/tmp/project"));

    assert_eq!(summary.root_path, PathBuf::from("/tmp/project"));
    assert_eq!(summary.total_size_bytes, 0);
    assert_eq!(summary.file_count, 0);
    assert_eq!(summary.directory_count, 0);
    assert_eq!(summary.skipped_entry_count, 0);
}

#[test]
fn file_entry_constructors_set_kind() {
    let file = FileEntry::file(PathBuf::from("/tmp/report.csv"), "report.csv", 512);
    let directory = FileEntry::directory(PathBuf::from("/tmp/downloads"), "downloads", 4096);

    assert_eq!(file.kind, NodeKind::File);
    assert_eq!(file.size_bytes, 512);
    assert_eq!(directory.kind, NodeKind::Directory);
    assert_eq!(directory.size_bytes, 4096);
}

#[test]
fn scan_models_serialize_with_camel_case_fields() {
    let summary = ScanSummary {
        root_path: PathBuf::from("/tmp/project"),
        total_size_bytes: 42,
        file_count: 2,
        directory_count: 1,
        skipped_entry_count: 0,
    };

    let serialized = serde_json::to_string(&summary).expect("summary should serialize");

    assert!(serialized.contains("totalSizeBytes"));
    assert!(serialized.contains("fileCount"));
    assert!(serialized.contains("directoryCount"));
    assert!(serialized.contains("skippedEntryCount"));
}

#[test]
fn scan_errors_are_serializable_and_displayable() {
    let error = ScanError::RootNotDirectory {
        path: PathBuf::from("/tmp/file.txt"),
    };

    let serialized = serde_json::to_string(&error).expect("error should serialize");

    assert!(serialized.contains("rootNotDirectory"));
    assert!(error.to_string().contains("/tmp/file.txt"));
}
