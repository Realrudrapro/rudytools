use crate::{execute, plan, PlannedMove};
use egui::{Context, Ui};
use std::path::PathBuf;

/// File organization preview and explicit-confirmation interface.
#[derive(Default)]
pub struct SortifyWorkspace {
    path: String,
    moves: Vec<PlannedMove>,
    confirmed: bool,
    status: Option<String>,
}

impl SortifyWorkspace {
    /// Renders the preview and safe organizer actions.
    pub fn ui(&mut self, _context: &Context, ui: &mut Ui) {
        ui.add_space(12.0);
        ui.heading("Sortify");
        ui.label("Preview extension-based folders before moving files. Subfolders are untouched.");
        ui.separator();
        ui.horizontal(|ui| {
            ui.label("Folder");
            ui.text_edit_singleline(&mut self.path);
            if ui.button("Preview").clicked() {
                match plan(&PathBuf::from(&self.path)) {
                    Ok(moves) => {
                        self.moves = moves;
                        self.confirmed = false;
                        self.status = None;
                    }
                    Err(error) => self.status = Some(format!("Could not preview folder: {error}")),
                }
            }
        });
        for item in &self.moves {
            ui.label(format!(
                "{} → {}",
                item.source.display(),
                item.destination.display()
            ));
        }
        if !self.moves.is_empty() {
            ui.checkbox(
                &mut self.confirmed,
                "I reviewed this plan and want to move these files",
            );
            if ui
                .add_enabled(self.confirmed, egui::Button::new("Organize files"))
                .clicked()
            {
                match execute(&self.moves, self.confirmed) {
                    Ok(count) => {
                        self.status = Some(format!("Moved {count} files."));
                        self.moves.clear();
                        self.confirmed = false;
                    }
                    Err(error) => {
                        self.status = Some(format!("Organization stopped safely: {error}"))
                    }
                }
            }
        }
        if let Some(status) = &self.status {
            ui.label(status);
        }
    }
}
