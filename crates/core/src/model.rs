//! Model Definition
//!
//! This module defines the Model trait for the ELM architecture.

use std::fmt::Debug;

/// Trait for models in the ELM architecture
pub trait Model: Clone + Debug + PartialEq {
    /// Create a new default model
    fn new() -> Self;
    
    /// Get a unique identifier for the model type
    fn type_id(&self) -> &'static str;
}