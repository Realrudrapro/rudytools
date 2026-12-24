//! Persistence contracts shared by local-first product repositories.

use std::fmt;

/// Storage operation failure that implementations can enrich with backend context.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StorageError {
    message: String,
}

impl StorageError {
    /// Creates an error with an actionable diagnostic message.
    pub fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
        }
    }
}

impl fmt::Display for StorageError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.message)
    }
}

impl std::error::Error for StorageError {}

/// Basic local repository contract for product-owned entities.
pub trait Repository<T, Id> {
    /// Reads an entity by its identifier.
    fn get(&self, id: &Id) -> Result<Option<T>, StorageError>;

    /// Persists an entity, creating or replacing it according to the backend contract.
    fn put(&mut self, entity: T) -> Result<(), StorageError>;

    /// Removes an entity. Returns whether a record was present.
    fn delete(&mut self, id: &Id) -> Result<bool, StorageError>;
}
