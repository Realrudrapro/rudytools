use egui::{Context, Ui};

/// Calculator expression and result state.
#[derive(Default)]
pub struct NumerisWorkspace {
    expression: String,
    result: Option<String>,
}

impl NumerisWorkspace {
    /// Renders the calculator.
    pub fn ui(&mut self, _context: &Context, ui: &mut Ui) {
        ui.add_space(12.0);
        ui.heading("Numeris");
        ui.label("Arithmetic with parentheses and standard operator precedence.");
        ui.separator();
        ui.add_sized(
            [360.0, 40.0],
            egui::TextEdit::singleline(&mut self.expression).hint_text("For example: (12 + 8) / 4"),
        );
        if ui.button("Calculate").clicked() {
            self.result = Some(match crate::calculate(&self.expression) {
                Ok(value) => value.to_string(),
                Err(error) => error.to_owned(),
            });
        }
        if let Some(result) = &self.result {
            ui.heading(result);
        }
    }
}
