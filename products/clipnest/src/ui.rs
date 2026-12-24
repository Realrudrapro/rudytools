use egui::{Context, Ui};

/// Clipboard history captured only after an explicit user action.
#[derive(Default)]
pub struct ClipnestWorkspace {
    history: Vec<String>,
    status: Option<String>,
}

impl ClipnestWorkspace {
    /// Reads the system clipboard when the user requests capture.
    pub fn ui(&mut self, _context: &Context, ui: &mut Ui) {
        ui.add_space(12.0);
        ui.heading("Clipnest");
        ui.label("Clipboard contents stay on this device. Capture is always manual.");
        ui.separator();
        if ui.button("Capture current clipboard text").clicked() {
            match arboard::Clipboard::new().and_then(|mut clipboard| clipboard.get_text()) {
                Ok(text) => {
                    let added = crate::record(&mut self.history, text, 50);
                    self.status = Some(if added {
                        "Clipboard text added.".to_owned()
                    } else {
                        "Clipboard is empty or already at the top of history.".to_owned()
                    });
                }
                Err(error) => self.status = Some(format!("Could not read clipboard: {error}")),
            }
        }
        if let Some(status) = &self.status {
            ui.label(status);
        }
        for item in self.history.clone() {
            ui.group(|ui| {
                ui.label(&item);
                if ui.button("Copy again").clicked() {
                    self.status = match arboard::Clipboard::new()
                        .and_then(|mut clipboard| clipboard.set_text(item.clone()))
                    {
                        Ok(()) => Some("Copied to clipboard.".to_owned()),
                        Err(error) => Some(format!("Could not write clipboard: {error}")),
                    };
                }
            });
        }
    }
}
