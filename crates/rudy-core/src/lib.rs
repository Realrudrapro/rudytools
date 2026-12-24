//! Shared product identity and catalog contracts.

use std::fmt;

/// Stable identifier for a RudyTools product.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ProductId(String);

impl ProductId {
    /// Creates an identifier from a lowercase ASCII slug.
    pub fn new(value: impl Into<String>) -> Result<Self, InvalidProductId> {
        let value = value.into();
        let valid = !value.is_empty()
            && value
                .bytes()
                .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-');
        if valid {
            Ok(Self(value))
        } else {
            Err(InvalidProductId)
        }
    }

    /// Returns the identifier as a string slice.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for ProductId {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}

/// Error returned when a product identifier is not a lowercase ASCII slug.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct InvalidProductId;

impl fmt::Display for InvalidProductId {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("product IDs must contain lowercase ASCII letters, digits, or hyphens")
    }
}

impl std::error::Error for InvalidProductId {}

/// High-level category used to organize products in the launcher.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProductCategory {
    /// Notes, tasks, focus sessions, and calendar tools.
    Productivity,
    /// System monitoring, storage, and clipboard tools.
    System,
    /// Personal finance tools.
    PersonalManagement,
    /// File organization and search tools.
    Organization,
    /// Everyday conversion, calculation, and QR tools.
    Utilities,
}

/// Whether a catalog product is ready to launch from the desktop shell.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProductAvailability {
    /// The product is planned but has not shipped its functionality.
    Planned,
    /// The product package is implemented and available.
    Available,
}

/// Immutable metadata used to register a product in the desktop shell.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProductDescriptor {
    /// Stable product identifier.
    pub id: ProductId,
    /// User-facing product name.
    pub name: String,
    /// Short description for the launcher.
    pub description: String,
    /// Product grouping.
    pub category: ProductCategory,
    /// Whether this product can currently be opened.
    pub availability: ProductAvailability,
}

impl ProductDescriptor {
    /// Creates a product descriptor.
    pub fn new(
        id: ProductId,
        name: impl Into<String>,
        description: impl Into<String>,
        category: ProductCategory,
    ) -> Self {
        Self {
            id,
            name: name.into(),
            description: description.into(),
            category,
            availability: ProductAvailability::Available,
        }
    }

    /// Marks a catalog entry as planned and not yet available to launch.
    pub fn planned(mut self) -> Self {
        self.availability = ProductAvailability::Planned;
        self
    }
}

/// Returns metadata for every product and its current implementation availability.
pub fn product_catalog() -> Vec<ProductDescriptor> {
    [
        (
            "rutex",
            "Rutex",
            "Notes and knowledge management",
            ProductCategory::Productivity,
        ),
        (
            "taskora",
            "Taskora",
            "Task management",
            ProductCategory::Productivity,
        ),
        (
            "tempo",
            "Tempo",
            "Focus sessions and timers",
            ProductCategory::Productivity,
        ),
        (
            "daybook",
            "Daybook",
            "Calendar and scheduling",
            ProductCategory::Productivity,
        ),
        (
            "pulse",
            "Pulse",
            "System monitoring",
            ProductCategory::System,
        ),
        (
            "diskwise",
            "Diskwise",
            "Storage analysis",
            ProductCategory::System,
        ),
        (
            "clipnest",
            "Clipnest",
            "Clipboard management",
            ProductCategory::System,
        ),
        (
            "ledger",
            "Ledger",
            "Expense tracking and budgeting",
            ProductCategory::PersonalManagement,
        ),
        (
            "sortify",
            "Sortify",
            "File organization",
            ProductCategory::Organization,
        ),
        (
            "seekr",
            "Seekr",
            "Desktop search",
            ProductCategory::Organization,
        ),
        (
            "convertly",
            "Convertly",
            "Unit conversion",
            ProductCategory::Utilities,
        ),
        (
            "numeris",
            "Numeris",
            "Calculator",
            ProductCategory::Utilities,
        ),
        (
            "qraft",
            "Qraft",
            "QR generation and reading",
            ProductCategory::Utilities,
        ),
    ]
    .into_iter()
    .map(|(id, name, description, category)| {
        let descriptor = ProductDescriptor::new(
            ProductId::new(id).expect("built-in product IDs are valid slugs"),
            name,
            description,
            category,
        );
        if matches!(
            id,
            "rutex"
                | "taskora"
                | "tempo"
                | "daybook"
                | "pulse"
                | "diskwise"
                | "clipnest"
                | "ledger"
                | "sortify"
                | "seekr"
                | "convertly"
                | "numeris"
                | "qraft"
        ) {
            descriptor
        } else {
            descriptor.planned()
        }
    })
    .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn product_ids_accept_slugs_and_reject_invalid_values() {
        assert_eq!(ProductId::new("rutex").unwrap().as_str(), "rutex");
        assert!(ProductId::new("task-ora2").is_ok());
        assert!(ProductId::new("Taskora").is_err());
        assert!(ProductId::new("../rutex").is_err());
        assert!(ProductId::new("").is_err());
    }

    #[test]
    fn catalog_has_thirteen_available_product_packages() {
        let products = product_catalog();
        assert_eq!(products.len(), 13);
        assert!(products
            .iter()
            .all(|product| product.availability == ProductAvailability::Available));
    }
}
