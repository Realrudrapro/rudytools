//! Rutex notes and knowledge management.
//!
//! Notes are stored locally in a single JSON file. The crate provides the note model, persistence
//! boundary, and egui workspace independently of the RudyTools desktop executable.

mod model;
mod repository;
mod ui;

pub use model::Note;
pub use repository::{NoteStore, RutexError};
pub use ui::RutexWorkspace;
