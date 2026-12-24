//! Clipnest explicit clipboard capture and in-memory history.

mod ui;

pub use ui::ClipnestWorkspace;

/// Adds a distinct clipboard string to a history, newest first, with a fixed maximum.
pub fn record(history: &mut Vec<String>, text: String, limit: usize) -> bool {
    let text = text.trim().to_owned();
    if text.is_empty() || history.first() == Some(&text) {
        return false;
    }
    history.insert(0, text);
    history.truncate(limit);
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clipboard_history_deduplicates_and_is_bounded() {
        let mut history = Vec::new();
        assert!(record(&mut history, "first".into(), 2));
        assert!(!record(&mut history, "first".into(), 2));
        record(&mut history, "second".into(), 2);
        record(&mut history, "third".into(), 2);
        assert_eq!(history, ["third", "second"]);
    }
}
