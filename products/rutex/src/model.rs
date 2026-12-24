use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// A locally stored note.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Note {
    /// Stable identifier for this note.
    pub id: Uuid,
    /// User-editable note title.
    pub title: String,
    /// User-editable note body.
    pub body: String,
    /// Unix timestamp in seconds when this note was created.
    pub created_at: i64,
    /// Unix timestamp in seconds when this note was last saved.
    pub updated_at: i64,
}

impl Note {
    /// Creates a new empty note with a default title.
    pub fn new(now: i64) -> Self {
        Self {
            id: Uuid::new_v4(),
            title: "Untitled note".to_owned(),
            body: String::new(),
            created_at: now,
            updated_at: now,
        }
    }

    /// Returns whether the title or body contains the query, ignoring ASCII case.
    pub fn matches(&self, query: &str) -> bool {
        let query = query.trim();
        query.is_empty()
            || self.title.to_lowercase().contains(&query.to_lowercase())
            || self.body.to_lowercase().contains(&query.to_lowercase())
    }

    /// Returns a non-empty display title for lists.
    pub fn display_title(&self) -> &str {
        let title = self.title.trim();
        if title.is_empty() {
            "Untitled note"
        } else {
            title
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn note_search_matches_title_and_body_case_insensitively() {
        let mut note = Note::new(1);
        note.title = "Rust Notes".to_owned();
        note.body = "Workspace architecture".to_owned();

        assert!(note.matches("RUST"));
        assert!(note.matches("ARCHITECTURE"));
        assert!(!note.matches("missing"));
        assert!(note.matches("  "));
    }

    #[test]
    fn blank_titles_have_a_friendly_list_label() {
        let mut note = Note::new(1);
        note.title = "  ".to_owned();
        assert_eq!(note.display_title(), "Untitled note");
    }
}
