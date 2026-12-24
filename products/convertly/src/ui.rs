use crate::Unit;
use egui::{Context, Ui};

/// Unit conversion interface.
pub struct ConvertlyWorkspace {
    amount: String,
    from: Unit,
    to: Unit,
}

impl Default for ConvertlyWorkspace {
    fn default() -> Self {
        Self {
            amount: "1".to_owned(),
            from: Unit::Kilometer,
            to: Unit::Mile,
        }
    }
}

impl ConvertlyWorkspace {
    /// Renders a live unit converter.
    pub fn ui(&mut self, _context: &Context, ui: &mut Ui) {
        const UNITS: [Unit; 10] = [
            Unit::Meter,
            Unit::Kilometer,
            Unit::Mile,
            Unit::Gram,
            Unit::Kilogram,
            Unit::Pound,
            Unit::Celsius,
            Unit::Fahrenheit,
            Unit::Liter,
            Unit::Gallon,
        ];
        ui.add_space(12.0);
        ui.heading("Convertly");
        ui.label("Convert common lengths, weights, temperatures, and volumes.");
        ui.separator();
        ui.horizontal(|ui| {
            ui.label("Value");
            ui.text_edit_singleline(&mut self.amount);
            egui::ComboBox::from_id_salt("convertly_from")
                .selected_text(self.from.label())
                .show_ui(ui, |ui| {
                    for unit in UNITS {
                        ui.selectable_value(&mut self.from, unit, unit.label());
                    }
                });
            ui.label("to");
            egui::ComboBox::from_id_salt("convertly_to")
                .selected_text(self.to.label())
                .show_ui(ui, |ui| {
                    for unit in UNITS {
                        ui.selectable_value(&mut self.to, unit, unit.label());
                    }
                });
        });
        match self
            .amount
            .parse::<f64>()
            .ok()
            .and_then(|value| self.from.convert(value, self.to))
        {
            Some(result) => ui.heading(format!("{result:.6} {}", self.to.label())),
            None => ui.colored_label(
                egui::Color32::DARK_RED,
                "Enter a number and choose units from the same dimension.",
            ),
        };
    }
}
