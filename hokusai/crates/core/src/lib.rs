pub mod error;
pub mod state;
pub mod types;

pub use error::Error;
pub use state::engine_sm;

/// Result type used throughout the Hokusai engine.
pub type Result<T> = std::result::Result<T, Error>; 