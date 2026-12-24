use crate::{Note, NoteStore, RutexError};
use egui::{Color32, Context, Ui};
use std::{
    path::PathBuf,
    time::{Duration, Instant, SystemTime},
};
use uuid::Uuid;

/// Stateful Rutex workspace ready to render inside an egui desktop shell.
pub struct RutexWorkspace {
    store: NoteStore,
    selected: Option<Uuid>,
    draft: Option<Note>,
    dirty: bool,
    last_edit: Option<Instant>,
    search: String,
    error: Option<String>,
}

impl RutexWorkspace {
    /// Opens the local note store at the supplied data file path.
    pub fn open(path: impl Into<PathBuf>) -> Result<Self, RutexError> {
        Ok(Self {
            store: NoteStore::open(path)?,
            selected: None,
            draft: None,
            dirty: false,
            last_edit: None,
            search: String::new(),
            error: None,
        })
    }

    /// Draws the Rutex notes workspace.
    pub fn ui(&mut self, context: &Context, ui: &mut Ui) {
        ui.add_space(12.0);
        ui.horizontal(|ui| {
            ui.heading("Rutex");
            ui.label(egui::RichText::new("Notes & knowledge").weak());
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.button("＋ New note").clicked() {
                    self.create_note();
                }
                ui.add_sized(
                    [220.0, 30.0],
                    egui::TextEdit::singleline(&mut self.search).hint_text("Search notes"),
                );
            });
        });
        ui.separator();

        if let Some(error) = &self.error {
            ui.colored_label(Color32::from_rgb(180, 62, 54), error);
        }

        let available = ui.available_size();
        ui.horizontal_top(|ui| {
            ui.allocate_ui_with_layout(
                egui::vec2(260.0, available.y),
                egui::Layout::top_down(egui::Align::Min),
                |ui| self.note_list(ui),
            );
            ui.separator();
            ui.allocate_ui_with_layout(
                egui::vec2((available.x - 280.0).max(200.0), available.y),
                egui::Layout::top_down(egui::Align::Min),
                |ui| self.editor(ui, context),
            );
        });
    }

    fn note_list(&mut self, ui: &mut Ui) {
        ui.heading("Your notes");
        ui.label(
            egui::RichText::new(format!("{} notes", self.store.notes().len()))
                .small()
                .weak(),
        );
        ui.add_space(8.0);

        let visible: Vec<_> = self
            .store
            .notes()
            .iter()
            .filter(|note| note.matches(&self.search))
            .map(|note| {
                (
                    note.id,
                    note.display_title().to_owned(),
                    preview(&note.body),
                )
            })
            .collect();

        if visible.is_empty() {
            ui.label(if self.search.trim().is_empty() {
                "Create a note to get started."
            } else {
                "No notes match your search."
            });
        }

        for (id, title, snippet) in visible {
            let frame = if self.selected == Some(id) {
                egui::Frame::group(ui.style())
            } else {
                egui::Frame::NONE
            };
            frame.inner_margin(egui::Margin::same(6)).show(ui, |ui| {
                if ui
                    .selectable_label(self.selected == Some(id), title)
                    .clicked()
                {
                    self.select_note(id);
                }
                ui.label(egui::RichText::new(snippet).small().weak());
            });
            if self.selected == Some(id) {
                ui.add_space(4.0);
            }
        }
    }

    fn editor(&mut self, ui: &mut Ui, context: &Context) {
        let Some(selected) = self.selected else {
            ui.vertical_centered(|ui| {
                ui.add_space(80.0);
                ui.heading("Your ideas, kept close.");
                ui.label("Create a note or choose one from the list.");
            });
            return;
        };

        if self.draft.as_ref().map(|note| note.id) != Some(selected) {
            self.select_note(selected);
        }
        let Some(draft) = self.draft.as_mut() else {
            return;
        };
        let mut changed = false;
        let mut save = false;
        let mut delete = false;
        let title_response = ui.add_sized(
            [ui.available_width(), 34.0],
            egui::TextEdit::singleline(&mut draft.title)
                .font(egui::TextStyle::Heading)
                .hint_text("Note title"),
        );
        changed |= title_response.changed();
        ui.add_space(10.0);
        let body_response = ui.add_sized(
            [
                ui.available_width(),
                (ui.available_height() - 68.0).max(100.0),
            ],
            egui::TextEdit::multiline(&mut draft.body)
                .hint_text("Start writing…")
                .desired_width(f32::INFINITY),
        );
        changed |= body_response.changed();
        ui.horizontal(|ui| {
            let status = if self.dirty {
                "Unsaved changes"
            } else {
                "Stored on this device"
            };
            ui.label(egui::RichText::new(status).small().weak());
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                delete = ui.button("Delete").clicked();
                save = ui.button("Save changes").clicked();
            });
        });
        self.dirty |= changed;
        if changed {
            self.last_edit = Some(Instant::now());
        }
        save |= ui.input(|input| input.key_pressed(egui::Key::S) && input.modifiers.command);

        if delete {
            self.delete_note(selected);
        } else if save {
            self.save_draft();
            context.request_repaint();
        } else if self
            .last_edit
            .is_some_and(|last_edit| last_edit.elapsed() >= Duration::from_millis(800))
        {
            self.save_draft();
        }
    }

    fn create_note(&mut self) {
        if self.dirty {
            self.save_draft();
            if self.dirty {
                return;
            }
        }
        let note = Note::new(now_seconds());
        let id = note.id;
        match self.store.insert(note) {
            Ok(()) => {
                self.selected = Some(id);
                self.draft = self.store.notes().last().cloned();
                self.dirty = false;
                self.last_edit = None;
                self.error = None;
            }
            Err(error) => self.show_error(error),
        }
    }

    fn select_note(&mut self, id: Uuid) {
        if self.selected == Some(id) {
            return;
        }
        if self.dirty {
            self.save_draft();
            if self.dirty {
                return;
            }
        }
        self.draft = self
            .store
            .notes()
            .iter()
            .find(|note| note.id == id)
            .cloned();
        if self.draft.is_some() {
            self.selected = Some(id);
        }
    }

    fn save_draft(&mut self) {
        let Some(mut draft) = self.draft.clone() else {
            return;
        };
        draft.updated_at = now_seconds();
        match self.store.update(draft.clone()) {
            Ok(true) => {
                self.draft = Some(draft);
                self.dirty = false;
                self.last_edit = None;
                self.error = None;
            }
            Ok(false) => self.error = Some("This note no longer exists.".to_owned()),
            Err(error) => self.show_error(error),
        }
    }

    fn delete_note(&mut self, id: Uuid) {
        match self.store.delete(id) {
            Ok(true) => {
                self.selected = None;
                self.draft = None;
                self.dirty = false;
                self.last_edit = None;
                self.error = None;
            }
            Ok(false) => self.error = Some("This note no longer exists.".to_owned()),
            Err(error) => self.show_error(error),
        }
    }

    fn show_error(&mut self, error: RutexError) {
        self.error = Some(error.to_string());
    }
}

fn preview(body: &str) -> String {
    let compact = body.split_whitespace().collect::<Vec<_>>().join(" ");
    if compact.chars().count() > 58 {
        format!("{}…", compact.chars().take(58).collect::<String>())
    } else if compact.is_empty() {
        "No content yet".to_owned()
    } else {
        compact
    }
}

fn now_seconds() -> i64 {
    SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .map_or(0, |duration| duration.as_secs() as i64)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unsaved_edits_survive_frames_and_save_to_disk() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("rutex.json");
        let mut workspace = RutexWorkspace::open(&path).unwrap();
        workspace.create_note();

        let note_id = workspace.selected.unwrap();
        let draft = workspace.draft.as_mut().unwrap();
        draft.title = "Typed across frames".to_owned();
        draft.body = "The edit buffer belongs to the workspace state.".to_owned();
        workspace.dirty = true;

        workspace.save_draft();

        assert!(!workspace.dirty);
        let reopened = NoteStore::open(path).unwrap();
        assert_eq!(reopened.notes()[0].id, note_id);
        assert_eq!(reopened.notes()[0].title, "Typed across frames");
        assert_eq!(
            reopened.notes()[0].body,
            "The edit buffer belongs to the workspace state."
        );
    }
}
