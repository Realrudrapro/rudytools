//! Sortify extension-based organization plans and safe file moves.

mod ui;

pub use ui::SortifyWorkspace;

use std::{
    error::Error,
    fmt, fs, io,
    path::{Path, PathBuf},
};

/// Destination category for a file.
pub fn category_for(path: &Path) -> &'static str {
    match path
        .extension()
        .and_then(|extension| extension.to_str())
        .unwrap_or("")
        .to_ascii_lowercase()
        .as_str()
    {
        "jpg" | "jpeg" | "png" | "gif" | "webp" | "bmp" => "Images",
        "pdf" | "doc" | "docx" | "txt" | "md" | "rtf" => "Documents",
        "mp3" | "wav" | "flac" | "mp4" | "mov" | "mkv" => "Media",
        "zip" | "7z" | "rar" | "gz" | "tar" => "Archives",
        "rs" | "toml" | "json" | "yml" | "yaml" | "py" | "js" => "Code",
        _ => "Other",
    }
}

/// A proposed source and destination for an organization operation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PlannedMove {
    /// Current regular file.
    pub source: PathBuf,
    /// Category directory destination.
    pub destination: PathBuf,
}

/// Failure while applying a plan, including how many earlier moves succeeded.
#[derive(Debug)]
pub struct OrganizeError {
    moved: usize,
    source: io::Error,
}

impl OrganizeError {
    /// Returns the number of moves completed before the failure.
    pub fn moved(&self) -> usize {
        self.moved
    }
}

impl fmt::Display for OrganizeError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "stopped after moving {} file(s): {}",
            self.moved, self.source
        )
    }
}

impl Error for OrganizeError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        Some(&self.source)
    }
}

/// Creates a plan for regular files directly inside `root`; subdirectories are not traversed.
pub fn plan(root: &Path) -> io::Result<Vec<PlannedMove>> {
    let metadata = fs::symlink_metadata(root)?;
    if !metadata.is_dir() || metadata.file_type().is_symlink() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "organization target must be a directory, not a symbolic link",
        ));
    }
    let mut moves = Vec::new();
    for entry in fs::read_dir(root)? {
        let entry = entry?;
        let metadata = fs::symlink_metadata(entry.path())?;
        if !metadata.is_file() || metadata.file_type().is_symlink() {
            continue;
        }
        let category = category_for(&entry.path());
        moves.push(PlannedMove {
            source: entry.path(),
            destination: root.join(category).join(entry.file_name()),
        });
    }
    moves.sort_by(|left, right| left.source.cmp(&right.source));
    Ok(moves)
}

/// Executes a reviewed plan without replacing an existing destination file.
///
/// The user must pass `confirmed = true`. Hard-link creation fails rather than overwriting when
/// the destination exists; the source is removed only after the new link succeeds.
pub fn execute(moves: &[PlannedMove], confirmed: bool) -> Result<usize, OrganizeError> {
    if !confirmed {
        return Err(OrganizeError {
            moved: 0,
            source: io::Error::new(
                io::ErrorKind::PermissionDenied,
                "organization requires explicit confirmation",
            ),
        });
    }
    let mut moved = 0;
    for item in moves {
        let operation: io::Result<bool> = (|| {
            let source_metadata = fs::symlink_metadata(&item.source)?;
            if !source_metadata.is_file() || source_metadata.file_type().is_symlink() {
                return Ok(false);
            }
            fs::create_dir_all(item.destination.parent().unwrap_or_else(|| Path::new(".")))?;
            fs::hard_link(&item.source, &item.destination)?;
            fs::remove_file(&item.source)?;
            Ok(true)
        })();
        match operation {
            Ok(true) => moved += 1,
            Ok(false) => {}
            Err(source) => return Err(OrganizeError { moved, source }),
        }
    }
    Ok(moved)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plans_by_extension_and_never_executes_without_confirmation() {
        let directory = tempfile::tempdir().unwrap();
        let source = directory.path().join("photo.jpg");
        fs::write(&source, "image").unwrap();
        assert_eq!(category_for(&source), "Images");
        let moves = plan(directory.path()).unwrap();
        assert_eq!(moves.len(), 1);
        assert!(execute(&moves, false).is_err());
        assert!(source.exists());
        assert_eq!(execute(&moves, true).unwrap(), 1);
        assert!(directory.path().join("Images").join("photo.jpg").exists());
    }

    #[test]
    fn does_not_overwrite_existing_category_files() {
        let directory = tempfile::tempdir().unwrap();
        let source = directory.path().join("photo.jpg");
        fs::write(&source, "original").unwrap();
        fs::create_dir(directory.path().join("Images")).unwrap();
        let destination = directory.path().join("Images").join("photo.jpg");
        fs::write(&destination, "keep").unwrap();

        let error = execute(&plan(directory.path()).unwrap(), true).unwrap_err();
        assert_eq!(error.moved(), 0);
        assert_eq!(fs::read_to_string(destination).unwrap(), "keep");
        assert_eq!(fs::read_to_string(source).unwrap(), "original");
    }
}
