use crate::{search_files, SearchResult};
use egui::{Context, Ui};
use std::path::PathBuf;

/// Local filename search controls and results.
#[derive(Default)]
pub struct SeekrWorkspace {
    root: String,
    query: String,
    result: Option<SearchResult>,
    error: Option<String>,
}

impl SeekrWorkspace {
    /// Renders a bounded, local recursive filename search.
    pub fn ui(&mut self, _context: &Context, ui: &mut Ui) {
        ui.add_space(12.0);
        ui.heading("Seekr");
        ui.label("Search filenames in a folder on this device. Symbolic links are skipped.");
        ui.separator();
        ui.horizontal(|ui| {
            ui.label("Folder");
            ui.text_edit_singleline(&mut self.root);
        });
        ui.horizontal(|ui| {
            ui.label("Name contains");
            ui.text_edit_singleline(&mut self.query);
            if ui.button("Search").clicked() {
                match search_files(&PathBuf::from(&self.root), &self.query, 50_000) {
                    Ok(result) => {
                        self.result = Some(result);
                        self.error = None;
                    }
                    Err(error) => self.error = Some(format!("Search failed: {error}")),
                }
            }
        });
        if let Some(result) = &self.result {
            ui.label(format!("{} matching files", result.matches.len()));
            for path in &result.matches {
                ui.label(path.display().to_string());
            }
            if result.truncated {
                ui.label("Search stopped at the 50,000-entry safety limit.");
            }
        }
        if let Some(error) = &self.error {
            ui.colored_label(egui::Color32::DARK_RED, error);
        }
    }
}
