use crate::{Expense, ExpenseStore};
use egui::{Context, Ui};
use std::path::PathBuf;
use uuid::Uuid;

/// Expense entry and budget overview workspace.
pub struct LedgerWorkspace {
    store: ExpenseStore,
    description: String,
    amount: String,
    category: String,
    error: Option<String>,
}

impl LedgerWorkspace {
    /// Opens Ledger's local expense file.
    pub fn open(path: impl Into<PathBuf>) -> Result<Self, std::io::Error> {
        Ok(Self {
            store: ExpenseStore::open(path)?,
            description: String::new(),
            amount: String::new(),
            category: "General".to_owned(),
            error: None,
        })
    }

    /// Renders expense entry, per-record removal, and the total.
    pub fn ui(&mut self, _context: &Context, ui: &mut Ui) {
        ui.add_space(12.0);
        ui.heading("Ledger");
        ui.label("Personal expenses, stored locally");
        ui.separator();
        ui.label("Amounts are in one user-managed currency; Ledger does not convert currencies.");
        match self.store.total_minor() {
            Some(total) => ui.heading(format!("Total: {}.{:02}", total / 100, total % 100)),
            None => ui.colored_label(
                egui::Color32::DARK_RED,
                "Expense total overflow; review the stored values.",
            ),
        };
        ui.columns(2, |columns| {
            columns[0].heading("Expenses");
            for expense in self.store.expenses().to_vec() {
                columns[0].horizontal(|ui| {
                    ui.label(format!(
                        "{} — {}.{:02} ({})",
                        expense.description,
                        expense.amount_minor / 100,
                        expense.amount_minor % 100,
                        expense.category
                    ));
                    if ui.small_button("Remove").clicked() {
                        self.remove(expense.id);
                    }
                });
            }
            columns[1].heading("Add expense");
            columns[1].label("Description");
            columns[1].text_edit_singleline(&mut self.description);
            columns[1].label("Amount");
            columns[1].text_edit_singleline(&mut self.amount);
            columns[1].label("Category");
            columns[1].text_edit_singleline(&mut self.category);
            if columns[1].button("Add expense").clicked() {
                self.add_expense();
            }
            if let Some(error) = &self.error {
                columns[1].colored_label(egui::Color32::DARK_RED, error);
            }
        });
    }

    fn add_expense(&mut self) {
        let amount_minor = match parse_amount_minor(&self.amount) {
            Some(amount) if amount > 0 => amount,
            _ => {
                self.error =
                    Some("Enter a positive amount with at most two decimal places.".into());
                return;
            }
        };
        if self.description.trim().is_empty() {
            self.error = Some("Enter an expense description.".into());
            return;
        }
        let expense = Expense {
            id: Uuid::new_v4(),
            description: self.description.trim().to_owned(),
            amount_minor,
            category: self.category.trim().to_owned(),
        };
        match self.store.add(expense) {
            Ok(()) => {
                self.description.clear();
                self.amount.clear();
                self.error = None;
            }
            Err(error) => self.error = Some(format!("Could not save expense: {error}")),
        }
    }

    fn remove(&mut self, id: Uuid) {
        self.error = self
            .store
            .remove(id)
            .err()
            .map(|error| format!("Could not remove expense: {error}"));
    }
}

fn parse_amount_minor(value: &str) -> Option<u64> {
    let (whole, fraction) = value.trim().split_once('.').unwrap_or((value.trim(), ""));
    if fraction.len() > 2 || !whole.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    if !fraction.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    let whole = whole.parse::<u64>().ok()?;
    let fraction = match fraction.len() {
        0 => 0,
        1 => fraction.parse::<u64>().ok()? * 10,
        2 => fraction.parse::<u64>().ok()?,
        _ => return None,
    };
    whole.checked_mul(100)?.checked_add(fraction)
}

#[cfg(test)]
mod tests {
    use super::parse_amount_minor;

    #[test]
    fn parses_money_without_float_rounding() {
        assert_eq!(parse_amount_minor("12.34"), Some(1234));
        assert_eq!(parse_amount_minor("5"), Some(500));
        assert_eq!(parse_amount_minor("1.2"), Some(120));
        assert_eq!(parse_amount_minor("-1"), None);
        assert_eq!(parse_amount_minor("1.234"), None);
    }
}
