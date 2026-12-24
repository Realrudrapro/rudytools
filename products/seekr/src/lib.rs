//! Seekr bounded local filename search.

mod ui;

pub use ui::SeekrWorkspace;

use std::{
    fs, io,
    path::{Path, PathBuf},
};

/// Result of a bounded filename search.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SearchResult {
    /// Matching paths.
    pub matches: Vec<PathBuf>,
    /// Whether the entry limit stopped the traversal.
    pub truncated: bool,
}

/// Searches filenames recursively without following symbolic links.
pub fn search_files(root: &Path, query: &str, max_entries: usize) -> io::Result<SearchResult> {
    if query.trim().is_empty() {
        return Ok(SearchResult::default());
    }
    let metadata = fs::symlink_metadata(root)?;
    if !metadata.is_dir() || metadata.file_type().is_symlink() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "search target must be a directory, not a symbolic link",
        ));
    }
    let query = query.to_lowercase();
    let mut result = SearchResult::default();
    let mut pending = vec![root.to_path_buf()];
    let mut visited = 0;
    while let Some(directory) = pending.pop() {
        for entry in fs::read_dir(directory)? {
            if visited >= max_entries {
                result.truncated = true;
                return Ok(result);
            }
            let entry = entry?;
            visited += 1;
            let path = entry.path();
            let metadata = fs::symlink_metadata(&path)?;
            if metadata.file_type().is_symlink() {
                continue;
            }
            if metadata.is_dir() {
                pending.push(path);
            } else if path
                .file_name()
                .and_then(|name| name.to_str())
                .is_some_and(|name| name.to_lowercase().contains(&query))
            {
                result.matches.push(path);
            }
        }
    }
    result.matches.sort();
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_names_recursively_and_reports_limit() {
        let directory = tempfile::tempdir().unwrap();
        fs::create_dir(directory.path().join("nested")).unwrap();
        fs::write(directory.path().join("nested").join("ReadMe.TXT"), "").unwrap();
        let result = search_files(directory.path(), "readme", 10).unwrap();
        assert_eq!(result.matches.len(), 1);
        assert!(!result.truncated);
        assert!(
            search_files(directory.path(), "readme", 0)
                .unwrap()
                .truncated
        );
    }
}
