use crate::{scan_directory, DirectoryReport};
use egui::{Context, Ui};
use std::path::PathBuf;

/// Directory analysis interface; scans only after explicit user action.
#[derive(Default)]
pub struct DiskwiseWorkspace {
    path: String,
    report: Option<DirectoryReport>,
    error: Option<String>,
}

impl DiskwiseWorkspace {
    /// Renders the directory scan controls and result.
    pub fn ui(&mut self, _context: &Context, ui: &mut Ui) {
        ui.add_space(12.0);
        ui.heading("Diskwise");
        ui.label("Read-only folder size analysis. Symbolic links are skipped.");
        ui.separator();
        ui.horizontal(|ui| {
            ui.label("Folder path");
            ui.text_edit_singleline(&mut self.path);
            if ui.button("Scan").clicked() {
                match scan_directory(&PathBuf::from(&self.path), 100_000) {
                    Ok(report) => {
                        self.report = Some(report);
                        self.error = None;
                    }
                    Err(error) => self.error = Some(format!("Could not scan folder: {error}")),
                }
            }
        });
        if let Some(report) = &self.report {
            ui.label(format!(
                "{} files, {} entries",
                report.files, report.entries_scanned
            ));
            ui.heading(format_bytes(report.bytes));
            if report.truncated {
                ui.label("Scan stopped at the 100,000-entry safety limit.");
            }
        }
        if let Some(error) = &self.error {
            ui.colored_label(egui::Color32::DARK_RED, error);
        }
    }
}

fn format_bytes(bytes: u64) -> String {
    const UNITS: [&str; 4] = ["B", "KiB", "MiB", "GiB"];
    let mut value = bytes as f64;
    let mut unit = 0;
    while value >= 1024.0 && unit < UNITS.len() - 1 {
        value /= 1024.0;
        unit += 1;
    }
    format!("{value:.2} {}", UNITS[unit])
}
