//! Daybook calendar event management.

mod ui;

pub use ui::DaybookWorkspace;

use serde::{Deserialize, Serialize};
use std::{
    fs,
    io::{self, Write},
    path::{Path, PathBuf},
};
use tempfile::NamedTempFile;
use uuid::Uuid;

/// A user-created calendar event.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CalendarEvent {
    /// Stable event identifier.
    pub id: Uuid,
    /// Event title.
    pub title: String,
    /// Local date and time in ISO-like `YYYY-MM-DD HH:MM` form.
    pub starts_at: String,
    /// Optional event details.
    pub details: String,
}

/// Local event store.
pub struct EventStore {
    path: PathBuf,
    events: Vec<CalendarEvent>,
}

impl EventStore {
    /// Opens the event file or starts with no events.
    pub fn open(path: impl Into<PathBuf>) -> io::Result<Self> {
        let path = path.into();
        let events = match fs::read(&path) {
            Ok(data) => serde_json::from_slice(&data)
                .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?,
            Err(error) if error.kind() == io::ErrorKind::NotFound => Vec::new(),
            Err(error) => return Err(error),
        };
        Ok(Self { path, events })
    }

    /// Returns events sorted by their ISO-like local start value.
    pub fn events(&self) -> Vec<CalendarEvent> {
        let mut events = self.events.clone();
        events.sort_by(|left, right| left.starts_at.cmp(&right.starts_at));
        events
    }

    /// Adds an event and persists the new collection.
    pub fn add(&mut self, event: CalendarEvent) -> io::Result<()> {
        if !valid_local_datetime(&event.starts_at) {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "event start must use a valid YYYY-MM-DD HH:MM local date and time",
            ));
        }
        let mut next = self.events.clone();
        next.push(event);
        self.persist(&next)?;
        self.events = next;
        Ok(())
    }

    /// Removes an event and persists the collection.
    pub fn remove(&mut self, id: Uuid) -> io::Result<()> {
        let mut next = self.events.clone();
        next.retain(|event| event.id != id);
        self.persist(&next)?;
        self.events = next;
        Ok(())
    }

    fn persist(&self, events: &[CalendarEvent]) -> io::Result<()> {
        let parent = self.path.parent().unwrap_or_else(|| Path::new("."));
        fs::create_dir_all(parent)?;
        let mut temp = NamedTempFile::new_in(parent)?;
        serde_json::to_writer_pretty(&mut temp, events)
            .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;
        temp.write_all(b"\n")?;
        temp.as_file().sync_all()?;
        temp.persist(&self.path).map_err(|error| error.error)?;
        Ok(())
    }
}

/// Checks a local `YYYY-MM-DD HH:MM` date without timezone assumptions.
pub fn valid_local_datetime(value: &str) -> bool {
    let bytes = value.as_bytes();
    if bytes.len() != 16
        || bytes[4] != b'-'
        || bytes[7] != b'-'
        || bytes[10] != b' '
        || bytes[13] != b':'
    {
        return false;
    }
    let parse = |range: std::ops::Range<usize>| {
        std::str::from_utf8(&bytes[range])
            .ok()
            .and_then(|part| part.parse::<u32>().ok())
    };
    let (Some(year), Some(month), Some(day), Some(hour), Some(minute)) = (
        parse(0..4),
        parse(5..7),
        parse(8..10),
        parse(11..13),
        parse(14..16),
    ) else {
        return false;
    };
    if year == 0 || !(1..=12).contains(&month) || hour > 23 || minute > 59 {
        return false;
    }
    let leap = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
    let days = match month {
        2 if leap => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    };
    (1..=days).contains(&day)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn events_are_sorted_chronologically() {
        let directory = tempfile::tempdir().unwrap();
        let mut store = EventStore::open(directory.path().join("events.json")).unwrap();
        for starts_at in ["2026-12-24 09:00", "2026-12-23 13:30"] {
            store
                .add(CalendarEvent {
                    id: Uuid::new_v4(),
                    title: "Event".to_owned(),
                    starts_at: starts_at.to_owned(),
                    details: String::new(),
                })
                .unwrap();
        }
        let events = store.events();
        assert!(events[0].starts_at < events[1].starts_at);
    }

    #[test]
    fn rejects_invalid_date_time_values() {
        assert!(valid_local_datetime("2024-02-29 12:30"));
        assert!(!valid_local_datetime("2023-02-29 12:30"));
        assert!(!valid_local_datetime("2024-13-01 12:30"));
        assert!(!valid_local_datetime("tomorrow"));
    }
}
