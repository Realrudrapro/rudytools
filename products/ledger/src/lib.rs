//! Ledger expense tracking and totals.

mod ui;

pub use ui::LedgerWorkspace;

use serde::{Deserialize, Serialize};
use std::{
    fs,
    io::{self, Write},
    path::{Path, PathBuf},
};
use tempfile::NamedTempFile;
use uuid::Uuid;

/// An expense represented in integer cents to avoid floating-point rounding.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Expense {
    /// Stable expense identifier.
    pub id: Uuid,
    /// Short expense description.
    pub description: String,
    /// Amount in minor units; entries do not include currency metadata or exchange rates.
    pub amount_minor: u64,
    /// User-entered category.
    pub category: String,
}

/// Local JSON expense ledger.
pub struct ExpenseStore {
    path: PathBuf,
    expenses: Vec<Expense>,
}

impl ExpenseStore {
    /// Opens the expense file or starts with an empty ledger.
    pub fn open(path: impl Into<PathBuf>) -> io::Result<Self> {
        let path = path.into();
        let expenses = match fs::read(&path) {
            Ok(data) => serde_json::from_slice(&data)
                .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?,
            Err(error) if error.kind() == io::ErrorKind::NotFound => Vec::new(),
            Err(error) => return Err(error),
        };
        Ok(Self { path, expenses })
    }

    /// Returns all expenses.
    pub fn expenses(&self) -> &[Expense] {
        &self.expenses
    }

    /// Returns the checked sum in minor currency units.
    pub fn total_minor(&self) -> Option<u64> {
        self.expenses.iter().try_fold(0_u64, |total, expense| {
            total.checked_add(expense.amount_minor)
        })
    }

    /// Adds an expense and persists the ledger.
    pub fn add(&mut self, expense: Expense) -> io::Result<()> {
        let mut next = self.expenses.clone();
        next.push(expense);
        self.persist(&next)?;
        self.expenses = next;
        Ok(())
    }

    /// Removes an expense by identifier and persists the ledger.
    pub fn remove(&mut self, id: Uuid) -> io::Result<()> {
        let mut next = self.expenses.clone();
        next.retain(|expense| expense.id != id);
        self.persist(&next)?;
        self.expenses = next;
        Ok(())
    }

    fn persist(&self, expenses: &[Expense]) -> io::Result<()> {
        let parent = self.path.parent().unwrap_or_else(|| Path::new("."));
        fs::create_dir_all(parent)?;
        let mut temp = NamedTempFile::new_in(parent)?;
        serde_json::to_writer_pretty(&mut temp, expenses)
            .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;
        temp.write_all(b"\n")?;
        temp.as_file().sync_all()?;
        temp.persist(&self.path).map_err(|error| error.error)?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn totals_use_checked_integer_minor_units() {
        let directory = tempfile::tempdir().unwrap();
        let mut store = ExpenseStore::open(directory.path().join("expenses.json")).unwrap();
        for amount_minor in [199_u64, 250, 51] {
            store
                .add(Expense {
                    id: Uuid::new_v4(),
                    description: "Expense".to_owned(),
                    amount_minor,
                    category: "General".to_owned(),
                })
                .unwrap();
        }
        assert_eq!(store.total_minor(), Some(500));
    }
}
