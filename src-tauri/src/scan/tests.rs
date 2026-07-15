use std::path::PathBuf;

use super::{
    errors::ScanError,
    model::{FileEntry, NodeKind, ScanRequest, ScanSummary},
    scanner::scan_directory,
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

#[test]
fn scanner_rejects_missing_root() {
    let temp_dir = tempfile::tempdir().expect("temp dir should be created");
    let missing_path = temp_dir.path().join("missing");
    let request = ScanRequest::new(missing_path.clone());

    let error = scan_directory(&request).expect_err("missing root should fail");

    assert_eq!(error, ScanError::RootNotFound { path: missing_path });
}

#[test]
fn scanner_rejects_file_root() {
    let temp_dir = tempfile::tempdir().expect("temp dir should be created");
    let file_path = temp_dir.path().join("file.txt");
    std::fs::write(&file_path, b"not a directory").expect("file should be written");
    let request = ScanRequest::new(file_path.clone());

    let error = scan_directory(&request).expect_err("file root should fail");

    assert_eq!(error, ScanError::RootNotDirectory { path: file_path });
}

#[test]
fn scanner_counts_empty_root_directory() {
    let temp_dir = tempfile::tempdir().expect("temp dir should be created");
    let request = ScanRequest::new(temp_dir.path());

    let summary = scan_directory(&request).expect("empty directory should scan");

    assert_eq!(summary.root_path, temp_dir.path());
    assert_eq!(summary.file_count, 0);
    assert_eq!(summary.directory_count, 1);
    assert_eq!(summary.total_size_bytes, 0);
    assert_eq!(summary.skipped_entry_count, 0);
}

#[test]
fn scanner_counts_nested_files_and_directories() {
    let temp_dir = tempfile::tempdir().expect("temp dir should be created");
    let nested_dir = temp_dir.path().join("nested");
    std::fs::create_dir(&nested_dir).expect("nested dir should be created");
    std::fs::write(temp_dir.path().join("root.bin"), [1_u8, 2, 3])
        .expect("root file should be written");
    std::fs::write(nested_dir.join("child.bin"), [4_u8, 5]).expect("nested file should be written");
    let request = ScanRequest::new(temp_dir.path());

    let summary = scan_directory(&request).expect("nested directory should scan");

    assert_eq!(summary.file_count, 2);
    assert_eq!(summary.directory_count, 2);
    assert_eq!(summary.total_size_bytes, 5);
    assert_eq!(summary.skipped_entry_count, 0);
}
