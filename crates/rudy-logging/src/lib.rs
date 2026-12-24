//! Shared structured logging initialization.

use std::{env, error::Error};
use tracing_subscriber::{fmt, EnvFilter};

/// Initializes structured logging once, honoring `RUST_LOG` when present.
///
/// Invalid filter settings and an already-installed global subscriber are returned to the caller.
pub fn init() -> Result<(), Box<dyn Error + Send + Sync>> {
    let filter = match env::var("RUST_LOG") {
        Ok(value) => EnvFilter::try_new(value)?,
        Err(env::VarError::NotPresent) => EnvFilter::new("info"),
        Err(error) => return Err(Box::new(error)),
    };
    fmt().with_env_filter(filter).try_init()?;
    Ok(())
}
