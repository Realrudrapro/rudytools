use crate::Note;
use serde::{Deserialize, Serialize};
use std::{
    error::Error,
    fmt, fs,
    io::{self, Write},
    path::{Path, PathBuf},
};
use tempfile::NamedTempFile;
use uuid::Uuid;

/// Errors while loading or persisting Rutex notes.
#[derive(Debug)]
pub enum RutexError {
    /// File access failed.
    Io(io::Error),
    /// The note data file contains invalid JSON or an unsupported structure.
    InvalidData(serde_json::Error),
}

impl fmt::Display for RutexError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(error) => write!(formatter, "could not access Rutex notes: {error}"),
            Self::InvalidData(error) => write!(formatter, "could not read Rutex notes: {error}"),
        }
    }
}

impl Error for RutexError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Io(error) => Some(error),
            Self::InvalidData(error) => Some(error),
        }
    }
}

/// Local JSON-backed store for a user's notes.
#[derive(Debug)]
pub struct NoteStore {
    path: PathBuf,
    notes: Vec<Note>,
}

#[derive(Serialize, Deserialize)]
struct NoteFile {
    version: u32,
    notes: Vec<Note>,
}

impl NoteStore {
    /// Loads notes from a path, starting with an empty store when the file does not exist.
    pub fn open(path: impl Into<PathBuf>) -> Result<Self, RutexError> {
        let path = path.into();
        let notes = match fs::read(&path) {
            Ok(bytes) => {
                let file: NoteFile =
                    serde_json::from_slice(&bytes).map_err(RutexError::InvalidData)?;
                if file.version != 1 {
                    let error = io::Error::new(
                        io::ErrorKind::InvalidData,
                        format!("unsupported note data version {}", file.version),
                    );
                    return Err(RutexError::InvalidData(serde_json::Error::io(error)));
                }
                file.notes
            }
            Err(error) if error.kind() == io::ErrorKind::NotFound => Vec::new(),
            Err(error) => return Err(RutexError::Io(error)),
        };
        Ok(Self { path, notes })
    }

    /// Returns the currently loaded notes.
    pub fn notes(&self) -> &[Note] {
        &self.notes
    }

    /// Adds a note and persists the resulting collection.
    pub fn insert(&mut self, note: Note) -> Result<(), RutexError> {
        self.notes.push(note);
        if let Err(error) = self.persist() {
            self.notes.pop();
            return Err(error);
        }
        Ok(())
    }

    /// Replaces a stored note by ID and persists the change.
    pub fn update(&mut self, note: Note) -> Result<bool, RutexError> {
        let Some(index) = self
            .notes
            .iter()
            .position(|existing| existing.id == note.id)
        else {
            return Ok(false);
        };
        let previous = std::mem::replace(&mut self.notes[index], note);
        if let Err(error) = self.persist() {
            self.notes[index] = previous;
            return Err(error);
        }
        Ok(true)
    }

    /// Deletes a note by ID and persists the change.
    pub fn delete(&mut self, id: Uuid) -> Result<bool, RutexError> {
        let Some(index) = self.notes.iter().position(|note| note.id == id) else {
            return Ok(false);
        };
        let removed = self.notes.remove(index);
        if let Err(error) = self.persist() {
            self.notes.insert(index, removed);
            return Err(error);
        }
        Ok(true)
    }

    fn persist(&self) -> Result<(), RutexError> {
        let parent = self.path.parent().unwrap_or_else(|| Path::new("."));
        fs::create_dir_all(parent).map_err(RutexError::Io)?;
        let mut temp = NamedTempFile::new_in(parent).map_err(RutexError::Io)?;
        let file = NoteFile {
            version: 1,
            notes: self.notes.clone(),
        };
        serde_json::to_writer_pretty(&mut temp, &file).map_err(RutexError::InvalidData)?;
        temp.write_all(b"\n").map_err(RutexError::Io)?;
        temp.as_file().sync_all().map_err(RutexError::Io)?;
        temp.persist(&self.path)
            .map_err(|error| RutexError::Io(error.error))?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn persists_and_reloads_created_updated_and_deleted_notes() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("rutex.json");
        let mut store = NoteStore::open(&path).unwrap();
        let mut note = Note::new(1);
        note.title = "First note".to_owned();
        store.insert(note.clone()).unwrap();

        let mut reopened = NoteStore::open(&path).unwrap();
        assert_eq!(reopened.notes(), &[note.clone()]);

        note.body = "Saved locally".to_owned();
        note.updated_at = 2;
        assert!(reopened.update(note.clone()).unwrap());

        let mut reopened = NoteStore::open(&path).unwrap();
        assert_eq!(reopened.notes(), &[note.clone()]);
        assert!(reopened.delete(note.id).unwrap());
        assert!(NoteStore::open(&path).unwrap().notes().is_empty());
    }

    #[test]
    fn malformed_persisted_data_is_reported_instead_of_discarded() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("rutex.json");
        fs::write(&path, "not json").unwrap();

        assert!(matches!(
            NoteStore::open(path),
            Err(RutexError::InvalidData(_))
        ));
    }
}
