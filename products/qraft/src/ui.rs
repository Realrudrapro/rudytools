use crate::{decode_image, generate_matrix};
use egui::{Color32, Context, Ui};
use std::path::PathBuf;

/// QR code generator and local-image reader.
#[derive(Default)]
pub struct QraftWorkspace {
    payload: String,
    image_path: String,
    matrix: Option<Vec<Vec<bool>>>,
    status: Option<String>,
}

impl QraftWorkspace {
    /// Renders QR creation and image decoding controls.
    pub fn ui(&mut self, _context: &Context, ui: &mut Ui) {
        ui.add_space(12.0);
        ui.heading("Qraft");
        ui.label("Generate QR codes or read one from a local PNG/JPEG image.");
        ui.separator();
        ui.label("Text or URL");
        ui.text_edit_multiline(&mut self.payload);
        if ui.button("Generate QR").clicked() {
            match generate_matrix(&self.payload) {
                Ok(matrix) => {
                    self.status = None;
                    self.matrix = Some(matrix);
                }
                Err(error) => {
                    self.matrix = None;
                    self.status = Some(error);
                }
            }
        }
        if let Some(matrix) = &self.matrix {
            draw_matrix(ui, matrix);
        }
        ui.add_space(14.0);
        ui.horizontal(|ui| {
            ui.label("Image path");
            ui.text_edit_singleline(&mut self.image_path);
            if ui.button("Read QR").clicked() {
                self.status = Some(match decode_image(&PathBuf::from(&self.image_path)) {
                    Ok(payloads) => format!("Decoded: {}", payloads.join(" | ")),
                    Err(error) => error,
                });
            }
        });
        if let Some(status) = &self.status {
            ui.label(status);
        }
    }
}

fn draw_matrix(ui: &mut Ui, matrix: &[Vec<bool>]) {
    let side = ui.available_width().min(280.0);
    let (rect, _) = ui.allocate_exact_size(egui::vec2(side, side), egui::Sense::hover());
    let modules = matrix.len() + 8;
    let cell = side / modules as f32;
    ui.painter().rect_filled(rect, 0.0, Color32::WHITE);
    for (y, row) in matrix.iter().enumerate() {
        for (x, dark) in row.iter().enumerate() {
            if *dark {
                let min = rect.min + egui::vec2((x + 4) as f32 * cell, (y + 4) as f32 * cell);
                ui.painter().rect_filled(
                    egui::Rect::from_min_size(min, egui::vec2(cell, cell)),
                    0.0,
                    Color32::BLACK,
                );
            }
        }
    }
}
