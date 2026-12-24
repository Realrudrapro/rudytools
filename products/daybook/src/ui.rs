use crate::{valid_local_datetime, CalendarEvent, EventStore};
use egui::{Context, Ui};
use std::path::PathBuf;
use uuid::Uuid;

/// Daybook event creation and agenda workspace.
pub struct DaybookWorkspace {
    store: EventStore,
    title: String,
    starts_at: String,
    details: String,
    error: Option<String>,
}

impl DaybookWorkspace {
    /// Opens Daybook's local event file.
    pub fn open(path: impl Into<PathBuf>) -> Result<Self, std::io::Error> {
        Ok(Self {
            store: EventStore::open(path)?,
            title: String::new(),
            starts_at: String::new(),
            details: String::new(),
            error: None,
        })
    }

    /// Renders the agenda and event form.
    pub fn ui(&mut self, _context: &Context, ui: &mut Ui) {
        ui.add_space(12.0);
        ui.heading("Daybook");
        ui.label("Your local schedule");
        ui.separator();
        ui.columns(2, |columns| {
            columns[0].heading("Upcoming");
            let events = self.store.events();
            if events.is_empty() {
                columns[0].label("No events scheduled.");
            }
            for event in events {
                columns[0].group(|ui| {
                    ui.strong(&event.title);
                    ui.label(&event.starts_at);
                    if !event.details.is_empty() {
                        ui.label(&event.details);
                    }
                    if ui.button("Remove event").clicked() {
                        self.remove(event.id);
                    }
                });
            }

            columns[1].heading("Add an event");
            columns[1].label("Title");
            columns[1].text_edit_singleline(&mut self.title);
            columns[1].label("Date and time (YYYY-MM-DD HH:MM)");
            columns[1].text_edit_singleline(&mut self.starts_at);
            columns[1].label("Details");
            columns[1].text_edit_multiline(&mut self.details);
            if columns[1].button("Save event").clicked() {
                self.add_event();
            }
            if let Some(error) = &self.error {
                columns[1].colored_label(egui::Color32::DARK_RED, error);
            }
        });
    }

    fn add_event(&mut self) {
        if self.title.trim().is_empty() || !valid_local_datetime(self.starts_at.trim()) {
            self.error = Some("Enter a title and a valid YYYY-MM-DD HH:MM date/time.".to_owned());
            return;
        }
        let event = CalendarEvent {
            id: Uuid::new_v4(),
            title: self.title.trim().to_owned(),
            starts_at: self.starts_at.trim().to_owned(),
            details: self.details.trim().to_owned(),
        };
        match self.store.add(event) {
            Ok(()) => {
                self.title.clear();
                self.starts_at.clear();
                self.details.clear();
                self.error = None;
            }
            Err(error) => self.error = Some(format!("Could not save event: {error}")),
        }
    }

    fn remove(&mut self, id: Uuid) {
        self.error = self
            .store
            .remove(id)
            .err()
            .map(|error| format!("Could not remove event: {error}"));
    }
}
