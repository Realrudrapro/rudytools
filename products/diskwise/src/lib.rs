//! Diskwise bounded, read-only directory size analysis.

mod ui;

pub use ui::DiskwiseWorkspace;

use std::{
    fs, io,
    path::{Path, PathBuf},
};

/// Summary of regular files found during a directory scan.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DirectoryReport {
    /// Number of visited filesystem entries.
    pub entries_scanned: usize,
    /// Number of regular files included.
    pub files: usize,
    /// Sum of regular-file lengths in bytes.
    pub bytes: u64,
    /// Whether the scan stopped at the safety entry limit.
    pub truncated: bool,
}

/// Scans a directory without following symbolic links, with a hard entry limit.
pub fn scan_directory(root: &Path, max_entries: usize) -> io::Result<DirectoryReport> {
    let root_metadata = fs::symlink_metadata(root)?;
    if !root_metadata.is_dir() || root_metadata.file_type().is_symlink() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "scan target must be a directory, not a symbolic link",
        ));
    }
    let mut report = DirectoryReport::default();
    let mut pending = vec![PathBuf::from(root)];
    while let Some(directory) = pending.pop() {
        for item in fs::read_dir(directory)? {
            if report.entries_scanned >= max_entries {
                report.truncated = true;
                return Ok(report);
            }
            let item = item?;
            report.entries_scanned += 1;
            let metadata = fs::symlink_metadata(item.path())?;
            if metadata.file_type().is_symlink() {
                continue;
            }
            if metadata.is_dir() {
                pending.push(item.path());
            } else if metadata.is_file() {
                report.files += 1;
                report.bytes = report.bytes.saturating_add(metadata.len());
            }
        }
    }
    Ok(report)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scans_regular_files_with_a_hard_limit() {
        let directory = tempfile::tempdir().unwrap();
        fs::write(directory.path().join("one.txt"), "1234").unwrap();
        fs::write(directory.path().join("two.txt"), "12").unwrap();
        let report = scan_directory(directory.path(), 10).unwrap();
        assert_eq!(report.files, 2);
        assert_eq!(report.bytes, 6);

        let limited = scan_directory(directory.path(), 1).unwrap();
        assert!(limited.truncated);
    }
}
