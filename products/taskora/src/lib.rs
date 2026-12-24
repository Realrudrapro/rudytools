//! Taskora task management with local, file-backed task storage.

mod model;
mod ui;

pub use model::{Task, TaskList, TaskStore};
pub use ui::TaskoraWorkspace;
