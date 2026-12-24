//! Shared deterministic fixtures for tests in product and application crates.

use rudy_core::{ProductCategory, ProductDescriptor, ProductId};

/// Creates a descriptor fixture from concise test data.
pub fn product_descriptor(id: &str, name: &str, category: ProductCategory) -> ProductDescriptor {
    ProductDescriptor::new(
        ProductId::new(id).expect("fixture product IDs must be valid slugs"),
        name,
        "Test product",
        category,
    )
}
