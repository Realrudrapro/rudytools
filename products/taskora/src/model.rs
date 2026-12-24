use serde::{Deserialize, Serialize};
use std::{
    fs,
    io::{self, Write},
    path::{Path, PathBuf},
};
use tempfile::NamedTempFile;
use uuid::Uuid;

/// A task owned by the user.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Task {
    /// Stable task identifier.
    pub id: Uuid,
    /// Short task name.
    pub title: String,
    /// Optional task notes.
    pub details: String,
    /// Whether the task has been completed.
    pub completed: bool,
}

impl Task {
    /// Creates a new, incomplete task.
    pub fn new(title: impl Into<String>) -> Self {
        Self {
            id: Uuid::new_v4(),
            title: title.into(),
            details: String::new(),
            completed: false,
        }
    }
}

/// Persisted collection of tasks.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct TaskList {
    /// All active and completed tasks.
    pub tasks: Vec<Task>,
}

/// Local JSON task repository.
pub struct TaskStore {
    path: PathBuf,
    list: TaskList,
}

impl TaskStore {
    /// Loads tasks from disk, or starts empty if the file does not exist.
    pub fn open(path: impl Into<PathBuf>) -> io::Result<Self> {
        let path = path.into();
        let list = match fs::read(&path) {
            Ok(data) => serde_json::from_slice(&data)
                .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?,
            Err(error) if error.kind() == io::ErrorKind::NotFound => TaskList::default(),
            Err(error) => return Err(error),
        };
        Ok(Self { path, list })
    }

    /// Reads the current task collection.
    pub fn list(&self) -> &TaskList {
        &self.list
    }

    /// Replaces the task collection and persists it atomically.
    pub fn save(&mut self, list: TaskList) -> io::Result<()> {
        let parent = self.path.parent().unwrap_or_else(|| Path::new("."));
        fs::create_dir_all(parent)?;
        let mut temporary = NamedTempFile::new_in(parent)?;
        serde_json::to_writer_pretty(&mut temporary, &list)
            .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;
        temporary.write_all(b"\n")?;
        temporary.as_file().sync_all()?;
        temporary.persist(&self.path).map_err(|error| error.error)?;
        self.list = list;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn task_list_round_trips_through_local_store() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("tasks.json");
        let mut store = TaskStore::open(&path).unwrap();
        let task = Task::new("Ship Taskora");
        let list = TaskList {
            tasks: vec![task.clone()],
        };
        store.save(list.clone()).unwrap();

        assert_eq!(TaskStore::open(path).unwrap().list(), &list);
        assert!(!task.completed);
    }
}
