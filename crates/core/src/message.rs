//! Message Definition
//!
//! This module defines the Message trait for the ELM architecture.

use std::fmt::Debug;

/// Trait for messages in the ELM architecture
pub trait Message: Clone + Debug {
    /// Get a unique identifier for the message type
    fn type_id(&self) -> &'static str;
}
